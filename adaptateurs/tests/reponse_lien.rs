//! Story 5.6 — le client accepte ou refuse par le lien, avec un code, sur PostgreSQL réel —
//! `#[ignore]` : joué par le gate `integration`, dans les deux modes d'isolation. Une transaction du
//! propriétaire par opération ; essai faux compté et gardé ; trace en ajout seul ; concurrence (deux
//! réponses, réponse et note du professionnel) : une seule compte. Aides reprises de `tests/lien.rs`.
use adaptateurs::clients::DepotClientsSqlx;
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::devis::DepotDevisSqlx;
use adaptateurs::emission::DepotDocumentsEmisSqlx;
use adaptateurs::entreprise::DepotEntreprisesSqlx;
use adaptateurs::envoi::DepotEnvoiSqlx;
use adaptateurs::horloge::HorlogeDuFuseau;
use adaptateurs::identifiants::DepotIdentifiantsSqlx;
use adaptateurs::identite_coeur::identite;
use adaptateurs::lien::LiensDocumentSqlx;
use adaptateurs::logo::DepotLogosSqlx;
use adaptateurs::numerotation::DepotNumerotationSqlx;
use adaptateurs::reglage::{catalogue_livre, DepotReglagesSqlx};
use adaptateurs::crypto::HacheurArgon2;
use adaptateurs::reponse::DepotSuiviSqlx;
use adaptateurs::reponse_lien::ReponsesParLienSqlx;
use application::chiffrage::regle_pour;
use application::clients::CreerClient;
use application::entreprise::EnregistrerEntreprise;
use application::envoi::{EnvoyerDevis, ErreurEnvoi};
use application::identite::Contexte;
use application::reglage::{profil_offert, ChoisirPaysEtRegime, SaisieReglage};
use coeur::commun::{DateCalendaire, QuantiteExacte};
use coeur::emission::DocumentEmis;
use coeur::profil::{CatalogueProfils, Profil};
use domaine::clients::{SaisieClient, TypeDeClient};
use domaine::devis::{BrouillonDeDevis, LigneDevis, MontantDeLigne};
use domaine::ecriture::DepotVersionne;
use domaine::entreprise::SaisieEntreprise;
use domaine::envoi::EnvoiDevis;
use domaine::identite::Adresse;
use domaine::lien::{IssueDemandeCode, IssueLien, IssueReponseParLien, LiensDocument, RefusCode, ReponsesParLien, UsageDuLien, CODE_ESSAIS_MAX, CODE_DEMANDES_MAX, CODE_VALIDITE_SECONDES};
use domaine::reponse::{IssueSuivi, SensReponse, SuiviDevis};
use domaine::version::Version;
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
async fn compte(pool: &PgPool, adresse_client: Option<&str>) -> (Contexte, String) {
    let a = Adresse::new(&format!("envoi-{}@exemple.invalid", uuid::Uuid::new_v4())).unwrap();
    let id = DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, "$argon2id$essai", 1_800_000_000).await.unwrap();
    let ctx = Contexte { compte_id: id, session_id: nouvel_id() };
    EnregistrerEntreprise { depot: &DepotEntreprisesSqlx::new(pool.clone()) }
        .executer(&ctx, None, &SaisieEntreprise { nom: "Atelier de l'envoi".into(), ..Default::default() })
        .await
        .unwrap();
    let (p, regime) = profil();
    ChoisirPaysEtRegime { depot: &DepotReglagesSqlx::new(pool.clone()), catalogue: catalogue_livre(), date: date(), documents: &DepotDocumentsEmisSqlx::new(pool.clone()) }
        .executer(&ctx, Some(1), &SaisieReglage { pays: p.code().into(), regime, declarations: vec![] })
        .await
        .unwrap();
    let client = nouvel_id();
    CreerClient { clients: &DepotClientsSqlx::new(pool.clone()) }
        .executer(&ctx, &client, &SaisieClient { nom: "Awa Essai".into(), type_client: Some(TypeDeClient::Entreprise), adresse_electronique: adresse_client.map(str::to_string), ..Default::default() })
        .await
        .unwrap();
    (ctx, client)
}

