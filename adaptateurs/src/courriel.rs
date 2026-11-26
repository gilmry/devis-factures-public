//! File des courriels (`courriel_sortant`) et envoi par SMTP (S0.10, ADR-010). Les cas d'usage ne
//! font que déposer leurs messages, dans la transaction de leur écriture ; une tâche du serveur les
//! envoie par lots, avec un nombre de tentatives borné.
//!
//! Repris de Carnet (`adaptateurs/src/courriel.rs`, commit `0599224c`, licence MIT, AVIS-TIERS.md),
//! **adapté** : la liste blanche de Carnet ne tient plus avec une inscription ouverte (ses garde-fous
//! viennent avec 1.1) ; la file est une table du propriétaire, lue par la tâche en **accès de
//! plateforme énuméré** ; neufs : **effacement du corps après l'envoi**, tentative juste après le
//! dépôt, état `echoue` au-delà des tentatives, et la liaison **chiffrée exigée** (le clair n'est
//! permis que vers un serveur d'essai sur la machine même). Gardés : domaines fictifs jamais servis,
//! catégorie d'erreur seule (jamais la réponse du serveur, qui cite souvent l'adresse), verrou de
//! chaque message le temps de son envoi (`SKIP LOCKED` : deux tâches ne l'envoient pas deux fois).

use std::future::Future;

use domaine::courriel::{BoiteEnvoi, Message};
use domaine::RepoError;
use lettre::message::{header::ContentType, Attachment, Mailbox, MultiPart, SinglePart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};
use sqlx::{PgConnection, PgPool};

use crate::proprietaire::{transaction_plateforme, transaction_proprietaire, AccesPlateforme};
use crate::sonde::erreur_depot;
use crate::temps::instant;

/// Au-delà, un message n'est plus retenté : il passe à `echoue`, avec sa catégorie d'erreur.
pub const TENTATIVES_MAX: i32 = 5;
/// Premier délai avant une reprise (secondes), doublé à chaque échec.
pub const REPRISE_INITIALE_S: i64 = 30;
/// Seuls les messages récents partent (les liens valent au plus 24 heures).
pub const FRAICHEUR_S: i64 = 3 * 24 * 3600;

/// Domaines d'exemple : jamais d'envoi. Certains sont enregistrés par des tiers ; un lien y partirait
/// chez un inconnu.
pub const DOMAINES_FICTIFS: [&str; 7] = ["exemple.fr", "exemple.com", "exemple.org", "example.com", "example.org", "example.net", "example.fr"];

/// Domaine fictif : liste ci-dessus, ou domaine de premier niveau réservé.
pub fn domaine_fictif(destinataire: &str) -> bool {
    let d = destinataire.trim().to_lowercase();
    let dom = d.rsplit_once('@').map_or(d.as_str(), |(_, x)| x);
    DOMAINES_FICTIFS.contains(&dom) || [".test", ".invalid", ".example", ".localhost"].iter().any(|t| dom.ends_with(t))
}

/// Chiffrement de la liaison SMTP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tls {
    /// Connexion en clair puis STARTTLS obligatoire (port 587).
    Starttls,
    /// TLS dès la connexion (port 465).
    Implicite,
    /// Aucun chiffrement : **serveur d'essai sur la machine même** seulement.
    Aucun,
}

/// Réglages SMTP, lus dans l'environnement. Sans `DF_SMTP_HOTE` : aucun envoi, les messages restent
/// dans la file (c'est ce que lisent les tests, ADR-010).
#[derive(Clone)]
pub struct ConfigSmtp {
    pub hote: String,
    pub port: u16,
    pub tls: Tls,
    pub utilisateur: Option<String>,
    pub mot_de_passe: Option<String>,
    pub expediteur: String,
}

