//! Le fil de travail d'Actix n'est pas bloqué par le calcul d'un mot de passe (banc de montée en
//! charge, défaut 1 : `docs/pilotage/montee-en-charge.md`).
//!
//! Sur un serveur à un vCPU, le programme n'a **qu'un** fil de travail. Ce test monte un vrai
//! serveur Actix réduit à un fil (`workers(1)`), avec le vrai hacheur Argon2 de l'adaptateur : une
//! connexion (vérification d'un mot de passe) est lancée ; dès que la vérification a commencé, une
//! requête légère est envoyée. Elle doit recevoir sa réponse **avant** la fin de la connexion. Si
//! la vérification calculait sur le fil de travail, la requête légère attendrait la fin du calcul.
//! Aucune base : le test tourne dans le gate `unit`.
use actix_web::{web, App, HttpResponse, HttpServer};
use adaptateurs::crypto::HacheurArgon2;
use domaine::identite::Hacheur;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const MDP: &str = "un mot de passe assez long";

struct Etat {
    hacheur: HacheurArgon2,
    empreinte: String,
    commencee: AtomicBool,
}

async fn connexion(etat: web::Data<Etat>) -> HttpResponse {
    etat.commencee.store(true, Ordering::SeqCst);
    let ok = etat.hacheur.verifier(MDP, Some(&etat.empreinte)).await;
    HttpResponse::Ok().body(if ok { "oui" } else { "non" })
}

async fn legere() -> HttpResponse {
    HttpResponse::Ok().body("ok")
}

/// Une requête sur une connexion neuve ; rend l'instant où la réponse entière est reçue, et son corps.
fn demander(adresse: SocketAddr, methode: &str, chemin: &str) -> (Instant, String) {
    let mut flux = TcpStream::connect(adresse).expect("connexion au serveur d'essai");
    flux.set_read_timeout(Some(Duration::from_secs(120))).unwrap();
    write!(flux, "{methode} {chemin} HTTP/1.1\r\nHost: essai\r\nConnection: close\r\nContent-Length: 0\r\n\r\n").unwrap();
    let mut reponse = String::new();
    flux.read_to_string(&mut reponse).expect("réponse du serveur d'essai");
    let fin = Instant::now();
    assert!(reponse.starts_with("HTTP/1.1 200"), "{methode} {chemin} : {reponse}");
    (fin, reponse)
}

#[actix_web::test] // @edge — une requête légère répond pendant qu'une connexion se vérifie
async fn une_requete_legere_repond_pendant_qu_une_connexion_se_verifie() {
    let hacheur = HacheurArgon2::new();
    let empreinte = hacheur.hacher(MDP).await.unwrap();
    let etat = web::Data::new(Etat { hacheur, empreinte, commencee: AtomicBool::new(false) });
    let serveur = HttpServer::new({
        let etat = etat.clone();
        move || App::new().app_data(etat.clone()).route("/connexion", web::post().to(connexion)).route("/legere", web::get().to(legere))
    })
    .workers(1)
    .bind(("127.0.0.1", 0))
    .unwrap();
    let adresse = serveur.addrs()[0];
    let serveur = serveur.run();
    let poignee = serveur.handle();
    actix_web::rt::spawn(serveur);

    let (fin_legere, (fin_connexion, corps)) = tokio::task::spawn_blocking({
        let etat = etat.clone();
        move || {
            let connexion = std::thread::spawn(move || demander(adresse, "POST", "/connexion"));
            let limite = Instant::now() + Duration::from_secs(60);
            while !etat.commencee.load(Ordering::SeqCst) {
                assert!(Instant::now() < limite, "la connexion n'a pas commencé");
                std::thread::sleep(Duration::from_millis(1));
            }
            let (fin_legere, _) = demander(adresse, "GET", "/legere");
            (fin_legere, connexion.join().unwrap())
        }
    })
    .await
    .unwrap();
    poignee.stop(true).await;
    assert!(corps.ends_with("oui"), "le mot de passe juste est reconnu : {corps}");
    assert!(
        fin_legere < fin_connexion,
        "la requête légère a attendu la fin de la vérification du mot de passe ({:?} après elle)",
        fin_legere - fin_connexion
    );
}
