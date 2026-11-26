//! Jeu d'essai du banc des parcours (S0.13) — **réservé au harnais** : aucune route du service ne
//! l'appelle et il n'est pas livré par le déploiement. Pose deux comptes actifs fictifs (adresses en
//! `.invalid`, uniques à chaque passage) avec le mot de passe donné, puis dépose dans la file des
//! courriels de A un message « nouveau mot de passe » et son lien, comme le fera la story 1.3.
//! Écrit sur la sortie : `<adresse de A> <adresse de B>`.
//! Usage : `jeu-essai <mot de passe> <adresse publique du service>`.
use adaptateurs::compte::DepotComptesSqlx;
use adaptateurs::courriel::BoiteEnvoiSqlx;
use adaptateurs::crypto::HacheurArgon2;
use adaptateurs::jetons::LiensSqlx;
use adaptateurs::temps::maintenant;
use application::identite::EmettreLien;
use domaine::courriel::{message, BoiteEnvoi, SorteCourriel};
use domaine::identite::{Adresse, Hacheur, UsageLien};

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(mdp), Some(base)) = (args.next(), args.next()) else {
        eprintln!("usage : jeu-essai <mot de passe> <adresse publique du service>");
        std::process::exit(2);
    };
    let pool = adaptateurs::connect_pool().await.unwrap_or_else(|e| {
        eprintln!("jeu d'essai : base injoignable ({e})");
        std::process::exit(1)
    });
    let h = HacheurArgon2::new();
    let empreinte = h.hacher(&mdp).await.expect("hachage");
    let suffixe = &uuid::Uuid::new_v4().to_string()[..8];
    let mut adresses = Vec::new();
    let mut ids = Vec::new();
    for nom in ["awa", "boubacar"] {
        let a = Adresse::new(&format!("{nom}-{suffixe}@parcours.invalid")).unwrap();
        ids.push(DepotComptesSqlx::new(pool.clone()).creer_actif_pour_essai(&a, &empreinte, maintenant()).await.expect("compte"));
        adresses.push(a);
    }
    let liens = LiensSqlx::new(pool.clone());
    let secret = EmettreLien { liens: &liens }.executer(&ids[0], UsageLien::NouveauMotDePasse, maintenant()).await.expect("lien");
    let m = message(SorteCourriel::NouveauMotDePasse, adresses[0].clone(), &base, &secret).expect("message");
    BoiteEnvoiSqlx::new(pool.clone()).deposer(&ids[0], &m).await.expect("dépôt");
    println!("{} {}", adresses[0].as_str(), adresses[1].as_str());
}