impl ConfigSmtp {
    /// `Ok(None)` sans `DF_SMTP_HOTE`. Variables : `DF_SMTP_HOTE`, `DF_SMTP_PORT` (587),
    /// `DF_SMTP_TLS` (`starttls` | `tls` | `aucun` ; défaut selon le port), `DF_SMTP_UTILISATEUR`,
    /// `DF_SMTP_MOT_DE_PASSE`, `DF_SMTP_EXPEDITEUR`. Refus nommé d'une liaison en clair vers une
    /// autre machine.
    pub fn depuis(var: impl Fn(&str) -> Option<String>) -> Result<Option<Self>, String> {
        let lire = |k: &str| var(k).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let Some(hote) = lire("DF_SMTP_HOTE") else { return Ok(None) };
        let port = match lire("DF_SMTP_PORT") {
            Some(p) => p.parse().map_err(|_| "DF_SMTP_PORT invalide : un numéro de port est attendu".to_string())?,
            None => 587,
        };
        let tls = match lire("DF_SMTP_TLS").map(|v| v.to_lowercase()).as_deref() {
            Some("starttls") => Tls::Starttls,
            Some("tls") => Tls::Implicite,
            Some("aucun") => Tls::Aucun,
            Some(autre) => return Err(format!("DF_SMTP_TLS : valeur inconnue « {autre} » (attendu : starttls, tls, aucun)")),
            None if port == 465 => Tls::Implicite,
            None => Tls::Starttls,
        };
        if tls == Tls::Aucun && !["127.0.0.1", "::1", "localhost"].contains(&hote.as_str()) {
            return Err("DF_SMTP_TLS=aucun : liaison en clair refusée hors de la machine même (serveur d'essai seulement)".into());
        }
        let utilisateur = lire("DF_SMTP_UTILISATEUR");
        let expediteur = lire("DF_SMTP_EXPEDITEUR").or_else(|| utilisateur.clone()).ok_or("DF_SMTP_EXPEDITEUR manquante")?;
        Ok(Some(ConfigSmtp { hote, port, tls, mot_de_passe: var("DF_SMTP_MOT_DE_PASSE").filter(|v| !v.is_empty()), utilisateur, expediteur }))
    }

    pub fn depuis_env() -> Result<Option<Self>, String> {
        Self::depuis(|k| std::env::var(k).ok())
    }
}

/// Un message de la file, tel que la tâche l'envoie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourrielSortant {
    pub id: String,
    pub destinataire: String,
    pub sujet: String,
    pub corps: String,
    /// Story 5.4 : l'adresse de réponse (l'adresse confirmée du compte, défaut O6), pour la remise.
    pub repondre_a: Option<String>,
    /// Story 5.4 : le fichier du document, fabriqué au moment de l'envoi, jamais gardé.
    pub piece_jointe: Option<PieceJointe>,
}

/// Une pièce jointe : le fichier PDF d'un document émis, sous son nom (`<type>-<reference>.pdf`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PieceJointe {
    pub nom: String,
    pub octets: Vec<u8>,
}

/// Ce qui envoie réellement (SMTP en service, facteur d'essai dans les tests). Erreur : une
/// **catégorie**, jamais la réponse du serveur distant.
pub trait Facteur {
    fn envoyer(&self, c: &CourrielSortant) -> impl Future<Output = Result<(), String>> + Send;
}

/// Envoi par SMTP (lettre, rustls).
pub struct FacteurSmtp {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    expediteur: Mailbox,
}