/// Un brouillon complet du compte, posé par le dépôt ; rend son identifiant.
async fn brouillon(pool: &PgPool, ctx: &Contexte, client: &str) -> String {
    let (p, regime) = profil();
    let regle = regle_pour(p, &regime, date()).unwrap();
    let traitement = if regle.impose.is_some() { None } else { regle.traitements.first().map(|t| t.id.clone()) };
    let ligne = LigneDevis::relue("Pose de carrelage".into(), QuantiteExacte::analyser("2.5").unwrap(), Some("m²".into()))
        .avec_prix(Some(MontantDeLigne::relu(150_000, regle.monnaie.code.clone())), None)
        .avec_traitement(traitement, None);
    let b = BrouillonDeDevis::relu(Some(client.into()), vec![ligne], Some(DateCalendaire::analyser("2026-12-31").unwrap()), Some("Accès par la cour".into()), None);
    let id = nouvel_id();
    DepotDevisSqlx::new(pool.clone()).inserer_si_absente(&ctx.compte_id, &id, &b).await.unwrap();
    id
}

async fn envoyer(pool: &PgPool, ctx: &Contexte, id: &str, depuis: u64) -> Result<DocumentEmis, ErreurEnvoi> {
    let (devis, envoi, logos, reglages) = (DepotDevisSqlx::new(pool.clone()), DepotEnvoiSqlx::new(pool.clone()), DepotLogosSqlx::new(pool.clone()), DepotReglagesSqlx::new(pool.clone()));
    let (numerotations, entreprises, identifiants, clients) =
        (DepotNumerotationSqlx::new(pool.clone()), DepotEntreprisesSqlx::new(pool.clone()), DepotIdentifiantsSqlx::new(pool.clone()), DepotClientsSqlx::new(pool.clone()));
    let document = nouvel_id();
    EnvoyerDevis {
        devis: &devis,
        envoi: &envoi,
        horloge: &HorlogeDuFuseau::systeme(),
        catalogue: catalogue_livre(),
        coeur: &identite(),
        logos: &logos,
        reglages: &reglages,
        numerotations: &numerotations,
        entreprises: &entreprises,
        identifiants: &identifiants,
        clients: &clients,
    }
    .executer(ctx, id, Some(depuis), &document)
    .await
}


const A: UsageDuLien = UsageDuLien::Acceptation;
const T0: i64 = 1_800_000_000;

fn hacheur() -> &'static HacheurArgon2 {
    static H: std::sync::OnceLock<HacheurArgon2> = std::sync::OnceLock::new();
    H.get_or_init(HacheurArgon2::new)
}

fn depot(pool: &PgPool) -> ReponsesParLienSqlx<'static, HacheurArgon2> {
    ReponsesParLienSqlx::new(pool.clone(), hacheur())
}

/// Un devis envoyé d'un compte neuf, son client avec (ou sans) adresse, et son lien :
/// (contexte, devis, jeton, adresse du client).
async fn lien_envoye(pool: &PgPool, avec_adresse: bool) -> (Contexte, String, String, String) {
    let adresse = format!("client-{}@exemple.invalid", uuid::Uuid::new_v4());
    let (ctx, client) = compte(pool, avec_adresse.then_some(adresse.as_str())).await;
    let id = brouillon(pool, &ctx, &client).await;
    envoyer(pool, &ctx, &id, 1).await.unwrap();
    let jeton = match LiensDocumentSqlx::new(pool.clone()).tirer(&ctx.compte_id, &id, A, T0).await.unwrap() {
        IssueLien::Tire(j) => j,
        IssueLien::Absent => panic!("aucun lien tiré"),
    };
    (ctx, id, jeton, adresse)
}

