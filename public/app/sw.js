// Service worker de la coquille (story S6, FR-039 ; ADR-009, point 1). Écrit à neuf : ni le kit ni
// Carnet n'en ont. Modèle : la construction (astro.config.mjs, `coquille()`) le recopie dans
// public/app/sw.js en y posant VERSION et PAGES. Hors de frontend/src : ce n'est pas un écran, et le
// contrôle R1 (un seul accès réseau des écrans) ne le lit pas ; il ne touche jamais l'API.
//
// - À l'installation, il garde sur l'appareil **la coquille seule** : les pages statiques et leurs
//   fichiers (scripts, styles), listés par la construction. **Aucune réponse de l'API** : une
//   requête hors de /app/ n'est jamais servie ni gardée par lui (ni clients, ni devis, ni session).
// - Une page s'ouvre d'abord par le réseau ; sans réseau, depuis l'appareil ; une page qui n'y est
//   pas reçoit la page « non gardée sur cet appareil ».
// - Une nouvelle version (VERSION change dès qu'un fichier de la coquille change) s'installe à
//   l'ouverture avec du réseau et **remplace** les pages gardées ; la page ouverte n'est pas
//   rechargée (une saisie en cours reste à l'écran).
// - Mémoire pleine : l'installation échoue, rien n'est gardé ; le service marche en ligne comme
//   avant, et sans réseau comme sur un appareil neuf.
const VERSION = 'c7338a3aecbddb6d';
const PAGES = [
  "/app/404.html",
  "/app/assets/Accueil.DjqmmOhy.js",
  "/app/assets/AjouterPrestation.Cl_xeiMi.js",
  "/app/assets/BrouillonDevis.Cjfxwp0y.js",
  "/app/assets/ChangerMotDePasse.kl4jB_Wi.js",
  "/app/assets/Confirmation.BK8cqdTP.js",
  "/app/assets/Connexion.DNnK4naZ.js",
  "/app/assets/DemanderAcompte.DxF3jLAr.js",
  "/app/assets/DeuxVersions.CE-0gM4u.js",
  "/app/assets/Dispositif.CC3hFK11.js",
  "/app/assets/EnAttente.BKt44ZUY.js",
  "/app/assets/EtatReseau.RbNRpEgL.js",
  "/app/assets/ExportComptable.c1d2_pWz.js",
  "/app/assets/FermerCompte.DCZE75Jw.js",
  "/app/assets/FicheClient.DsMuEfDp.js",
  "/app/assets/FicheDevis.Be_pFx9H.js",
  "/app/assets/FicheFacture.CcLr6cTt.js",
  "/app/assets/FormulaireClient.CGIT-L-w.js",
  "/app/assets/Gabarit.DSpLGaMJ.css",
  "/app/assets/Garde.C8ORPv75.js",
  "/app/assets/Identifiants.Bew1pCHk.js",
  "/app/assets/IdentifiantsClient.Dfpb9t4-.js",
  "/app/assets/Inscription.DXUMFJbf.js",
  "/app/assets/ListeClients.B-6ARpxR.js",
  "/app/assets/ListeDevis.DDW-O28N.js",
  "/app/assets/ListeFactures.BKMrjrFG.js",
  "/app/assets/LogoEntreprise.Ce2W-r_B.js",
  "/app/assets/MesDonnees.C2-3Hmi7.js",
  "/app/assets/MesPrestations.CIJVqn7w.js",
  "/app/assets/MonCompte.BzGsdj36.js",
  "/app/assets/MonEntreprise.C9VR5Fzx.js",
  "/app/assets/MotDePasseOublie.DDNnlLYe.js",
  "/app/assets/NouveauMotDePasse.CVGTB3rI.js",
  "/app/assets/NouveauPaiement.hvatiSVr.js",
  "/app/assets/NouvelAvoir.-HBO-Kjt.js",
  "/app/assets/Numerotation.CPPxxHjD.js",
  "/app/assets/PageDuLien.BCHZikzt.js",
  "/app/assets/PaysEtRegime.PF51uzQd.js",
  "/app/assets/RegistreAvoirs.Wq6db5dO.js",
  "/app/assets/SommesEnJeu.CV1Hn4a2.js",
  "/app/assets/Suivi.DIX-lbjP.js",
  "/app/assets/attente.CynXEVLS.js",
  "/app/assets/client.Bc8KOCm-.js",
  "/app/assets/client.CeqHJtwu.js",
  "/app/assets/client.svelte.lzIuB1OA.js",
  "/app/assets/clients.DwdAJkto.js",
  "/app/assets/devis.uV8l7GwZ.js",
  "/app/assets/disclose-version.xihTtKlq.js",
  "/app/assets/entreprise.CsHlOy3F.js",
  "/app/assets/envoi.Db4VKpLV.js",
  "/app/assets/factures.BoaqLFpv.js",
  "/app/assets/identifiants.BO9kfKg0.js",
  "/app/assets/identite.Bjx7puYY.js",
  "/app/assets/lien.hcu5PdOt.js",
  "/app/assets/prestations.BSz0SttT.js",
  "/app/assets/socle.DGIb3p6N.js",
  "/app/assets/suivi.BbQnNmq-.js",
  "/app/clients/archives/",
  "/app/clients/fiche/",
  "/app/clients/",
  "/app/clients/modifier/",
  "/app/clients/nouveau/",
  "/app/compte/",
  "/app/confirmer/",
  "/app/connexion/",
  "/app/devis/fiche/",
  "/app/devis/",
  "/app/devis/modifier/",
  "/app/devis/nouveau/",
  "/app/entreprise/",
  "/app/factures/avoir/",
  "/app/factures/export-comptable/",
  "/app/factures/fiche/",
  "/app/factures/",
  "/app/factures/modifier/",
  "/app/factures/nouvelle/",
  "/app/factures/paiement/",
  "/app/factures/registre-avoirs/",
  "/app/hors-reseau/",
  "/app/",
  "/app/information/",
  "/app/inscription/envoye/",
  "/app/inscription/",
  "/app/lien/",
  "/app/mot-de-passe/",
  "/app/mot-de-passe-oublie/",
  "/app/prestations/",
  "/app/suivi/",
  "/app/suivi/sommes/"
];
const RESERVE = `df-coquille-${VERSION}`;
const NON_GARDEE = '/app/hors-reseau/';

