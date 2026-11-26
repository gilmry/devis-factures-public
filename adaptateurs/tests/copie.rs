//! Story 1.5 — la copie structurée des données d'un compte, sur PostgreSQL réel — `#[ignore]` :
//! joué par le gate `integration`, dans les deux modes d'isolation. Un compte fourni par le chemin
//! du service (aides reprises de `paiements.rs`) : entreprise, client courant et client archivé,
//! prestation, brouillon à rattacher, facture émise payée, remise tracée, document en attente de
//! certification ; puis sa copie, lue d'une seule transaction **en lecture seule et répétable**,
//! jamais rien d'un autre compte, aucun secret ; et l'archive écrite puis relue complète.
#![allow(dead_code)]
use adaptateurs::avertissement::DepotAvertissementsSqlx;
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::factures::emission::DepotFacturesSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::proprietaire::transaction_proprietaire;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use application::avertissement::PresenterAvertissement;
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::factures::emission::EmettreFacture;
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::{avertissement_d_emission, DocumentEmis, TypeDocument};
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::factures::{EmissionFactures, EtatDeLaFacture};
use domaine::identite::Adresse;
use adaptateurs::paiements::DepotPaiementsSqlx;
use application::paiements::NoterPaiement;
use application::ErreurApplication;
use coeur::paiement::moyens_de_paiement;
use domaine::paiements::SaisiePaiement;
use sqlx::PgPool;

async fn pool() -> PgPool {
    let pool = adaptateurs::connect_pool().await.expect("base du harnais (DF_DB_*)");
    adaptateurs::migrations::up(&pool).await.expect("migrations");
    pool
}

fn date() -> DateCalendaire {
    adaptateurs::profils::date_du_jour()
}

fn nouvel_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Le premier profil livré, et un régime sous lequel une ligne porte un traitement.
fn profil() -> (&'static Profil, String) {
    let cat = catalogue_livre();
    let code = cat.codes()[0];
    let p = cat.profil(code).unwrap();
    let regime = profil_offert(p, date())
        .regimes
        .into_iter()
        .map(|r| r.id)
        .find(|r| regle_pour(p, r, date()).is_some_and(|g| g.impose.is_some() || !g.traitements.is_empty()))
        .expect("un régime envoyable au profil livré");
    (p, regime)
}

/// Un compte neuf : entreprise nommée, pays et régime du profil livré choisis, un client.
async fn compte(pool: &PgPool) -> (Contexte, String) {
    let a = Adresse::new(&format!("copie-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de la facture".into(), ..Default::default() })
        .await
        .unwrap();
    let (p, regime) = profil();
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }
        .executer(&ctx, Some(1), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] })
        .await
        .unwrap();
    let client = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&ctx, &client, &SaisieClient { nom: "Awa Essai".into(), type_client: Some(TypeDeClient::Entreprise), ..Default::default() })
        .await
        .unwrap();
    (ctx, client)
}

/// Un brouillon de facture complet du compte (client facultatif), posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: Option<&str>) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(client.map(str::to_string), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), None);
    let id = nouvel_id();
    DepotDevisSqlx::factures(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

/// Montre l'avertissement de la facture (6.10) : sa trace est gardée ; rend le texte (ou `None`).
async fn avertir(pool: &PgPool, ctx: &Contexte, id: &str) -> Option<String> {
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }
        .executer(ctx, id, TypeDocument::Facture)
        .await
        .unwrap()
}

/// Le profil livré exige-t-il un avertissement avant une facture, aujourd'hui ?
fn avertissement_exige() -> bool {
    let (p, _) = profil();
    avertissement_d_emission(p, TypeDocument::Facture, date()).unwrap().is_some()
}

