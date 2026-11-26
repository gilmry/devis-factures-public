//! Connexions gardées ouvertes (banc de montée en charge, défaut 2 :
//! `docs/pilotage/montee-en-charge.md`).
//!
//! Un client HTTP/1.1 garde la connexion ouverte entre deux requêtes et la réutilise. Si le serveur
//! la ferme pendant ce silence (`keep_alive`, 5 s par défaut dans actix-http 3.13.5), la requête
//! suivante part sur une connexion morte : le client lit « EOF » ou une remise à zéro, sans réponse.
//! Un `GET` est rejoué par la plupart des clients, un `POST` ou un `DELETE` ne l'est pas : c'est la
//! figure des coupures du banc. Ces tests montent un vrai serveur Actix et jouent ce silence sur une
//! même connexion. Aucune base : gate `unit`.
use actix_web::{web, App, HttpResponse, HttpServer};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

async fn reponse() -> HttpResponse {
    HttpResponse::Ok().body("ok")
}

/// Un serveur d'essai à un fil de travail, réglé comme le demande `keep_alive`.
fn serveur(keep_alive: Duration) -> (SocketAddr, actix_web::dev::ServerHandle) {
    let serveur = HttpServer::new(|| App::new().route("/essai", web::get().to(reponse)).route("/essai", web::post().to(reponse)))
        .workers(1)
        .keep_alive(keep_alive)
        .bind(("127.0.0.1", 0))
        .unwrap();
    let adresse = serveur.addrs()[0];
    let serveur = serveur.run();
    let poignee = serveur.handle();
    actix_web::rt::spawn(serveur);
    (adresse, poignee)
}

/// Une requête sur la connexion `flux`, gardée ouverte ; rend le statut, ou l'erreur du client
/// (« EOF » : le serveur a fermé la connexion sans répondre).
fn demander(flux: &mut BufReader<TcpStream>, methode: &str) -> Result<String, String> {
    write!(flux.get_mut(), "{methode} /essai HTTP/1.1\r\nHost: essai\r\nContent-Length: 0\r\n\r\n").map_err(|e| e.to_string())?;
    let mut ligne = String::new();
    if flux.read_line(&mut ligne).map_err(|e| e.to_string())? == 0 {
        return Err("EOF".into());
    }
    let statut = ligne.trim_end().to_string();
    let mut longueur = 0usize;
    loop {
        let mut entete = String::new();
        if flux.read_line(&mut entete).map_err(|e| e.to_string())? == 0 {
            return Err("EOF dans les en-têtes".into());
        }
        let entete = entete.trim_end();
        if entete.is_empty() {
            break;
        }
        if let Some((nom, valeur)) = entete.split_once(':') {
            if nom.eq_ignore_ascii_case("content-length") {
                longueur = valeur.trim().parse().unwrap();
            }
        }
    }
    let mut corps = vec![0; longueur];
    flux.read_exact(&mut corps).map_err(|e| e.to_string())?;
    Ok(statut)
}

/// Une requête, un silence, puis un `POST` sur la **même** connexion.
fn post_apres_silence(adresse: SocketAddr, silence: Duration) -> Result<String, String> {
    let flux = TcpStream::connect(adresse).unwrap();
    flux.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
    let mut flux = BufReader::new(flux);
    assert_eq!(demander(&mut flux, "GET").as_deref(), Ok("HTTP/1.1 200 OK"), "première requête");
    std::thread::sleep(silence);
    demander(&mut flux, "POST")
}

#[actix_web::test] // @negative — reproduction : un silence plus long que keep_alive coupe le POST suivant
async fn un_silence_plus_long_que_keep_alive_coupe_le_post_suivant() {
    let (adresse, poignee) = serveur(Duration::from_secs(1));
    let issue = tokio::task::spawn_blocking(move || post_apres_silence(adresse, Duration::from_millis(1500))).await.unwrap();
    poignee.stop(true).await;
    assert!(issue.is_err(), "le serveur aurait dû fermer la connexion après 1 s de silence : {issue:?}");
}

#[actix_web::test] // @edge — réglage par défaut : la connexion tient un silence de 6 s (au-delà des 5 s d'actix)
async fn la_connexion_tient_un_silence_de_six_secondes_par_defaut() {
    let keep_alive = df_http::serveur::keep_alive(None).unwrap();
    let (adresse, poignee) = serveur(keep_alive);
    let issue = tokio::task::spawn_blocking(move || post_apres_silence(adresse, Duration::from_secs(6))).await.unwrap();
    poignee.stop(true).await;
    assert_eq!(issue.as_deref(), Ok("HTTP/1.1 200 OK"), "POST après 6 s de silence sur une connexion gardée ouverte");
}