impl FacteurSmtp {
    pub fn new(c: &ConfigSmtp) -> Result<Self, String> {
        let expediteur: Mailbox = c.expediteur.parse().map_err(|_| "DF_SMTP_EXPEDITEUR invalide".to_string())?;
        let mut b = match c.tls {
            Tls::Starttls => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&c.hote).map_err(|e| format!("SMTP : {e}"))?,
            Tls::Implicite => AsyncSmtpTransport::<Tokio1Executor>::relay(&c.hote).map_err(|e| format!("SMTP : {e}"))?,
            Tls::Aucun => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&c.hote),
        }
        .port(c.port)
        .timeout(Some(std::time::Duration::from_secs(30)));
        if let (Some(u), Some(p)) = (&c.utilisateur, &c.mot_de_passe) {
            b = b.credentials(Credentials::new(u.clone(), p.clone()));
        }
        Ok(FacteurSmtp { transport: b.build(), expediteur })
    }

    /// Message en texte brut ; adresse ou sujet portant un caractère de contrôle : refusés (aucun
    /// en-tête injectable).
    ///
    /// Story 5.4 : avec une pièce jointe, message en plusieurs parties (le texte du gabarit, puis le
    /// fichier PDF) ; avec une adresse de réponse, l'en-tête `Reply-To`. Le nom du fichier et
    /// l'adresse de réponse sont soumis au même refus des caractères de contrôle.
    pub fn message(&self, c: &CourrielSortant) -> Result<lettre::Message, String> {
        let controle = |t: &str| t.chars().any(char::is_control);
        if controle(&c.destinataire) || controle(&c.sujet) || c.repondre_a.as_deref().is_some_and(controle) || c.piece_jointe.as_ref().is_some_and(|p| controle(&p.nom) || p.nom.contains('"')) {
            return Err("courriel-invalide".into());
        }
        let a: Mailbox = c.destinataire.parse().map_err(|_| "destinataire-invalide".to_string())?;
        let mut b = lettre::Message::builder().from(self.expediteur.clone()).to(a).subject(c.sujet.clone());
        if let Some(r) = &c.repondre_a {
            b = b.reply_to(r.parse::<Mailbox>().map_err(|_| "reponse-invalide".to_string())?);
        }
        match &c.piece_jointe {
            None => b.header(ContentType::TEXT_PLAIN).body(c.corps.clone()),
            Some(p) => {
                let pdf = ContentType::parse("application/pdf").map_err(|_| "message-invalide".to_string())?;
                b.multipart(
                    MultiPart::mixed()
                        .singlepart(SinglePart::plain(c.corps.clone()))
                        .singlepart(Attachment::new(p.nom.clone()).body(p.octets.clone(), pdf)),
                )
            }
        }
        .map_err(|_| "message-invalide".to_string())
    }
}

/// Erreur SMTP réduite à une catégorie (sans l'adresse ni la réponse brute).
fn categorie(e: &lettre::transport::smtp::Error) -> String {
    let code = e.status().map(|c| format!(" {c}")).unwrap_or_default();
    if e.is_permanent() {
        format!("smtp-permanent{code}")
    } else if e.is_transient() {
        format!("smtp-transitoire{code}")
    } else if e.is_timeout() {
        "smtp-delai".into()
    } else if e.is_tls() {
        "smtp-tls".into()
    } else {
        "smtp-connexion".into()
    }
}

impl Facteur for FacteurSmtp {
    async fn envoyer(&self, c: &CourrielSortant) -> Result<(), String> {
        let m = self.message(c)?;
        self.transport.send(m).await.map(|_| ()).map_err(|e| categorie(&e))
    }
}

/// Dépôt dans la file, **dans la transaction ouverte** par l'écriture métier (même transaction du
/// propriétaire) : si l'une échoue, rien n'est écrit, ni l'une ni l'autre.
pub async fn deposer_dans(tx: &mut PgConnection, compte_id: &str, m: &Message, maintenant: i64) -> Result<String, RepoError> {
    deposer_avec(tx, compte_id, m, maintenant, None, None).await
}

/// Story 5.4 : dépose une remise de document — le message porte, dès son insertion, l'identifiant du
/// document émis (jamais le fichier) et l'adresse de réponse (contrainte `courriel_sortant_document_si_remise`).
pub async fn deposer_remise_dans(tx: &mut PgConnection, compte_id: &str, m: &Message, maintenant: i64, document: &str, repondre_a: Option<&str>) -> Result<String, RepoError> {
    deposer_avec(tx, compte_id, m, maintenant, Some(document), repondre_a).await
}

async fn deposer_avec(tx: &mut PgConnection, compte_id: &str, m: &Message, maintenant: i64, document: Option<&str>, repondre_a: Option<&str>) -> Result<String, RepoError> {
    let id = uuid::Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO courriel_sortant (id, compte_id, sorte, destinataire, sujet, corps, etat, tentatives, depose_le, prochain_essai_le, document_id, repondre_a) \
         VALUES ($1::uuid, $2::uuid, $3, $4, $5, $6, 'en_attente', 0, $7, $7, $8::uuid, $9)",
    )
    .bind(&id)
    .bind(crate::compte::uuid(compte_id)?)
    .bind(m.sorte.as_str())
    .bind(m.destinataire.as_str())
    .bind(&m.sujet)
    .bind(&m.corps)
    .bind(instant(maintenant))
    .bind(document)
    .bind(repondre_a)
    .execute(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    Ok(id)
}