async fn emettre(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::factures(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let (factures, avertissements) = (DepotFacturesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    let (horloge, coeur) = (HorlogeDuFuseau::systeme(), identite());
    let lecture = EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &horloge,
        catalogue: catalogue_livre(),
        coeur: &coeur,
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    };
    EmettreFacture { lecture: &lecture, factures: &factures, avertissements: &avertissements }.executer(ctx, id, Some(depuis), &nouvel_id()).await
}

async fn etat(pool: &PgPool, ctx: &Contexte, id: &str) -> (EtatDeLaFacture, u64, Option<String>) {
    let e = DepotFacturesSqlx::new(pool.clone()).etat(&ctx.compte_id, id).await.unwrap().unwrap();
    (e.etat, e.version.valeur(), e.document)
}

async fn documents(pool: &PgPool, ctx: &Contexte) -> i64 {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM document_emis WHERE compte_id = $1::uuid").bind(&ctx.compte_id).fetch_one(&mut *tx).await.unwrap();
    tx.commit().await.unwrap();
    n
}

/// Une écriture directe sur la base, sous le rôle du propriétaire ; rend son issue.
async fn ecrire(pool: &PgPool, ctx: &Contexte, sql: &str, id: &str) -> Result<u64, sqlx::Error> {
    let mut tx = transaction_proprietaire(pool, &ctx.compte_id).await.unwrap();
    let r = sqlx::query(sql).bind(&ctx.compte_id).bind(id).execute(&mut *tx).await;
    match r {
        Ok(r) => {
            tx.commit().await.unwrap();
            Ok(r.rows_affected())
        }
        Err(e) => {
            tx.rollback().await.ok();
            Err(e)
        }
    }
}


/// Une facture émise du compte : son identifiant.
async fn facture_emise(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let f = brouillon(pool, ctx, Some(client)).await;
    avertir(pool, ctx, &f).await;
    emettre(pool, ctx, &f, 1).await.unwrap();
    f
}

fn saisie(somme: &str, moyen: &str) -> SaisiePaiement {
    SaisiePaiement { date: date().to_string(), somme: somme.into(), moyen: moyen.into(), note: Some("reçu au comptoir".into()) }
}

fn moyens() -> Vec<String> {
    let (p, _) = profil();
    moyens_de_paiement(p, date()).into_iter().map(|m| m.cle).collect()
}

async fn noter(pool: &PgPool, ctx: &Contexte, f: &str, s: &SaisiePaiement) -> Result<application::paiements::PaiementNote, ErreurApplication> {
    let depot = DepotPaiementsSqlx::new(pool.clone());
    NoterPaiement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), paiements: &depot }.executer(ctx, f, s, &nouvel_id()).await
}

use adaptateurs::archive;
use adaptateurs::copie::DonneesCopieSqlx;
use adaptateurs::proprietaire::transaction_proprietaire_lecture;
use adaptateurs::rendu::RenduTypst;
use adaptateurs::RealClock;
use application::copie::CopierDonnees;
use domaine::copie::{DonneesCopie, MOTIF_NON_EMIS};
use adaptateurs::avoirs::DepotAvoirsSqlx;
use application::avoirs::{AvoirEmis, Credit, EmettreAvoir};
use domaine::avoirs::SaisieAvoir;

async fn copier(pool: &PgPool, ctx: &Contexte) -> application::copie::CopieProduite {
    let donnees = DonneesCopieSqlx { pool: pool.clone() };
    CopierDonnees { donnees: &donnees, rendu: &RenduTypst, catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), clock: &RealClock, octets_max: 5 * 1024 * 1024 }
        .executer(ctx)
        .await
        .unwrap()
}

/// Un compte fourni : client courant et archivé, prestation, brouillon de devis à rattacher, facture
/// émise avec un paiement et une remise tracée. Rend (contexte, client, facture émise : document).
async fn fourni(pool: &PgPool) -> (Contexte, String, String) {
    let (a, client) = compte(pool).await;
    let f = facture_emise(pool, &a, &client).await;
    let document = etat(pool, &a, &f).await.2.unwrap();
    let m = moyens().remove(0);
    noter(pool, &a, &f, &saisie("100", &m)).await.unwrap();
    brouillon_de_devis(pool, &a).await;
    let archive = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&a, &archive, &SaisieClient { nom: "Ancien client".into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() })
        .await
        .unwrap();
    ecrire(pool, &a, "UPDATE client SET archive_le = now() WHERE compte_id = $1::uuid AND id = $2::uuid", &archive).await.unwrap();
    ecrire(
        pool,
        &a,
        "INSERT INTO prestation (id, compte_id, designation, designation_cle, unite, prix_unitaire, monnaie, version, cree_le, modifie_le) \
         SELECT $2::uuid, $1::uuid, 'Pose', 'pose', 'm²', 2500, monnaie, 1, now(), now() FROM document_emis WHERE compte_id = $1::uuid LIMIT 1",
        &nouvel_id(),
    )
    .await
    .unwrap();
    ecrire(
        pool,
        &a,
        "INSERT INTO trace_remise (id, compte_id, document_id, voie, destinataire, courriel_id, remise_le) VALUES (gen_random_uuid(), $1::uuid, $2::uuid, 'courriel', 'client@exemple.invalid', gen_random_uuid(), now())",
        &document,
    )
    .await
    .unwrap();
    (a, client, document)
}