/// Le dernier code déposé dans la file pour ce compte (lu dans sa transaction du propriétaire).
async fn dernier_code(pool: &PgPool, compte: &str) -> (String, String) {
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(pool, compte).await.unwrap();
    let (destinataire, corps): (String, String) =
        sqlx::query_as("SELECT destinataire, corps FROM courriel_sortant WHERE sorte = 'code_reponse' ORDER BY depose_le DESC, id DESC LIMIT 1").fetch_one(&mut *tx).await.unwrap();
    let code = corps.lines().map(str::trim).find(|l| l.len() == 6 && l.bytes().all(|b| b.is_ascii_digit())).expect("code dans le message").to_string();
    (destinataire, code)
}

/// Les colonnes du code d'un lien : (empreinte du code, essais, demandes).
async fn code_en_base(pool: &PgPool, jeton: &str) -> (Option<String>, i32, i32) {
    sqlx::query_as("SELECT code_empreinte, code_essais, demandes FROM lien_document WHERE empreinte = $1")
        .bind(adaptateurs::jetons::empreinte(jeton))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Les traces de réponse d'un compte : (sens, par, adresse du code, version).
async fn traces(pool: &PgPool, compte: &str) -> Vec<(String, String, Option<String>, Option<i64>)> {
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(pool, compte).await.unwrap();
    sqlx::query_as("SELECT reponse, notee_par, adresse_code, version_devis FROM reponse_devis").fetch_all(&mut *tx).await.unwrap()
}

async fn demander(pool: &PgPool, jeton: &str, t: i64) -> IssueDemandeCode {
    depot(pool).demander_code(jeton, date(), t).await.unwrap()
}

async fn repondre(pool: &PgPool, jeton: &str, code: &str, sens: SensReponse, t: i64) -> IssueReponseParLien {
    depot(pool).repondre(jeton, code, sens, date(), t).await.unwrap()
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @happy — code demandé : déposé dans la file à l'adresse figée, seule son empreinte lente gardée ;
// le client accepte avec : devis accepté, version suivante, trace « client » (adresse, version) ; le
// professionnel lit une réponse « par le lien » ; le code est effacé. Même chose pour refuser.
async fn l56_happy_accepte_et_refuse() {
    let pool = pool().await;
    for sens in [SensReponse::Accepte, SensReponse::Refuse] {
        let (ctx, id, jeton, adresse) = lien_envoye(&pool, true).await;
        assert_eq!(demander(&pool, &jeton, T0).await, IssueDemandeCode::Deposee);
        let (destinataire, code) = dernier_code(&pool, &ctx.compte_id).await;
        assert_eq!(destinataire, adresse, "le code part à l'adresse figée au devis");
        let (empreinte, essais, demandes) = code_en_base(&pool, &jeton).await;
        let empreinte = empreinte.expect("code en cours");
        assert!(empreinte.starts_with("$argon2") && !empreinte.contains(&code), "empreinte lente seule");
        assert_eq!((essais, demandes), (0, 1));
        let IssueReponseParLien::Faite(lu) = repondre(&pool, &jeton, &code, sens, T0 + 60).await else { panic!("réponse non faite") };
        assert_eq!(lu.etat, sens.etat());
        assert_eq!(traces(&pool, &ctx.compte_id).await, vec![(sens.cle().to_string(), "client".to_string(), Some(adresse.clone()), Some(2))]);
        let e = DepotEnvoiSqlx::new(pool.clone()).etat(&ctx.compte_id, &id).await.unwrap().unwrap();
        assert_eq!((e.etat, e.version.valeur()), (sens.etat(), 3));
        let document: String = {
            let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
            sqlx::query_scalar("SELECT document_id::text FROM devis WHERE id = $1::uuid").bind(&id).fetch_one(&mut *tx).await.unwrap()
        };
        let notee = DepotSuiviSqlx::new(pool.clone()).reponse(&ctx.compte_id, &document).await.unwrap().unwrap();
        assert!(notee.par_le_lien && notee.sens == sens);
        assert_eq!(code_en_base(&pool, &jeton).await.0, None, "le code servi est effacé");
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @negative — lien inconnu ; aucune réponse sans code ; code faux : compté et gardé ; code périmé ;
// devis annulé ; client sans adresse : aucun code déposé
async fn l56_negative() {
    let pool = pool().await;
    for faux in ["", "pas-un-jeton", &"0".repeat(64)] {
        assert_eq!(demander(&pool, faux, T0).await, IssueDemandeCode::Absent, "{faux}");
        assert_eq!(repondre(&pool, faux, "123456", SensReponse::Accepte, T0).await, IssueReponseParLien::Absent, "{faux}");
    }
    let (ctx, _, jeton, _) = lien_envoye(&pool, true).await;
    assert_eq!(repondre(&pool, &jeton, "123456", SensReponse::Accepte, T0).await, IssueReponseParLien::Code(RefusCode::Aucun));
    demander(&pool, &jeton, T0).await;
    let (_, code) = dernier_code(&pool, &ctx.compte_id).await;
    let faux = if code == "000000" { "111111" } else { "000000" };
    assert_eq!(repondre(&pool, &jeton, faux, SensReponse::Accepte, T0).await, IssueReponseParLien::Code(RefusCode::Faux { restants: CODE_ESSAIS_MAX - 1 }));
    assert_eq!(code_en_base(&pool, &jeton).await.1, 1, "l'essai faux est compté et gardé");
    assert_eq!(repondre(&pool, &jeton, &code, SensReponse::Accepte, T0 + CODE_VALIDITE_SECONDES).await, IssueReponseParLien::Code(RefusCode::Perime));
    assert!(traces(&pool, &ctx.compte_id).await.is_empty(), "rien n'est écrit");

    let (ctx, id, jeton, _) = lien_envoye(&pool, true).await;
    DepotSuiviSqlx::new(pool.clone()).annuler(&ctx.compte_id, &id, Version::depuis(2).unwrap()).await.unwrap();
    assert!(matches!(demander(&pool, &jeton, T0).await, IssueDemandeCode::NeVautPlus(_)));
    assert!(matches!(repondre(&pool, &jeton, "123456", SensReponse::Accepte, T0).await, IssueReponseParLien::NeVautPlus(_)));

    let (ctx, _, jeton, _) = lien_envoye(&pool, false).await;
    assert_eq!(demander(&pool, &jeton, T0).await, IssueDemandeCode::SansAdresse);
    let deposes: i64 = {
        let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
        sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE sorte = 'code_reponse'").fetch_one(&mut *tx).await.unwrap()
    };
    assert_eq!(deposes, 0);
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @edge — deux réponses au même instant : une seule compte ; une réponse pendant que le
// professionnel note la sienne : une seule compte ; code demandé plusieurs fois (le dernier seul
// vaut, demandes comptées) ; lien redemandé : le code en cours ne vaut plus
async fn l56_edge_concurrence_et_demandes() {
    let pool = pool().await;
    // Deux réponses du client au même instant.
    let (ctx, _, jeton, _) = lien_envoye(&pool, true).await;
    demander(&pool, &jeton, T0).await;
    let (_, code) = dernier_code(&pool, &ctx.compte_id).await;
    let (r1, r2) = tokio::join!(repondre(&pool, &jeton, &code, SensReponse::Accepte, T0 + 1), repondre(&pool, &jeton, &code, SensReponse::Refuse, T0 + 1));
    let faites = [&r1, &r2].iter().filter(|r| matches!(r, IssueReponseParLien::Faite(_))).count();
    assert_eq!(faites, 1, "{r1:?} {r2:?}");
    assert!([&r1, &r2].iter().any(|r| matches!(r, IssueReponseParLien::NeVautPlus(_) | IssueReponseParLien::Code(RefusCode::Aucun))));
    assert_eq!(traces(&pool, &ctx.compte_id).await.len(), 1);

    // Le client répond pendant que le professionnel note une autre réponse.
    let (ctx, id, jeton, _) = lien_envoye(&pool, true).await;
    demander(&pool, &jeton, T0).await;
    let (_, code) = dernier_code(&pool, &ctx.compte_id).await;
    let suivi = DepotSuiviSqlx::new(pool.clone());
    let (client, pro) = tokio::join!(
        repondre(&pool, &jeton, &code, SensReponse::Accepte, T0 + 1),
        suivi.noter_reponse(&ctx.compte_id, &id, Version::depuis(2).unwrap(), SensReponse::Refuse)
    );
    let pro = pro.unwrap();
    let client_gagne = matches!(client, IssueReponseParLien::Faite(_));
    let pro_gagne = matches!(pro, IssueSuivi::Faite(_));
    assert!(client_gagne ^ pro_gagne, "une seule compte : {client:?} {pro:?}");
    let t = traces(&pool, &ctx.compte_id).await;
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].1, if client_gagne { "client" } else { "professionnel" });

    // Code demandé plusieurs fois ; puis trop de demandes dans l'heure.
    let (ctx, id, jeton, _) = lien_envoye(&pool, true).await;
    demander(&pool, &jeton, T0).await;
    let (_, premier) = dernier_code(&pool, &ctx.compte_id).await;
    demander(&pool, &jeton, T0 + 1).await;
    let (_, second) = dernier_code(&pool, &ctx.compte_id).await;
    if premier != second {
        assert!(matches!(repondre(&pool, &jeton, &premier, SensReponse::Accepte, T0 + 2).await, IssueReponseParLien::Code(RefusCode::Faux { .. })), "l'ancien code ne vaut plus");
    }
    for _ in 2..CODE_DEMANDES_MAX {
        assert_eq!(demander(&pool, &jeton, T0 + 3).await, IssueDemandeCode::Deposee);
    }
    assert_eq!(demander(&pool, &jeton, T0 + 4).await, IssueDemandeCode::TropDeDemandes);
    assert_eq!(code_en_base(&pool, &jeton).await.2, CODE_DEMANDES_MAX as i32);

    // Lien redemandé : le code en cours sur l'ancien lien ne vaut pas pour le nouveau.
    let (_, code) = dernier_code(&pool, &ctx.compte_id).await;
    let IssueLien::Tire(nouveau) = LiensDocumentSqlx::new(pool.clone()).tirer(&ctx.compte_id, &id, A, T0 + 5).await.unwrap() else { panic!() };
    assert_eq!(repondre(&pool, &jeton, &code, SensReponse::Accepte, T0 + 6).await, IssueReponseParLien::Absent, "l'ancien lien ne mène à rien");
    assert_eq!(repondre(&pool, &nouveau, &code, SensReponse::Accepte, T0 + 6).await, IssueReponseParLien::Code(RefusCode::Aucun), "aucun code sur le nouveau lien");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// @security — essais répétés : après cinq essais faux, même le bon code est refusé ; le code d'un lien
// ne vaut pas pour le lien d'un autre compte ; la trace ne se modifie pas ; la base refuse une trace
// « client » sans adresse ni version
async fn l56_security() {
    let pool = pool().await;
    let (ctx, _, jeton, _) = lien_envoye(&pool, true).await;
    demander(&pool, &jeton, T0).await;
    let (_, code) = dernier_code(&pool, &ctx.compte_id).await;
    let faux = if code == "000000" { "111111" } else { "000000" };
    for _ in 0..CODE_ESSAIS_MAX {
        let _ = repondre(&pool, &jeton, faux, SensReponse::Accepte, T0).await;
    }
    assert_eq!(repondre(&pool, &jeton, &code, SensReponse::Accepte, T0).await, IssueReponseParLien::Code(RefusCode::Epuise));
    assert!(traces(&pool, &ctx.compte_id).await.is_empty());

    let (b, _, jeton_b, _) = lien_envoye(&pool, true).await;
    demander(&pool, &jeton_b, T0).await;
    let (_, code_b) = dernier_code(&pool, &b.compte_id).await;
    let (c, _, jeton_c, _) = lien_envoye(&pool, true).await;
    demander(&pool, &jeton_c, T0).await;
    let (_, code_c) = dernier_code(&pool, &c.compte_id).await;
    if code_b != code_c {
        assert!(matches!(repondre(&pool, &jeton_c, &code_b, SensReponse::Accepte, T0).await, IssueReponseParLien::Code(RefusCode::Faux { .. })), "le code d'un autre lien");
    }
    let IssueReponseParLien::Faite(_) = repondre(&pool, &jeton_b, &code_b, SensReponse::Accepte, T0).await else { panic!("réponse de B") };
    assert!(traces(&pool, &c.compte_id).await.is_empty(), "rien chez C");

    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let r = sqlx::query("UPDATE reponse_devis SET adresse_code = 'autre@exemple.invalid'").execute(&mut *tx).await;
    assert!(r.is_err(), "la trace est en ajout seul");
    drop(tx);
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &b.compte_id).await.unwrap();
    let r = sqlx::query("INSERT INTO reponse_devis (compte_id, document_id, reponse, notee_le, notee_par) SELECT compte_id, document_id, 'accepte', now(), 'client' FROM devis LIMIT 1")
        .execute(&mut *tx)
        .await;
    assert!(r.is_err(), "une trace « client » porte adresse et version");
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Fusion du Sprint 7 (voies A et B), croisements, accepté puis refusé : un devis envoyé attend à
// l'accueil (7.4) ; son client est archivé (3.7) après l'envoi : le lien s'ouvre toujours (5.5), le
// code part à l'adresse figée par l'instantané (5.6), la réponse compte ; le suivi (7.2) la lit,
// l'accueil ne la compte plus parmi ce qui attend.
async fn fusion_s7_reponse_par_lien_suivi_accueil_client_archive() {
    use adaptateurs::suivi::AccueilSqlx;
    use application::clients::{IssueRetrait, RetirerClient};
    use application::suivi::{FiltreSuivi, LireAccueil, ListerDocuments};
    use domaine::envoi::EtatDuDevis;
    use domaine::suivi::EtatSuivi;
    let pool = pool().await;
    for (sens, etat) in [(SensReponse::Accepte, EtatSuivi::Accepte), (SensReponse::Refuse, EtatSuivi::Refuse)] {
        let (ctx, id, jeton, adresse) = lien_envoye(&pool, true).await;
        let lectures = AccueilSqlx::new(pool.clone());
        let accueil = LireAccueil { lectures: &lectures, aujourd_hui: date() }.executer(&ctx).await.unwrap();
        assert_eq!((accueil.en_attente.len(), accueil.en_attente_total), (1, 1), "le devis envoyé attend une réponse");

        let client: String = {
            let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
            sqlx::query_scalar("SELECT client_id::text FROM devis WHERE id = $1::uuid").bind(&id).fetch_one(&mut *tx).await.unwrap()
        };
        let IssueRetrait::Archive(_) = RetirerClient { clients: &DepotClientsSqlx::new(pool.clone()) }.executer(&ctx, &client, Some(1), true).await.unwrap() else {
            panic!("client cité : archivé")
        };
        let lu = LiensDocumentSqlx::new(pool.clone()).lire(&jeton, A).await.unwrap().expect("le lien s'ouvre toujours");
        assert_eq!(lu.etat, EtatDuDevis::Envoye);
        assert_eq!(demander(&pool, &jeton, T0).await, IssueDemandeCode::Deposee);
        let (destinataire, code) = dernier_code(&pool, &ctx.compte_id).await;
        assert_eq!(destinataire, adresse, "l'adresse figée, pas la fiche archivée");
        assert!(matches!(repondre(&pool, &jeton, &code, sens, T0 + 60).await, IssueReponseParLien::Faite(_)));

        let documents = ListerDocuments { documents: &lectures, aujourd_hui: date() }.executer(&ctx, &FiltreSuivi::default()).await.unwrap();
        assert_eq!(documents.iter().map(|d| d.etat).collect::<Vec<_>>(), [etat], "le suivi lit la réponse du client");
        let accueil = LireAccueil { lectures: &lectures, aujourd_hui: date() }.executer(&ctx).await.unwrap();
        assert_eq!((accueil.en_attente.len(), accueil.en_attente_total), (0, 0), "plus rien n'attend");
        assert_eq!(accueil.documents_recents[0].etat, etat);
    }
}

#[tokio::test]
#[ignore = "base réelle : gate integration"]
// Fusion du Sprint 8 (voie A dans V8), croisement de 5.6 et 6.1 : un devis accepté **par le client,
// avec le lien** se transforme en facture comme un devis accepté par le professionnel ; la facture
// naît avec son origine, le devis est « converti » ; le lien s'ouvre toujours et le montre accepté ;
// un code n'est plus délivré (rien n'attend de réponse), rien ne part dans la file.
async fn fusion_s8_transformer_un_devis_accepte_par_le_lien() {
    use adaptateurs::envoi::DepotEnvoiSqlx;
    use adaptateurs::factures::DepotConversionsSqlx;
    use domaine::devis::LecturesDevis;
    use domaine::envoi::EtatDuDevis;
    use domaine::factures::{Conversion, ConversionsDevis, OriginesFactures};
    use domaine::lien::EtatParLien;
    let pool = pool().await;
    let (ctx, id, jeton, _) = lien_envoye(&pool, true).await;
    assert_eq!(demander(&pool, &jeton, T0).await, IssueDemandeCode::Deposee);
    let (_, code) = dernier_code(&pool, &ctx.compte_id).await;
    assert!(matches!(repondre(&pool, &jeton, &code, SensReponse::Accepte, T0 + 60).await, IssueReponseParLien::Faite(_)));
    let codes_avant = traces(&pool, &ctx.compte_id).await.len();

    let facture = nouvel_id();
    let c = DepotConversionsSqlx::new(pool.clone());
    assert_eq!(c.convertir(&ctx.compte_id, &id, &facture).await.unwrap(), Conversion::Convertie);
    assert_eq!(c.origine(&ctx.compte_id, &facture).await.unwrap(), Some(id.clone()));
    let e = DepotEnvoiSqlx::new(pool.clone()).etat(&ctx.compte_id, &id).await.unwrap().unwrap();
    assert_eq!(e.etat, EtatDuDevis::Converti);
    let f = DepotDevisSqlx::factures(pool.clone()).lire(&ctx.compte_id, &facture).await.unwrap().expect("la facture née du devis");
    assert_eq!(f.brouillon.donnee.lignes().len(), 1);

    let lu = LiensDocumentSqlx::new(pool.clone()).lire(&jeton, A).await.unwrap().expect("le lien s'ouvre toujours");
    assert_eq!(lu.etat, EtatDuDevis::Converti);
    assert_eq!(demander(&pool, &jeton, T0 + 120).await, IssueDemandeCode::NeVautPlus(EtatParLien::Accepte), "converti : vu accepté par le client");
    assert_eq!(traces(&pool, &ctx.compte_id).await.len(), codes_avant, "aucune réponse de plus");
    let mut tx = adaptateurs::proprietaire::transaction_proprietaire(&pool, &ctx.compte_id).await.unwrap();
    let codes: i64 = sqlx::query_scalar("SELECT count(*) FROM courriel_sortant WHERE sorte = 'code_reponse'").fetch_one(&mut *tx).await.unwrap();
    assert_eq!(codes, 1, "le seul code de la réponse");
}
