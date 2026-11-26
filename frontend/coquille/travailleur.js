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
const VERSION = '__VERSION__';
const PAGES = __PAGES__;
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