/// Un brouillon de devis sans client (« à rattacher »).
async fn brouillon_de_devis(pool: &PgPool, ctx: &Contexte) -> String {
    let ligne = LigneDevis::relue("Étude".into(), QuantiteExacte::analyser("1.25").unwrap(), None);
    let b = BrouillonDeDevis::relu(None, vec![ligne], None, None, None);
    let id = nouvel_id();
    DepotDevisSqlx::new(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

/// Un document en attente de certification, écrit directement (aucun chemin du service ne le fait encore).
async fn en_attente(pool: &PgPool, ctx: &Contexte) -> String {
    let id = nouvel_id();
    ecrire(
        pool,
        ctx,
        "INSERT INTO document_emis (id, compte_id, type_document, etat, emis_le, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, instantane, empreinte_contenu) \
         SELECT $2::uuid, $1::uuid, 'facture', 'en_attente_de_certification', emis_le, fuseau, base_des_fuseaux, profil_code, profil_revision, profil_empreinte, coeur_version, coeur_empreinte, monnaie, '{}', encode(sha256('{}'::bytea), 'hex') \
         FROM document_emis WHERE compte_id = $1::uuid LIMIT 1",
        &id,
    )
    .await
    .unwrap();
    id
}

fn sha256_hex(o: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(o).iter().map(|b| format!("{b:02x}")).collect()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — tout le compte, d'une lecture : entreprise et identité, clients (archivé compris), prestation,
// brouillon à rattacher, facture émise avec son paiement et sa remise ; l'instantané recopié tel quel
// (son empreinte se recalcule) ; le fichier présentable est un vrai PDF ; l'archive écrite se relit complète
async fn compte_fourni_copie_entiere() {
    let pool = pool().await;
    let (a, client, document) = fourni(&pool).await;
    let copie = copier(&pool, &a).await;
    let d = &copie.donnees;
    assert_eq!(d.entreprise.as_ref().unwrap().nom, "Atelier de la facture");
    assert_eq!(copie.profil.as_ref().unwrap().code, profil().0.code());
    assert_eq!(d.clients.len(), 2);
    assert!(d.clients.iter().any(|c| c.id == client && c.archive_le.is_none()));
    assert!(d.clients.iter().any(|c| c.nom == "Ancien client" && c.archive_le.as_deref().is_some_and(|t| t.ends_with('Z'))));
    assert_eq!(d.prestations.len(), 1);
    let prix = d.prestations[0].prix_unitaire.as_ref().unwrap();
    assert_eq!((prix.unites_mineures, prix.decimales.is_some()), (2500, true));
    let devis: Vec<_> = d.brouillons.iter().filter(|b| b.type_document == "devis").collect();
    assert_eq!(devis.len(), 1);
    assert!(devis[0].client_id.is_none(), "à rattacher");
    assert_eq!(devis[0].lignes[0].quantite, "1.25");
    assert!(d.brouillons.iter().all(|b| b.type_document == "devis"), "la facture émise n'est plus un brouillon");
    assert_eq!(d.documents_emis.len(), 1);
    let doc = &d.documents_emis[0];
    assert_eq!((doc.id.as_str(), doc.etat_emission.as_str(), doc.etat_suivi.as_deref()), (document.as_str(), "emis", Some("emise")));
    assert_eq!(sha256_hex(doc.instantane.as_bytes()), doc.empreinte_contenu, "l'empreinte se recalcule sur l'instantané recopié");
    assert_eq!(doc.paiements.len(), 1);
    assert_eq!(doc.paiements[0].montant.unites_mineures, 100 * 10i64.pow(u32::from(doc.paiements[0].montant.decimales.unwrap())));
    assert_eq!(doc.remises.len(), 1);
    assert_eq!(doc.remises[0].destinataire, "client@exemple.invalid");
    let f = &copie.fichiers[0];
    assert!(f.octets.as_ref().unwrap().starts_with(b"%PDF-"));
    assert!(f.chemin.as_deref().unwrap().starts_with("documents/facture-"));
    let entrees = vec![archive::Entree::new("documents/x.pdf", f.octets.clone().unwrap())];
    let o = archive::ecrire(&entrees, &serde_json::Map::new()).unwrap();
    assert_eq!(archive::relire(&o).unwrap().entrees, entrees);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — croisement de 1.5 et de 6.5 (rapprochement des deux voies de S11) : un avoir émis entre
// dans la copie comme un document émis de plus, il cite la facture qu'il corrige, son instantané se
// recopie tel quel et son fichier présentable est un vrai PDF, rangé sous la clé générique du type
async fn la_copie_porte_les_avoirs() {
    let pool = pool().await;
    let (a, client) = compte(&pool).await;
    let f = facture_emise(&pool, &a, &client).await;
    let facture = etat(&pool, &a, &f).await.2.unwrap();
    let avoir = nouvel_id();
    let (reglages, avertissements) = (DepotReglagesSqlx::new(pool.clone()), DepotAvertissementsSqlx::new(pool.clone()));
    PresenterAvertissement { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), reglages: &reglages, avertissements: &avertissements }
        .executer(&a, &avoir, TypeDocument::Avoir)
        .await
        .unwrap();
    let (avoirs, numerotations, logos) = (DepotAvoirsSqlx::new(pool.clone()), DepotNumerotationSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()));
    let coeur = identite();
    let credit = Credit::Lignes(SaisieAvoir { lignes: vec![(0, "1".into())], motif: Some("Erreur de quantité".into()) });
    let emis = EmettreAvoir { catalogue: catalogue_livre(), horloge: &HorlogeDuFuseau::systeme(), avoirs: &avoirs, avertissements: &avertissements, numerotations: &numerotations, logos: &logos, coeur: &coeur }
        .executer(&a, &f, &avoir, &credit)
        .await
        .unwrap();
    let AvoirEmis::Emis(emis) = &emis else { panic!("émis") };
    let copie = copier(&pool, &a).await;
    let d = &copie.donnees;
    assert_eq!(d.documents_emis.len(), 2, "la facture et son avoir");
    let doc = d.documents_emis.iter().find(|x| x.type_document == "avoir").expect("l'avoir est dans la copie");
    assert_eq!(doc.id.as_str(), emis.id().as_str());
    assert_eq!(doc.document_origine.as_deref(), Some(facture.as_str()), "l'avoir cite la facture");
    assert_eq!(sha256_hex(doc.instantane.as_bytes()), doc.empreinte_contenu);
    let origine = d.documents_emis.iter().find(|x| x.id == facture).unwrap();
    assert_eq!((origine.type_document.as_str(), origine.document_origine.as_deref()), ("facture", None));
    let fichier = copie.fichiers.iter().find(|x| x.document_id == doc.id).unwrap();
    assert!(fichier.motif_absence.is_none(), "motif : {:?}", fichier.motif_absence);
    assert!(fichier.octets.as_ref().unwrap().starts_with(b"%PDF-"));
    assert!(fichier.chemin.as_deref().unwrap().starts_with("documents/avoir-"));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — la copie de B ne porte rien de A (ni client, ni document, ni paiement) ; la copie de A ne
// porte rien de B
async fn rien_d_un_autre_compte() {
    let pool = pool().await;
    let (a, _, doc_a) = fourni(&pool).await;
    let (b, _, doc_b) = fourni(&pool).await;
    let ca = copier(&pool, &a).await;
    let cb = copier(&pool, &b).await;
    let ids = |c: &application::copie::CopieProduite| -> Vec<String> {
        let d = &c.donnees;
        d.clients.iter().map(|x| x.id.clone()).chain(d.prestations.iter().map(|x| x.id.clone())).chain(d.brouillons.iter().map(|x| x.id.clone())).chain(d.documents_emis.iter().flat_map(|x| std::iter::once(x.id.clone()).chain(x.paiements.iter().map(|p| p.id.clone())))).collect()
    };
    let (ia, ib) = (ids(&ca), ids(&cb));
    assert!(ia.contains(&doc_a) && ib.contains(&doc_b));
    assert!(ia.iter().all(|x| !ib.contains(x)), "aucun identifiant commun");
    // Un identifiant illisible ne lit rien (refus nommé, aucune ligne).
    assert!(DonneesCopieSqlx { pool: pool.clone() }.lire("pas-un-uuid").await.is_err());
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — compte vide (aucune entreprise) : copie vide, rendue ; document en attente de certification :
// présent, sans fichier, avec son motif
async fn vide_et_en_attente() {
    let pool = pool().await;
    let adresse = Adresse::new(&format!("copie-vide-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&adresse, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let vide = copier(&pool, &Contexte { compte_id: id, session_id: nouvel_id() }).await;
    assert!(vide.donnees.entreprise.is_none() && vide.donnees.clients.is_empty() && vide.fichiers.is_empty() && vide.profil.is_none());
    assert!(vide.nom.starts_with("copie-donnees-") && vide.nom.ends_with(".zip"));
    let (a, _, _) = fourni(&pool).await;
    let attente = en_attente(&pool, &a).await;
    let copie = copier(&pool, &a).await;
    let i = copie.donnees.documents_emis.iter().position(|d| d.id == attente).unwrap();
    assert_eq!(copie.donnees.documents_emis[i].etat_emission, "en_attente_de_certification");
    assert_eq!((copie.fichiers[i].octets.is_none(), copie.fichiers[i].motif_absence.as_deref()), (true, Some(MOTIF_NON_EMIS)));
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — la lecture est **une** transaction en lecture répétable et seule : niveau et lecture seule
// lus de la base, une écriture y est refusée, une écriture d'ailleurs pendant la lecture n'y entre
// pas ; aucun secret du compte (empreinte du mot de passe) dans la copie
async fn lecture_repetable_seule_et_sans_secret() {
    let pool = pool().await;
    let (a, _, _) = fourni(&pool).await;
    let mut tx = transaction_proprietaire_lecture(&pool, &a.compte_id).await.unwrap();
    let niveau: String = sqlx::query_scalar("SELECT current_setting('transaction_isolation')").fetch_one(&mut *tx).await.unwrap();
    let seule: String = sqlx::query_scalar("SELECT current_setting('transaction_read_only')").fetch_one(&mut *tx).await.unwrap();
    assert_eq!((niveau.as_str(), seule.as_str()), ("repeatable read", "on"));
    let avant: i64 = sqlx::query_scalar("SELECT count(*) FROM client WHERE compte_id = $1::uuid").bind(&a.compte_id).fetch_one(&mut *tx).await.unwrap();
    // Une écriture d'ailleurs, validée pendant la lecture : la lecture ne la voit pas.
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&a, &nouvel_id(), &SaisieClient { nom: "Écrit pendant la copie".into(), type_client: Some(TypeDeClient::Particulier), ..Default::default() })
        .await
        .unwrap();
    let pendant: i64 = sqlx::query_scalar("SELECT count(*) FROM client WHERE compte_id = $1::uuid").bind(&a.compte_id).fetch_one(&mut *tx).await.unwrap();
    assert_eq!(pendant, avant, "un seul instantané de la base");
    let e = sqlx::query("UPDATE client SET notes = 'x' WHERE compte_id = $1::uuid").bind(&a.compte_id).execute(&mut *tx).await.unwrap_err();
    assert!(e.to_string().contains("read-only"), "{e}");
    tx.rollback().await.ok();
    // Les colonnes lues ne touchent aucune table globale : la copie ne porte pas l'empreinte « $argon2id$essai ».
    let copie = copier(&pool, &a).await;
    assert!(!format!("{:?}", copie.donnees).contains("argon2"));
    assert_eq!(copie.donnees.clients.len(), avant as usize + 1, "la copie suivante voit l'écriture validée");
}