/// La file, par le port du domaine : dépôt seul, dans sa propre transaction du propriétaire.
pub struct BoiteEnvoiSqlx {
    pool: PgPool,
}

impl BoiteEnvoiSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl BoiteEnvoi for BoiteEnvoiSqlx {
    async fn deposer(&self, compte_id: &str, m: &Message) -> Result<String, RepoError> {
        let mut tx = transaction_proprietaire(&self.pool, compte_id).await?;
        let id = deposer_dans(&mut tx, compte_id, m, crate::temps::maintenant()).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(id)
    }
}

/// Bilan d'un passage.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Bilan {
    pub envoyes: usize,
    pub echecs: usize,
}

/// Envoie au plus `lot` messages en attente et mûrs (`seul` : ce message-là seulement, la tentative
/// qui suit le dépôt), les plus anciens d'abord. Chaque message est verrouillé le temps de son envoi
/// (`SKIP LOCKED`). Succès : `envoye`, **corps effacé** ; échec : tentative comptée, reprise
/// différée, `echoue` au-delà de [`TENTATIVES_MAX`]. `permettre_fictifs` n'est vrai que dans les
/// tests (facteur d'essai) : en service, un domaine fictif n'est jamais servi.
pub async fn vider_boite<F: Facteur>(
    pool: &PgPool,
    facteur: &F,
    lot: i64,
    seul: Option<&str>,
    maintenant: i64,
    permettre_fictifs: bool,
) -> Result<Bilan, RepoError> {
    let mut bilan = Bilan::default();
    let mut tx = transaction_plateforme(pool, AccesPlateforme::EnvoiCourriels).await?;
    type Ligne = (String, String, String, Option<String>, i32, String, Option<String>, Option<String>);
    let lignes: Vec<Ligne> = sqlx::query_as(
        "SELECT id::text, destinataire, sujet, corps, tentatives, compte_id::text, document_id::text, repondre_a FROM courriel_sortant \
         WHERE etat = 'en_attente' AND prochain_essai_le <= $1 AND depose_le > $2 AND ($3::text IS NULL OR id = $3::uuid) \
         ORDER BY depose_le, id LIMIT $4 FOR UPDATE SKIP LOCKED",
    )
    .bind(instant(maintenant))
    .bind(instant(maintenant - FRAICHEUR_S))
    .bind(seul)
    .bind(lot)
    .fetch_all(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    for (id, destinataire, sujet, corps, tentatives, compte, document, repondre_a) in lignes {
        let Some(corps) = corps else { continue };
        if domaine_fictif(&destinataire) && !permettre_fictifs {
            continue;
        }
        // Story 5.4 : le fichier du document, fabriqué maintenant depuis l'instantané, jamais gardé.
        // Un refus définitif (document qui n'est plus « émis », fichier au-delà de la borne) : le
        // message n'est pas retenté, sa catégorie le nomme au professionnel.
        let piece_jointe = match &document {
            None => None,
            Some(doc) => match crate::rendu::piece_jointe(pool, &compte, doc).await {
                Ok(p) => Some(p),
                Err(categorie) => {
                    let definitif = categorie != "rendu-indisponible";
                    sqlx::query(
                        "UPDATE courriel_sortant SET tentatives = tentatives + 1, categorie_erreur = $2, prochain_essai_le = $3, \
                         etat = CASE WHEN $4 OR tentatives + 1 >= $5 THEN 'echoue' ELSE 'en_attente' END WHERE id = $1::uuid",
                    )
                    .bind(&id)
                    .bind(categorie)
                    .bind(instant(maintenant + (REPRISE_INITIALE_S << tentatives.clamp(0, 10))))
                    .bind(definitif)
                    .bind(TENTATIVES_MAX)
                    .execute(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                    bilan.echecs += 1;
                    continue;
                }
            },
        };
        let c = CourrielSortant { id: id.clone(), destinataire: destinataire.clone(), sujet, corps, repondre_a, piece_jointe };
        match facteur.envoyer(&c).await {
            Ok(()) => {
                // Story 5.4 : la remise faite laisse sa trace, en ajout seul, rattachée au document.
                if let Some(doc) = &document {
                    sqlx::query(
                        "INSERT INTO trace_remise (id, compte_id, document_id, voie, destinataire, courriel_id, remise_le) \
                         VALUES ($1::uuid, $2::uuid, $3::uuid, 'courriel', $4, $5::uuid, $6)",
                    )
                    .bind(uuid::Uuid::new_v4().to_string())
                    .bind(&compte)
                    .bind(doc)
                    .bind(&destinataire)
                    .bind(&id)
                    .bind(instant(maintenant))
                    .execute(&mut *tx)
                    .await
                    .map_err(erreur_depot)?;
                }
                sqlx::query(
                    "UPDATE courriel_sortant SET etat = 'envoye', corps = NULL, envoye_le = $2, tentatives = tentatives + 1, \
                     categorie_erreur = NULL WHERE id = $1::uuid",
                )
                .bind(&id)
                .bind(instant(maintenant))
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
                bilan.envoyes += 1;
            }
            Err(e) => {
                let categorie: String = e.chars().take(64).collect();
                let n = tentatives + 1;
                let reprise = maintenant + (REPRISE_INITIALE_S << (n - 1).clamp(0, 10));
                sqlx::query(
                    "UPDATE courriel_sortant SET tentatives = $2, categorie_erreur = $3, prochain_essai_le = $4, \
                     etat = CASE WHEN $2 >= $5 THEN 'echoue' ELSE 'en_attente' END WHERE id = $1::uuid",
                )
                .bind(&id)
                .bind(n)
                .bind(categorie)
                .bind(instant(reprise))
                .bind(TENTATIVES_MAX)
                .execute(&mut *tx)
                .await
                .map_err(erreur_depot)?;
                bilan.echecs += 1;
            }
        }
    }
    tx.commit().await.map_err(erreur_depot)?;
    Ok(bilan)
}

/// Lance la tâche d'envoi : un passage par minute, et un passage **aussitôt** à chaque signal
/// (message attendu devant l'écran, déposé à l'instant). Rend le signal. Écrite à neuf sur le modèle
/// de la tâche de `http-a/src/bin/serveur.rs` de Carnet (passage périodique), plus le signal.
pub fn lancer_tache<F: Facteur + Send + Sync + 'static>(pool: PgPool, facteur: F, permettre_fictifs: bool) -> std::sync::Arc<tokio::sync::Notify> {
    let signal = std::sync::Arc::new(tokio::sync::Notify::new());
    let attente = signal.clone();
    tokio::spawn(async move {
        loop {
            match vider_boite(&pool, &facteur, 50, None, crate::temps::maintenant(), permettre_fictifs).await {
                Ok(b) if b.envoyes + b.echecs > 0 => eprintln!("courriels : {} envoyé(s), {} échec(s)", b.envoyes, b.echecs),
                Ok(_) => {}
                Err(_) => eprintln!("courriels : file illisible (base indisponible ?)"),
            }
            let _ = tokio::time::timeout(std::time::Duration::from_secs(60), attente.notified()).await;
        }
    });
    signal
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conf(paires: &[(&str, &str)]) -> Result<Option<ConfigSmtp>, String> {
        let v: Vec<(String, String)> = paires.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        ConfigSmtp::depuis(move |k| v.iter().find(|(c, _)| c == k).map(|(_, x)| x.clone()))
    }

    #[test] // @happy — sans hôte : aucun envoi ; avec : STARTTLS par défaut, TLS implicite sur 465
    fn configuration() {
        assert!(conf(&[]).unwrap().is_none());
        let c = conf(&[("DF_SMTP_HOTE", "smtp.exemple.invalid"), ("DF_SMTP_EXPEDITEUR", "Devis-Factures <envoi@exemple.invalid>")]).unwrap().unwrap();
        assert_eq!((c.port, c.tls), (587, Tls::Starttls));
        let c = conf(&[("DF_SMTP_HOTE", "smtp.exemple.invalid"), ("DF_SMTP_PORT", "465"), ("DF_SMTP_EXPEDITEUR", "e@exemple.invalid")]).unwrap().unwrap();
        assert_eq!(c.tls, Tls::Implicite);
    }

    #[test] // @security — la liaison d'envoi est chiffrée : le clair n'est permis que vers la machine même
    fn clair_refuse_hors_machine() {
        let e = conf(&[("DF_SMTP_HOTE", "smtp.exemple.invalid"), ("DF_SMTP_TLS", "aucun"), ("DF_SMTP_EXPEDITEUR", "e@x.invalid")]).err().unwrap();
        assert!(e.contains("clair refusée"), "{e}");
        assert!(conf(&[("DF_SMTP_HOTE", "127.0.0.1"), ("DF_SMTP_TLS", "aucun"), ("DF_SMTP_EXPEDITEUR", "e@x.invalid")]).unwrap().is_some());
        assert!(conf(&[("DF_SMTP_HOTE", "h"), ("DF_SMTP_TLS", "ssl3"), ("DF_SMTP_EXPEDITEUR", "e@x.invalid")]).is_err());
        assert!(conf(&[("DF_SMTP_HOTE", "h")]).is_err(), "expéditeur exigé");
    }

    fn facteur_local() -> FacteurSmtp {
        let c = conf(&[("DF_SMTP_HOTE", "127.0.0.1"), ("DF_SMTP_TLS", "aucun"), ("DF_SMTP_EXPEDITEUR", "Devis-Factures <envoi@exemple.invalid>")]).unwrap().unwrap();
        FacteurSmtp::new(&c).unwrap()
    }

    fn remise(nom: &str, repondre_a: Option<&str>) -> CourrielSortant {
        CourrielSortant {
            id: "x".into(),
            destinataire: "client@exemple.invalid".into(),
            sujet: "Le devis D-1 — Atelier".into(),
            corps: "Bonjour".into(),
            repondre_a: repondre_a.map(Into::into),
            piece_jointe: Some(PieceJointe { nom: nom.into(), octets: b"%PDF-1.7 essai".to_vec() }),
        }
    }

    #[test] // @happy — story 5.4 : message en plusieurs parties, le texte puis le fichier joint, sous son nom ; réponses à l'adresse du compte
    fn remise_en_plusieurs_parties() {
        let m = facteur_local().message(&remise("devis-D-1.pdf", Some("pro@exemple.invalid"))).unwrap();
        let brut = String::from_utf8(m.formatted()).unwrap();
        assert!(brut.contains("multipart/mixed"), "{brut}");
        assert!(brut.contains("Content-Disposition: attachment; filename=\"devis-D-1.pdf\""), "{brut}");
        assert!(brut.contains("Content-Type: application/pdf"), "{brut}");
        assert!(brut.contains("Reply-To: pro@exemple.invalid"), "{brut}");
        assert!(!brut.contains("http://") && !brut.contains("https://"), "aucun lien");
    }

    #[test] // @security — story 5.4 : nom de fichier ou adresse de réponse piégés : rien ne part
    fn remise_entetes_non_injectables() {
        let f = facteur_local();
        assert!(f.message(&remise("devis\r\nBcc: x@y.invalid.pdf", None)).is_err());
        assert!(f.message(&remise("devis\".pdf", None)).is_err());
        assert!(f.message(&remise("devis-1.pdf", Some("pro@x.invalid\r\nBcc: y@z.invalid"))).is_err());
        let sans = CourrielSortant { piece_jointe: None, ..remise("d.pdf", None) };
        let brut = String::from_utf8(f.message(&sans).unwrap().formatted()).unwrap();
        assert!(!brut.contains("multipart") && !brut.contains("Reply-To"), "un message sans pièce jointe reste en texte brut");
    }

    #[test] // @security — domaines fictifs jamais servis
    fn fictifs() {
        for a in ["a@exemple.fr", "a@b.invalid", "a@x.test", "A@EXAMPLE.COM"] {
            assert!(domaine_fictif(a), "{a}");
        }
        assert!(!domaine_fictif("awa@orange.ne"));
    }
}