self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(RESERVE).then((c) => c.addAll(PAGES)).then(() => self.skipWaiting()));
});

self.addEventListener('activate', (e) => {
  e.waitUntil(
    caches.keys()
      .then((cles) => Promise.all(cles.filter((k) => k !== RESERVE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

async function depuisLAppareil(requete) {
  const reserve = await caches.open(RESERVE);
  const url = new URL(requete.url);
  const trouvee = await reserve.match(url.pathname, { ignoreSearch: true })
    ?? (url.pathname.endsWith('/') ? undefined : await reserve.match(`${url.pathname}/`, { ignoreSearch: true }));
  return trouvee ?? (await reserve.match(NON_GARDEE)) ?? Response.error();
}

self.addEventListener('fetch', (e) => {
  const requete = e.request;
  if (requete.method !== 'GET') return;
  const url = new URL(requete.url);
  // L'API et tout ce qui n'est pas la coquille : jamais touchés (le navigateur s'en charge).
  if (url.origin !== self.location.origin || !url.pathname.startsWith('/app/') || url.pathname === '/app/sw.js') return;
  if (requete.mode === 'navigate') {
    e.respondWith(fetch(requete).catch(() => depuisLAppareil(requete)));
    return;
  }
  e.respondWith(caches.open(RESERVE).then((c) => c.match(requete)).then((r) => r ?? fetch(requete)));
});
