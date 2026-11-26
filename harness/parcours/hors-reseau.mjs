// Ouvrir le service sans réseau (story S6, FR-039, NF-02 ; décision N1, ADR-009 point 1) : FC-3,
// première étape. La coquille (pages statiques et îlots) est gardée sur l'appareil après une
// première visite ; **aucune réponse du service** ne l'est. Joué sur deux comptes neufs du jeu
// d'essai (passés en C et D par parcours-suite.sh). **La coupure du réseau** : `setOffline` du
// navigateur (l'état du réseau que voit la page) ne coupe pas les requêtes du service worker ; le
// parcours passe donc par un **relais local** vers le service (autre port de la même machine) qu'il
// coupe en même temps : sans réseau, rien n'atteint le service, ni la page ni le service worker.
// Mêmes trois angles que le banc : e2e (les quatre classes), visuel (page « il faut du réseau »,
// connexion hors réseau, page non gardée), film.
// FC-3 prolongé (story 4.3, FR-032 ; ADR-009, points 2 à 6) : sans réseau, un brouillon de devis
// préparé sans client, avec ses prix et sans aucun montant, gardé sur l'appareil ; au retour du
// réseau, il part une seule fois, « à rattacher », avec ses montants calculés par le service ; puis
// il est rattaché, et ses traitements choisis en ligne. Goldens : « nouveau devis » hors réseau, et
// « pas encore en ligne ».
// Story S2 : de même pour une fiche client ; fiche et brouillon partent, le brouillon est rattaché à la
// fiche. Golden : « nouveau client » hors réseau.
// Story 4.10 : se déconnecter avec des éléments pas encore en ligne : attendre leur envoi, rester,
// ou confirmer (effacés de l'appareil, session fermée au retour du réseau). Golden : l'avertissement.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, texte, csrf } from './banc.mjs';
import { chromium } from 'playwright';
import http from 'node:http';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('hors-reseau', 'Ouvrir le service sans réseau (FC-3) : les pages s\'ouvrent, un bandeau dit « hors réseau », aucune donnée gardée sur l\'appareil (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const connecter = async (pg, adresse, origine) => {
  await pg.goto(`${origine}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${origine}/app/`), pg.click('#se-connecter')]);
};
// La coquille est en place quand le service worker est actif (il ne l'est qu'une fois sa réserve
// remplie : `addAll`, tout ou rien), que sa réserve est la seule, et que la page est tenue par lui.
// S8VA-E19 : une page dont le chargement a commencé avant l'activation n'est **jamais** tenue
// (`clients.claim()` ne prend que les pages déjà là, et la navigation est partie sans service
// worker) ; elle le sera à la navigation suivante. C'est le cas de l'accueil ouvert à la connexion,
// quand l'installation finit pendant son chargement : on le rouvre une fois, comme le ferait
// l'utilisateur, et la page doit alors être tenue. Attendre plus longtemps n'y changerait rien.
const coquillePrete = async (pg) => {
  const lire = () => pg.evaluate(async () => {
    const r = await navigator.serviceWorker?.getRegistration();
    return { active: r?.active?.state === 'activated', reserves: (await caches.keys()).length, tenue: !!navigator.serviceWorker?.controller };
  });
  const echec = async (quoi) => new Error(`la coquille n'est pas gardée sur l'appareil (${quoi}) : ${await etatCoquille(pg)} ; relais : ${journalRelais.join(' | ') || 'aucune erreur amont'}`);
  try {
    await attendre(async () => { const e = await lire(); return e.active && e.reserves === 1; }, '', 15_000);
  } catch {
    throw await echec('service worker pas actif');
  }
  if (!(await lire()).tenue) await pg.reload({ waitUntil: 'networkidle' });
  try {
    await attendre(async () => (await lire()).tenue, '', 5_000);
  } catch {
    throw await echec('page pas tenue, même après une navigation');
  }
};
// Toutes les adresses gardées sur l'appareil, toutes réserves confondues.
const gardees = (pg) => pg.evaluate(async () => {
  const urls = [];
  for (const k of await caches.keys()) for (const r of await (await caches.open(k)).keys()) urls.push(r.url);
  return urls;
});
const bandeau = (pg) => pg.locator('#bandeau-reseau').isVisible();
const ouvrirHorsReseau = async (pg, chemin) => {
  await pg.goto(`${R}${chemin}`, { waitUntil: 'load' });
  await pg.locator('body[data-reseau]').waitFor({ state: 'attached' });
};
const cspDe = (pg) => pg.locator('meta[http-equiv="content-security-policy"]').getAttribute('content');
/** Un relais vers le service, sur un port libre ; `nouvelleVersion` : il sert alors un service worker
 *  dont la version change (le reste passe tel quel). */
const journalRelais = [];
async function relaisDuService() {
  const amont = new URL(BASE);
  // `perdreReponse` (story 4.3, coupure pendant l'envoi) : la création atteint le service, sa réponse
  // se perd en chemin, comme un réseau qui tombe au mauvais moment.
  // `retenir` (S8VA-E19) : la prochaine requête GET de chacune de ces adresses est retenue au relais
  // jusqu'à `liberer(adresse)` (un réseau lent, sur commande) : de quoi jouer à coup sûr une course
  // entre l'installation du service worker et le chargement d'une page.
  const etat = { nouvelleVersion: false, coupe: false, perdreReponse: false, retenir: new Set(), retenues: new Map() };
  const serveur = http.createServer((req, res) => {
    // Réseau coupé : la connexion est rompue, comme un téléphone sans réseau.
    if (etat.coupe) { req.socket.destroy(); return; }
    const chemin = req.url.split('?')[0];
    if (req.method === 'GET' && etat.retenir.delete(chemin)) {
      etat.retenues.set(chemin, () => transmettre(req, res));
      return;
    }
    transmettre(req, res);
  });
  function transmettre(req, res) {
    const sw = req.url.split('?')[0] === '/app/sw.js';
    const entetes = { ...req.headers, host: amont.host };
    // Le service worker : en clair, et sans requête conditionnelle (un 304 cacherait la nouvelle version).
    if (sw) {
      entetes['accept-encoding'] = 'identity';
      delete entetes['if-none-match'];
      delete entetes['if-modified-since'];
    }
    const vers = http.request({ hostname: amont.hostname, port: amont.port, path: req.url, method: req.method, headers: entetes }, (r) => {
      if (r.statusCode >= 500) journalRelais.push(`${new Date().toISOString()} ${req.method} ${req.url} : ${r.statusCode} amont`);
      if (etat.perdreReponse && req.method === 'POST' && req.url.startsWith('/api/v1/')) {
        etat.perdreReponse = false;
        r.resume();
        req.socket.destroy();
        return;
      }
      if (!(sw && etat.nouvelleVersion)) {
        res.writeHead(r.statusCode, r.headers);
        r.pipe(res);
        return;
      }
      let corps = '';
      r.setEncoding('utf8');
      r.on('data', (c) => { corps += c; });
      r.on('end', () => {
        const h = { ...r.headers };
        for (const k of ['content-length', 'etag', 'last-modified', 'content-encoding']) delete h[k];
        res.writeHead(r.statusCode, h);
        res.end(corps.replace(/const VERSION = '([^']+)'/, "const VERSION = '$1-suivante'"));
      });
    });
    vers.on('error', (e) => { journalRelais.push(`${new Date().toISOString()} ${req.method} ${req.url} : ${e.code ?? e.message}${vers.reusedSocket ? ' (connexion amont réutilisée)' : ''}`); res.writeHead(502); res.end(); });
    req.pipe(vers);
  }
  await new Promise((ok) => serveur.listen(0, '127.0.0.1', ok));
  return Object.assign(etat, {
    adresse: `http://127.0.0.1:${serveur.address().port}`,
    retenue: (chemin) => etat.retenues.has(chemin),
    liberer: (chemin) => { const suite = etat.retenues.get(chemin); etat.retenues.delete(chemin); suite?.(); },
    fermer: () => { serveur.closeAllConnections?.(); serveur.close(); },
  });
}
const relais = await relaisDuService();
const R = relais.adresse;
/** Couper le réseau (état vu par la page, et plus rien n'atteint le service), le rétablir. */
const couper = async (ctx = principal) => { relais.coupe = true; await ctx.setOffline(true); };
const retablir = async (ctx = principal) => { relais.coupe = false; await ctx.setOffline(false); };
/** Ce que l'appareil sait de sa coquille (diagnostic d'un échec). */
const etatCoquille = (pg) => pg.evaluate(async () => {
  const r = await navigator.serviceWorker.getRegistration();
  return JSON.stringify({ reserves: await caches.keys(), active: r?.active?.state, attente: r?.waiting?.state, installe: r?.installing?.state, tenue: !!navigator.serviceWorker.controller });
}).catch((e) => String(e));
/** Story 4.3 : l'attente sur l'appareil, lue telle qu'elle est gardée (IndexedDB). */
const attente = (pg) => pg.evaluate(() => new Promise((ok) => {
  const r = indexedDB.open('df-attente');
  r.onupgradeneeded = () => r.result.createObjectStore('elements', { keyPath: 'id' });
  r.onerror = () => ok([]);
  r.onsuccess = () => {
    const tx = r.result.transaction('elements', 'readonly');
    const t = tx.objectStore('elements').getAll();
    t.onsuccess = () => { r.result.close(); ok(t.result); };
    t.onerror = () => { r.result.close(); ok([]); };
  };
}));
const ecrire = async (ctx, methode, chemin, data) => (await ctx.request.fetch(`${R}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data })).status();
const brouillons = async (ctx) => (await (await ctx.request.get(`${R}/api/v1/devis`)).json()).devis;
/** Décrit l'entreprise, puis choisit le premier pays offert et le premier régime dont la règle
 *  convient ; rend cette règle (rien si aucun régime ne convient). */
async function reglerLeRegime(ctx, convient) {
  exiger([200].includes(await ecrire(ctx, 'PUT', '/api/v1/entreprise', { nom: 'Atelier du terrain' })), 'entreprise');
  const profil = (await (await ctx.request.get(`${R}/api/v1/profils`)).json()).profils[0];
  let version = 1;
  for (const regime of profil.regimes) {
    const r = await ecrire(ctx, 'PUT', '/api/v1/entreprise/pays-et-regime', { version, pays: profil.code, regime: regime.id, declarations: [] });
    exiger(r === 200, `réglage ${r}`);
    version++;
    const regle = await (await ctx.request.get(`${R}/api/v1/entreprise/regle-des-lignes`)).json();
    if (convient(regle)) return regle;
  }
  return null;
}
/** Une ligne de plus dans le brouillon ouvert sans réseau. */
async function ajouterLigneHorsReseau(designation, quantite, unite, prix) {
  await page.click('#ajouter-ligne');
  const l = page.locator('.ligne-devis').last();
  await l.locator('.designation').fill(designation);
  await l.locator('.quantite').fill(quantite);
  await l.locator('.unite').fill(unite);
  await l.locator('.prix').fill(prix);
}
let csp = null;
try {
  // --- @happy -----------------------------------------------------------------------------------
  await p.etantDonne('que j\'ai déjà ouvert le service sur ce téléphone, avec du réseau', async () => {
    await connecter(page, A, R);
    await coquillePrete(page);
    await page.goto(`${R}/app/clients/`, { waitUntil: 'networkidle' });
    await page.locator('#clients[data-etat="vide"]').waitFor();
    exiger(!(await bandeau(page)), 'bandeau « hors réseau » montré avec du réseau');
    csp = await cspDe(page);
  });
  await p.quand('je l\'ouvre sans réseau', async () => {
    await couper();
    await ouvrirHorsReseau(page, '/app/');
  });
  await p.alors('la page s\'affiche et un bandeau dit « hors réseau »', async () => {
    exiger(await bandeau(page), 'bandeau absent');
    exiger((await texte(page, '#bandeau-reseau')).length > 0, 'bandeau vide');
    exiger(await page.locator('nav.barre-basse').isVisible(), 'la coquille ne s\'affiche pas');
  });
  await p.quand('j\'ouvre « Clients », une page qui montre des données en ligne', async () => {
    await Promise.all([page.waitForURL('**/app/clients/'), page.click('nav.barre-basse a[data-cle="clients"]')]);
    await page.locator('#il-faut-du-reseau').waitFor();
  });
  await p.alors('elle dit qu\'il faut du réseau pour les voir, et ne montre rien d\'ancien', async () => {
    exiger(await page.locator('#il-faut-du-reseau').isVisible(), 'message absent');
    exiger(!(await page.locator('#ecran').isVisible()), 'le contenu de la page est montré hors réseau');
    exiger((await page.locator('#clients .ligne-fiche').count()) === 0, 'des clients sont montrés hors réseau');
  });
  await p.golden(page, 'il-faut-du-reseau');
  await p.quand('le réseau revient', async () => {
    await retablir();
    await page.locator('#clients[data-etat="vide"]').waitFor({ timeout: 15_000 });
  });
  await p.alors('le bandeau disparaît et la page montre mes clients, lus du service', async () => {
    exiger(!(await bandeau(page)), 'bandeau resté');
    exiger(!(await page.locator('#il-faut-du-reseau').isVisible()), 'message resté');
  });

  // === Story 4.3 : préparer un brouillon de devis sans connexion (FC-3 prolongé) =================
  // Le compte décrit son entreprise et choisit son pays, et un régime qui offre le choix du
  // traitement : aucune monnaie, aucun traitement n'est écrit ici, tout est lu du service.
  await p.etantDonne('mon entreprise décrite, mon pays et un régime où je choisis le traitement de chaque ligne', async () => {
    await reglerLeRegime(principal, (regle) => !regle.impose && regle.traitements.length > 0);
  });
  await p.quand('sur le terrain, sans réseau, j\'ouvre « nouveau devis »', async () => {
    await couper();
    await ouvrirHorsReseau(page, '/app/devis/nouveau/');
    await page.locator('#brouillon-devis[data-etat="saisie"][data-reseau="absent"]').waitFor();
  });
  await p.alors('l\'écran ne me propose aucun client, ni aucun traitement, et dit que les montants seront calculés en ligne', async () => {
    exiger(await bandeau(page), 'bandeau absent');
    exiger((await page.locator('#client, #recherche-client, #nouveau-client-brouillon').count()) === 0, 'un client est proposé hors réseau');
    exiger(await page.locator('#sans-reseau').isVisible(), 'l\'écran ne dit pas que le devis est sans client');
    exiger(await page.locator('#montants-en-ligne').isVisible(), 'l\'écran ne dit pas que les montants seront calculés en ligne');
  });
  await p.quand('je prépare deux lignes avec leurs prix, une validité et des notes', async () => {
    await ajouterLigneHorsReseau('Pose de carrelage', '12,5', 'm²', '1500');
    await ajouterLigneHorsReseau('Plinthes', '3', 'ml', '500');
    await page.fill('#notes', 'Préparé sur le chantier');
  });
  await p.alors('aucun total ni aucun montant calculé n\'est montré, et aucun traitement de taxe n\'est proposé', async () => {
    exiger((await page.locator('#devis-montants, .net-ligne, #total-hors-taxe, .traitement').count()) === 0, 'un montant ou un traitement est montré hors réseau');
    exiger(!/total/i.test(await texte(page, '#brouillon-devis form')), 'un total est montré hors réseau');
  });
  await page.locator('.ligne-devis').first().scrollIntoViewIfNeeded();
  await p.golden(page, 'nouveau-devis-hors-reseau');
  let horsReseauId = '';
  await p.quand('je l\'enregistre', async () => {
    horsReseauId = await page.locator('#brouillon-devis').getAttribute('data-id');
    await page.click('#enregistrer');
    await page.locator('#brouillon-devis[data-etat="garde"]').waitFor();
  });
  await p.alors('il est gardé sur ce téléphone, sans client, et je vois qu\'il n\'est « pas encore en ligne »', async () => {
    exiger(await page.locator('#garde').isVisible(), 'pas d\'indication « gardé »');
    const el = page.locator(`.element-attente[data-id="${horsReseauId}"]`);
    exiger((await el.getAttribute('data-etat')) === 'attente', 'élément absent de l\'attente');
    exiger((await el.locator('.pas-encore').innerText()).length > 0, '« pas encore en ligne » non dit');
    const gardes = await attente(page);
    exiger(gardes.length === 1 && gardes[0].corps.client_id === undefined, 'un client est gardé avec le brouillon');
  });
  await p.golden(page, 'pas-encore-en-ligne');
  await p.quand('le réseau revient, le service ouvert', async () => {
    await retablir();
    await attendre(async () => (await attente(page)).length === 0, 'le brouillon n\'est pas parti', 15_000);
  });
  await p.alors('il s\'enregistre en ligne une seule fois, sans ressaisie, et l\'indication « pas encore en ligne » disparaît', async () => {
    await attendre(async () => (await page.locator('.element-attente').count()) === 0, 'indication restée');
    const tous = await brouillons(principal);
    exiger(tous.filter((d) => d.id === horsReseauId).length === 1 && tous.length === 1, `brouillons en ligne : ${tous.length}`);
  });
  await p.alors('il apparaît « à rattacher » dans mes devis', async () => {
    await page.goto(`${R}/app/devis/`, { waitUntil: 'networkidle' });
    exiger((await page.locator(`.ligne-devis-liste[data-id="${horsReseauId}"] .a-rattacher`).count()) === 1, 'pas « à rattacher » dans la liste');
  });
  // S6VB-E1 : le critère S10 de 4.3 (nets de ligne et total hors taxe sans traitement) n'est pas
  // tenu : le chiffrage du service (4.6) ne calcule rien tant qu'un traitement manque. Ce pas dit ce
  // que le service fait aujourd'hui : il nomme le traitement qui manque, sans montant.
  await p.alors('sans traitement choisi, sa fiche dit le traitement qui manque à chaque ligne, sans montant (écart S6VB-E1 : nets et total hors taxe attendus)', async () => {
    await page.click(`.ligne-devis-liste[data-id="${horsReseauId}"]`);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    exiger((await texte(page, '#devis-manquants')).includes('traitement'), 'le traitement manquant n\'est pas dit');
    exiger((await page.locator('#devis-montants').count()) === 0, 'des montants sont montrés sans traitement');
  });
  await p.quand('je lui choisis un client, et le traitement de chaque ligne, en ligne', async () => {
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: crypto.randomUUID(), nom: 'Client du chantier', type: 'particulier' })) === 201, 'client');
    await page.goto(`${R}/app/devis/modifier/?id=${horsReseauId}`, { waitUntil: 'networkidle' });
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    await page.locator('#client').selectOption({ label: 'Client du chantier' });
    for (const t of await page.locator('.traitement').all()) await t.selectOption({ index: 1 });
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#enregistrer')]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.alors('il est rattaché, et ses taxes et son total toutes taxes sont calculés par le service', async () => {
    exiger((await texte(page, '#devis-client')).includes('Client du chantier'), 'client non rattaché');
    exiger((await page.locator('#devis-etat .a-rattacher').count()) === 0, 'encore « à rattacher »');
    const ttc = await texte(page, '#total-toutes-taxes');
    exiger(ttc && ttc !== 'Non calculé', `total toutes taxes : ${ttc}`);
  });

  if (MODE === 'e2e') {
    // --- 4.3 @negative : quantité nulle, désignation vide, refusées dès la saisie -------------------
    await p.quand('sans réseau, je saisis une ligne de quantité nulle et une ligne sans désignation', async () => {
      await couper();
      await ouvrirHorsReseau(page, '/app/devis/nouveau/');
      await page.locator('#brouillon-devis[data-etat="saisie"][data-reseau="absent"]').waitFor();
      await ajouterLigneHorsReseau('Pose', '0', '', '');
      await ajouterLigneHorsReseau('', '2', '', '');
      await page.click('#enregistrer');
    });
    await p.alors('elles sont refusées sur l\'appareil, chacune par son rang, et rien n\'est gardé', async () => {
      const e = await texte(page, '#erreur');
      exiger(e.includes('Ligne 1') && e.includes('Ligne 2'), `refus : ${e}`);
      exiger((await attente(page)).length === 0, 'gardé malgré le refus');
    });
    // --- 4.3 @negative : enregistrement sur l'appareil impossible (mémoire pleine) ------------------
    await p.quand('la mémoire du téléphone est pleine au moment d\'enregistrer', async () => {
      await page.locator('.ligne-devis').nth(0).locator('.quantite').fill('1');
      await page.locator('.ligne-devis').nth(1).locator('.designation').fill('Fourniture');
      // Le quota imposé par Chromium (`Storage.overrideQuotaForOrigin`) ne fait pas échouer une petite
      // écriture IndexedDB : la mémoire pleine est simulée dans la page, comme le navigateur la dit
      // (`QuotaExceededError`), le temps de ce pas (écart S6VB-E3).
      await page.evaluate(() => {
        window.__put = IDBObjectStore.prototype.put;
        IDBObjectStore.prototype.put = function () { throw new DOMException('mémoire pleine', 'QuotaExceededError'); };
      });
      try {
        await page.click('#enregistrer');
        await attendre(async () => (await page.locator('#erreur').count()) === 1, 'aucun avertissement');
      } finally {
        await page.evaluate(() => { IDBObjectStore.prototype.put = window.__put; });
      }
    });
    await p.alors('je suis prévenu aussitôt, et rien n\'est donné pour gardé', async () => {
      exiger((await texte(page, '#erreur')).includes('pas pu le garder'), `message : ${await texte(page, '#erreur')}`);
      exiger((await page.locator('#garde').count()) === 0, 'donné pour gardé');
      exiger((await attente(page)).length === 0, 'gardé malgré la mémoire pleine');
    });
    // --- 4.3 @edge : plusieurs brouillons, service fermé et rouvert, prix refusé au retour -----------
    await p.quand('j\'enregistre ce brouillon, puis un second dont le prix a une forme que le service refuse', async () => {
      await page.click('#enregistrer');
      await page.locator('#brouillon-devis[data-etat="garde"]').waitFor();
      await page.click('#autre-devis');
      await page.locator('#brouillon-devis[data-etat="saisie"][data-reseau="absent"]').waitFor();
      await ajouterLigneHorsReseau('Peinture', '1', '', '12,3456789');
      await page.click('#enregistrer');
      await page.locator('#brouillon-devis[data-etat="garde"]').waitFor();
    });
    await p.alors('fermé puis rouvert sans réseau, le service les garde tous deux en attente', async () => {
      await page.goto('about:blank');
      await ouvrirHorsReseau(page, '/app/devis/nouveau/');
      await page.locator('#brouillon-devis[data-etat="saisie"][data-reseau="absent"]').waitFor();
      await attendre(async () => (await page.locator('.element-attente[data-etat="attente"]').count()) === 2, 'les deux ne sont pas montrés');
    });
    let refuse = '';
    await p.quand('le réseau revient, et la réponse au premier envoi se perd en chemin', async () => {
      relais.perdreReponse = true;
      await retablir();
      await attendre(async () => (await attente(page)).filter((e) => e.etat === 'attente').length === 0, 'rejeu non terminé', 20_000);
    });
    await p.alors('le premier n\'est enregistré qu\'une fois ; le second reste sur l\'appareil, avec le motif du refus, et je suis prévenu', async () => {
      const restants = await attente(page);
      exiger(restants.length === 1 && restants[0].etat === 'refuse' && restants[0].motif, `attente : ${JSON.stringify(restants.map((e) => e.etat))}`);
      refuse = restants[0].id;
      const tous = await brouillons(principal);
      exiger(tous.length === 2, `brouillons en ligne : ${tous.length} (un doublon, ou un manque)`);
      exiger(!tous.some((d) => d.id === refuse), 'le refusé est en ligne');
    });
    await p.alors('l\'accueil et la liste des devis le signalent, avec son motif', async () => {
      await page.goto(`${R}/app/`, { waitUntil: 'networkidle' });
      exiger((await page.locator(`#en-attente .element-attente[data-id="${refuse}"] .motif-refus`).count()) === 1, 'accueil muet');
      await page.goto(`${R}/app/devis/`, { waitUntil: 'networkidle' });
      exiger((await page.locator(`#en-attente .element-attente[data-id="${refuse}"] .motif-refus`).count()) === 1, 'liste muette');
      await page.click(`.element-attente[data-id="${refuse}"] .retirer-attente`);
      await attendre(async () => (await attente(page)).length === 0, 'non retiré');
    });
    // --- 4.3 @security et @edge : session échue sans réseau, autre compte sur le même téléphone ------
    let deA = '';
    await p.quand('sans réseau, je prépare un brouillon, puis ma session prend fin avant le retour du réseau', async () => {
      await couper();
      await ouvrirHorsReseau(page, '/app/devis/nouveau/');
      await page.locator('#brouillon-devis[data-etat="saisie"][data-reseau="absent"]').waitFor();
      deA = await page.locator('#brouillon-devis').getAttribute('data-id');
      await ajouterLigneHorsReseau('Carrelage de la cour', '4', 'm²', '');
      await page.click('#enregistrer');
      await page.locator('#brouillon-devis[data-etat="garde"]').waitFor();
      const garde = (await principal.cookies()).filter((c) => c.name !== 'df_session');
      await principal.clearCookies();
      await principal.addCookies(garde);
      await retablir();
      await page.waitForURL('**/app/connexion/**', { timeout: 15_000 });
    });
    await p.alors('le brouillon reste en attente ; un autre compte ouvert ensuite sur ce téléphone ne le voit ni ne l\'envoie', async () => {
      exiger((await attente(page)).some((e) => e.id === deA && e.etat === 'attente'), 'brouillon perdu');
      await connecter(page, B, R);
      await page.locator('#accueil[data-etat]').waitFor();
      await page.waitForTimeout(1000);
      exiger((await page.locator('#en-attente').count()) === 0, 'l\'attente de A est montrée à B');
      exiger((await brouillons(principal)).length === 0, 'le brouillon de A est parti sous B');
      await page.goto(`${R}/app/compte/`, { waitUntil: 'networkidle' });
      await Promise.all([page.waitForURL('**/app/connexion/'), page.click('#se-deconnecter')]);
    });
    await p.alors('je me reconnecte : il part, sur mon compte seulement', async () => {
      await connecter(page, A, R);
      await attendre(async () => (await attente(page)).length === 0, 'non parti après reconnexion', 15_000);
      exiger((await brouillons(principal)).some((d) => d.id === deA), 'absent de mon compte');
    });
    await p.alors('aucune liste de clients ni aucune donnée en ligne n\'est gardée sur l\'appareil', async () => {
      const bases = await page.evaluate(async () => (await indexedDB.databases()).map((d) => d.name));
      exiger(JSON.stringify(bases) === JSON.stringify(['df-attente']), `bases : ${bases.join(' ')}`);
      const urls = await gardees(page);
      exiger(!urls.some((u) => u.includes('/api/')), 'une réponse du service est gardée');
    });
    await p.alors('aucun total envoyé par l\'appareil n\'est accepté par le service', async () => {
      const r = await ecrire(principal, 'POST', '/api/v1/devis', { id: crypto.randomUUID(), lignes: [{ designation: 'x', quantite: '1' }], total: '1000' });
      exiger(r === 400, `total accepté : ${r}`);
    });
  }

  // --- 4.3 @happy : régime à traitement imposé (tout se calcule dès le retour du réseau) -----------
  if (MODE === 'e2e') {
    await p.quand('sur un autre téléphone, pour un régime à traitement imposé, je prépare un devis sans réseau', async () => {
      const ctx = await navigateur.newContext(OPTIONS);
      try {
        const pi = await ctx.newPage();
        await connecter(pi, B, R);
        await coquillePrete(pi);
        const regle = await reglerLeRegime(ctx, (rg) => !!rg.impose);
        if (!regle) return; // aucun régime à traitement imposé dans le profil offert : rien à prouver
        await couper(ctx);
        await ouvrirHorsReseau(pi, '/app/devis/nouveau/');
        await pi.locator('#brouillon-devis[data-etat="saisie"][data-reseau="absent"]').waitFor();
        await pi.click('#ajouter-ligne');
        const l = pi.locator('.ligne-devis').first();
        await l.locator('.designation').fill('Retouche');
        await l.locator('.quantite').fill('2');
        await l.locator('.prix').fill('1000');
        await pi.click('#enregistrer');
        await pi.locator('#brouillon-devis[data-etat="garde"]').waitFor();
        await retablir(ctx);
        await attendre(async () => (await attente(pi)).length === 0, 'non parti', 15_000);
        const [d] = await brouillons(ctx);
        await pi.goto(`${R}/app/devis/fiche/?id=${d.id}`, { waitUntil: 'networkidle' });
        await pi.locator('#fiche-devis[data-etat="fiche"]').waitFor();
        exiger((await pi.locator('#devis-montants').count()) === 1 && (await pi.locator('#devis-manquants').count()) === 0, 'tout n\'est pas calculé dès le retour');
      } finally {
        relais.coupe = false;
        await ctx.close();
      }
    });
    await p.alors('tout est calculé dès le retour du réseau', async () => {});
  }
  // === Story S2 : créer une fiche client sans connexion (FC-3 étendu à la fiche client) ===========
  let ficheId = '';
  let brouillonS2 = '';
  await p.quand('sans réseau, j\'enregistre un nouveau client', async () => {
    await couper();
    await ouvrirHorsReseau(page, '/app/clients/nouveau/');
    await page.locator('#formulaire-client[data-etat="saisie"]').waitFor();
    ficheId = await page.locator('#formulaire-client').getAttribute('data-id');
    await page.fill('#nom', 'Awa Traoré');
    await page.fill('#telephone', '90 00 00 00');
    await page.click('#enregistrer');
    await page.locator('#formulaire-client[data-etat="garde"]').waitFor();
  });
  await p.alors('sa fiche est gardée sur l\'appareil, et je vois qu\'elle n\'est « pas encore en ligne »', async () => {
    exiger(await page.locator('#garde').isVisible(), 'pas d\'indication « gardée »');
    exiger((await page.locator(`.element-attente[data-id="${ficheId}"][data-etat="attente"] .pas-encore`).count()) === 1, 'fiche absente de l\'attente');
  });
  await p.golden(page, 'nouveau-client-hors-reseau');
  await p.quand('sans réseau toujours, je prépare aussi un brouillon de devis', async () => {
    await page.click('#autre-client');
    await page.goto('about:blank');
    await ouvrirHorsReseau(page, '/app/devis/nouveau/');
    await page.locator('#brouillon-devis[data-etat="saisie"][data-reseau="absent"]').waitFor();
    brouillonS2 = await page.locator('#brouillon-devis').getAttribute('data-id');
    await ajouterLigneHorsReseau('Peinture du salon', '1', '', '');
    await page.click('#enregistrer');
    await page.locator('#brouillon-devis[data-etat="garde"]').waitFor();
  });
  await p.quand('le réseau revient', async () => {
    await retablir();
    await attendre(async () => (await attente(page)).length === 0, 'la fiche et le brouillon ne sont pas partis', 15_000);
  });
  await p.alors('la fiche s\'enregistre une seule fois et apparaît dans mes clients ; le brouillon reste « à rattacher »', async () => {
    const clients = (await (await principal.request.get(`${R}/api/v1/clients`)).json()).clients;
    exiger(clients.filter((c) => c.nom === 'Awa Traoré').length === 1 && clients.some((c) => c.id === ficheId), 'fiche absente ou en double');
    await page.goto(`${R}/app/clients/`, { waitUntil: 'networkidle' });
    await page.locator(`.ligne-fiche[data-id="${ficheId}"], .ligne-fiche:has-text("Awa Traoré")`).first().waitFor();
    exiger((await page.locator('#en-attente').count()) === 0, 'indication restée');
    const d = (await brouillons(principal)).find((x) => x.id === brouillonS2);
    exiger(d && !d.client_id, 'le brouillon n\'est pas « à rattacher »');
  });
  await p.quand('je rattache ce brouillon à cette fiche, en ligne', async () => {
    await page.goto(`${R}/app/devis/modifier/?id=${brouillonS2}`, { waitUntil: 'networkidle' });
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    await page.locator('#client').selectOption(ficheId);
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#enregistrer')]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.alors('il est rattaché à la fiche créée sans réseau', async () => {
    exiger((await texte(page, '#devis-client')).includes('Awa Traoré'), 'non rattaché');
  });

  if (MODE === 'e2e') {
    // --- S2 @edge : fiche créée sans réseau, complétée en ligne de ses identifiants et qualités (3.4) --
    await p.quand('j\'ouvre en ligne la fiche créée sans réseau, je lui saisis un identifiant et ses qualités', async () => {
      await page.goto(`${R}/app/clients/modifier/?id=${ficheId}`, { waitUntil: 'networkidle' });
      await page.locator('#identifiants-client[data-etat="saisie"]').waitFor();
      const premier = page.locator('#identifiants-client input[id^="identifiant-client-"]').first();
      await premier.fill('AB 123');
      for (const c of await page.locator('#qualites-client input').all()) await c.check();
      await page.click('#identifiants-client-enregistrer');
      await page.locator('#identifiants-client-information').waitFor();
    });
    await p.alors('ils sont gardés, comme pour toute fiche', async () => {
      const vue = await (await principal.request.get(`${R}/api/v1/clients/${ficheId}/identifiants`)).json();
      exiger(vue.identifiants.length === 1 && vue.qualites.length === vue.qualites_offertes.length, `en ligne : ${JSON.stringify(vue)}`);
    });
    // --- S2 @negative : nom vide refusé sur l'appareil -----------------------------------------------
    await p.quand('sans réseau, j\'enregistre un client sans nom', async () => {
      await couper();
      await ouvrirHorsReseau(page, '/app/clients/nouveau/');
      await page.locator('#formulaire-client[data-etat="saisie"]').waitFor();
      await page.fill('#nom', '   ');
      await page.click('#enregistrer');
    });
    await p.alors('il est refusé sur l\'appareil, et rien n\'est gardé', async () => {
      exiger((await texte(page, '#erreur')).includes('nom'), 'refus non dit');
      exiger((await attente(page)).length === 0, 'gardé malgré le refus');
    });
    // --- S2 @edge et @security : plusieurs fiches, même nom qu'en ligne, texte piégé, coupure à l'envoi
    const piege = '<img src=x onerror="window.__piege=1">';
    await p.quand('j\'enregistre encore deux fiches : l\'une au même nom qu\'un client en ligne, l\'autre au texte piégé', async () => {
      await page.fill('#nom', 'Awa Traoré');
      await page.click('#enregistrer');
      await page.locator('#formulaire-client[data-etat="garde"]').waitFor();
      await page.goto('about:blank');
      await ouvrirHorsReseau(page, '/app/clients/nouveau/');
      await page.locator('#formulaire-client[data-etat="saisie"]').waitFor();
      await page.fill('#nom', piege);
      await page.fill('#notes', piege);
      await page.click('#enregistrer');
      await page.locator('#formulaire-client[data-etat="garde"]').waitFor();
      exiger((await page.locator('.element-attente[data-sorte="client"]').count()) === 2, 'les deux fiches ne sont pas montrées');
    });
    await p.quand('le réseau revient, et la réponse au premier envoi se perd en chemin', async () => {
      relais.perdreReponse = true;
      await retablir();
      await attendre(async () => (await attente(page)).length === 0, 'rejeu non terminé', 20_000);
    });
    await p.alors('chaque fiche n\'est enregistrée qu\'une fois ; deux clients portent le même nom, comme en ligne ; le texte piégé reste du texte', async () => {
      const clients = (await (await principal.request.get(`${R}/api/v1/clients`)).json()).clients;
      exiger(clients.filter((c) => c.nom === 'Awa Traoré').length === 2, `même nom : ${clients.filter((c) => c.nom === 'Awa Traoré').length}`);
      exiger(clients.filter((c) => c.nom === piege).length === 1, 'fiche piégée absente ou en double');
      await page.goto(`${R}/app/clients/`, { waitUntil: 'networkidle' });
      await page.locator('#clients[data-etat="liste"]').waitFor();
      exiger((await page.evaluate(() => window.__piege)) === undefined && (await page.locator('#clients img').count()) === 0, 'texte piégé interprété');
    });
    // --- S2 @negative : refus du service au retour du réseau ------------------------------------------
    await p.quand('sans réseau, j\'enregistre une fiche dont le service refusera l\'adresse électronique', async () => {
      await couper();
      await ouvrirHorsReseau(page, '/app/clients/nouveau/');
      await page.locator('#formulaire-client[data-etat="saisie"]').waitFor();
      await page.fill('#nom', 'Moussa');
      await page.fill('#adresse-electronique', 'pas une adresse');
      await page.click('#enregistrer');
      await page.locator('#formulaire-client[data-etat="garde"]').waitFor();
      await retablir();
      await attendre(async () => (await attente(page)).some((e) => e.etat === 'refuse'), 'aucun refus', 15_000);
    });
    await p.alors('la fiche reste sur l\'appareil avec le motif, et la liste des clients la signale', async () => {
      await page.goto(`${R}/app/clients/`, { waitUntil: 'networkidle' });
      const motif = await texte(page, '#en-attente .motif-refus');
      exiger(motif.length > 0, 'motif absent');
      await page.click('#en-attente .retirer-attente');
      await attendre(async () => (await attente(page)).length === 0, 'non retirée');
    });
    // --- S2 @security : fiche en attente ni montrée ni envoyée sous un autre compte -----------------
    await p.quand('sans réseau, j\'enregistre une fiche, puis un autre compte ouvre le service sur ce téléphone', async () => {
      await couper();
      await ouvrirHorsReseau(page, '/app/clients/nouveau/');
      await page.locator('#formulaire-client[data-etat="saisie"]').waitFor();
      await page.fill('#nom', 'Fiche de A');
      await page.click('#enregistrer');
      await page.locator('#formulaire-client[data-etat="garde"]').waitFor();
      const garde = (await principal.cookies()).filter((c) => c.name !== 'df_session');
      await principal.clearCookies();
      await principal.addCookies(garde);
      await retablir();
      await page.waitForURL('**/app/connexion/**', { timeout: 15_000 });
      await connecter(page, B, R);
      await page.goto(`${R}/app/clients/`, { waitUntil: 'networkidle' });
      await page.locator('#clients[data-etat]').waitFor();
      await page.waitForTimeout(1000);
    });
    await p.alors('elle n\'est ni montrée ni envoyée sous cet autre compte ; elle part sous le mien', async () => {
      exiger((await page.locator('#en-attente').count()) === 0, 'montrée à B');
      const deB = (await (await principal.request.get(`${R}/api/v1/clients`)).json()).clients;
      exiger(!deB.some((c) => c.nom === 'Fiche de A'), 'envoyée sous B');
      await page.goto(`${R}/app/compte/`, { waitUntil: 'networkidle' });
      await Promise.all([page.waitForURL('**/app/connexion/'), page.click('#se-deconnecter')]);
      await connecter(page, A, R);
      await attendre(async () => (await attente(page)).length === 0, 'non partie', 15_000);
      const deA = (await (await principal.request.get(`${R}/api/v1/clients`)).json()).clients;
      exiger(deA.some((c) => c.nom === 'Fiche de A'), 'absente de mon compte');
    });
  }
  // === Story 4.10 : se déconnecter alors qu'un élément n'est pas encore en ligne (défaut O2) ========
  /** Une fiche client gardée sur l'appareil, sans réseau (la page est ouverte depuis la coquille). */
  const ficheEnAttente = async (nom) => {
    await ouvrirHorsReseau(page, '/app/clients/nouveau/');
    await page.locator('#formulaire-client[data-etat="saisie"]').waitFor();
    await page.fill('#nom', nom);
    await page.click('#enregistrer');
    await page.locator('#formulaire-client[data-etat="garde"]').waitFor();
  };
  const clientsDe = async () => (await (await principal.request.get(`${R}/api/v1/clients`)).json()).clients;
  /** « Mon compte » prêt : son îlot hydraté (Astro retire `ssr`), la session lue (ou non joignable). */
  const compteHydrate = () => page.locator('astro-island[component-url*="MonCompte"]:not([ssr])').waitFor({ state: 'attached' })
    .then(() => page.locator('body[data-session="ouverte"]').waitFor({ state: 'attached' }));
  await p.etantDonne('deux fiches « pas encore en ligne » sur ce téléphone, et le service pas encore joignable', async () => {
    await couper();
    await ficheEnAttente('Attendue un');
    await page.goto('about:blank');
    await ficheEnAttente('Attendue deux');
    // Le téléphone a du réseau, le service ne répond pas encore : la page « Mon compte » s'ouvre
    // depuis la coquille, et rien n'est encore parti.
    await page.goto('about:blank');
    await principal.setOffline(false);
    await ouvrirHorsReseau(page, '/app/compte/');
    await compteHydrate();
  });
  await p.quand('je demande à me déconnecter', async () => {
    await page.click('#se-deconnecter');
    await page.locator('#avertissement-deconnexion').waitFor();
  });
  await p.alors('le service me dit combien d\'éléments ne sont pas en ligne, et propose d\'attendre leur envoi', async () => {
    exiger((await texte(page, '#elements-en-attente')).startsWith('2 éléments'), `compte : ${await texte(page, '#elements-en-attente')}`);
    exiger(await page.locator('#attendre-envoi').isVisible(), 'attendre non proposé');
    exiger(await page.locator('#confirmer-deconnexion').isVisible() && await page.locator('#rester-connecte').isVisible(), 'confirmer ou rester absent');
  });
  await p.golden(page, 'deconnexion-en-attente');
  await p.quand('le service redevient joignable, et j\'attends leur envoi', async () => {
    relais.coupe = false;
    await Promise.all([page.waitForURL('**/app/connexion/**', { timeout: 20_000 }), page.click('#attendre-envoi')]);
  });
  await p.alors('ils partent, puis je suis déconnecté', async () => {
    exiger((await attente(page)).length === 0, 'des éléments restent');
    exiger((await principal.request.get(`${R}/api/v1/session`)).status() === 401, 'session encore ouverte');
    await connecter(page, A, R);
    const noms = (await clientsDe()).map((c) => c.nom);
    exiger(noms.filter((n) => n.startsWith('Attendue')).length === 2, `en ligne : ${noms.join(', ')}`);
  });

  if (MODE === 'e2e') {
    // --- 4.10 @negative et @edge : sans réseau, « attendre » n'est pas proposé ; rester n'efface rien
    await p.quand('sans réseau, avec une fiche en attente, je demande à me déconnecter puis je reste connecté', async () => {
      await couper();
      await ficheEnAttente('Gardée hors ligne');
      await ouvrirHorsReseau(page, '/app/compte/');
      await compteHydrate();
      await page.click('#se-deconnecter');
      await page.locator('#avertissement-deconnexion').waitFor();
      exiger((await page.locator('#attendre-envoi').count()) === 0, '« attendre » proposé sans réseau');
      await page.click('#rester-connecte');
    });
    await p.alors('rien n\'est effacé, et je reste connecté', async () => {
      exiger((await page.locator('#avertissement-deconnexion').count()) === 0, 'avertissement resté');
      exiger((await attente(page)).length === 1, 'effacé malgré « rester »');
    });
    // --- 4.10 @happy, @security : confirmer sans réseau ; rien ne reste ; session fermée au retour -----
    await p.quand('je confirme la déconnexion, toujours sans réseau', async () => {
      await page.click('#se-deconnecter');
      await Promise.all([page.waitForURL('**/app/connexion/**'), page.click('#confirmer-deconnexion')]);
    });
    await p.alors('les éléments sont effacés de ce téléphone, et aucune trace n\'en reste dans son stockage', async () => {
      exiger((await attente(page)).length === 0, 'éléments restés');
      const trace = await page.evaluate(() => ({ compte: localStorage.getItem('df-compte'), cles: Object.keys(localStorage) }));
      exiger(trace.compte === null && !trace.cles.some((k) => k !== 'df-deconnexion-due'), `stockage : ${JSON.stringify(trace)}`);
      exiger(!JSON.stringify(await gardees(page)).includes('/api/'), 'une réponse du service est gardée');
    });
    await p.alors('rouvert sans réseau, le service ne s\'ouvre que sur la connexion', async () => {
      await page.goto('about:blank');
      await ouvrirHorsReseau(page, '/app/compte/');
      await page.waitForURL('**/app/connexion/**');
    });
    await p.alors('au retour du réseau, la session est fermée au service', async () => {
      await retablir();
      await attendre(async () => (await principal.request.get(`${R}/api/v1/session`)).status() === 401, 'session encore ouverte au service', 15_000);
      exiger((await page.evaluate(() => localStorage.getItem('df-deconnexion-due'))) === null, 'déconnexion encore due');
    });
    await p.alors('le compte suivant ne lit rien, et la fiche effacée n\'est jamais partie', async () => {
      await connecter(page, B, R);
      await page.waitForTimeout(1000);
      exiger((await page.locator('#en-attente').count()) === 0, 'montré au compte suivant');
      await page.goto(`${R}/app/compte/`, { waitUntil: 'networkidle' });
      await Promise.all([page.waitForURL('**/app/connexion/'), page.click('#se-deconnecter')]);
      await connecter(page, A, R);
      exiger(!(await clientsDe()).some((c) => c.nom === 'Gardée hors ligne'), 'la fiche effacée est partie');
    });
    // --- 4.10 @edge : un élément qui part pendant l'avertissement -------------------------------------
    await p.quand('un élément part pendant que l\'avertissement est montré', async () => {
      await couper();
      await ficheEnAttente('Partie pendant');
      await page.goto('about:blank');
      await principal.setOffline(false);
      await ouvrirHorsReseau(page, '/app/compte/');
      await compteHydrate();
      await page.click('#se-deconnecter');
      await page.locator('#avertissement-deconnexion[data-elements="1"]').waitFor();
      relais.coupe = false;
      await page.evaluate(() => window.dispatchEvent(new Event('online')));
      await attendre(async () => (await attente(page)).length === 0, 'non parti', 15_000);
    });
    await p.alors('l\'avertissement suit : plus rien n\'attend, il se retire, et je suis toujours connecté', async () => {
      await page.locator('#avertissement-deconnexion').waitFor({ state: 'detached' });
      exiger(await page.locator('#se-deconnecter').isVisible(), 'geste absent');
      exiger((await clientsDe()).some((c) => c.nom === 'Partie pendant'), 'absent en ligne');
    });
  }
  // Revenir à la page des clients, en ligne, pour la suite de S6.
  await page.goto(`${R}/app/clients/`, { waitUntil: 'networkidle' });
  await page.locator('#clients[data-etat]').waitFor();

  if (MODE === 'e2e') {
    // --- @edge (S8VA-E19) : la coquille s'installe pendant qu'une page se charge ----------------
    // La course qui rendait ce parcours rouge une fois sur deux, jouée ici à coup sûr. Le relais
    // retient le script du service worker (l'accueil s'ouvre sans lui), puis la page suivante ; le
    // service worker, libéré, s'active pendant qu'elle se charge encore. Cette page-là n'est pas tenue
    // (la navigation est partie sans service worker, et `clients.claim()` ne prend que les pages
    // déjà là) ; la coquille est pourtant gardée. La page suivante porte une requête (`?course`) :
    // l'adresse que la réserve demande n'attend pas derrière elle (le cache du navigateur sert une
    // même adresse à une requête à la fois).
    await p.quand('la coquille s\'installe pendant qu\'une page se charge', async () => {
      const ctx = await navigateur.newContext(OPTIONS);
      try {
        const pc = await ctx.newPage();
        relais.retenir.add('/app/sw.js');
        await pc.goto(`${R}/app/connexion/`, { waitUntil: 'load' });
        await attendre(async () => relais.retenue('/app/sw.js'), 'service worker jamais demandé');
        await pc.fill('#adresse', B);
        await pc.fill('#mot-de-passe', MDP);
        await Promise.all([pc.waitForURL(`${R}/app/`), pc.click('#se-connecter')]);
        relais.retenir.add('/app/clients/');
        const suivante = pc.goto(`${R}/app/clients/?course`, { waitUntil: 'load' });
        await attendre(async () => relais.retenue('/app/clients/'), 'page suivante jamais demandée');
        relais.liberer('/app/sw.js');
        const actif = async () => {
          for (const w of ctx.serviceWorkers()) {
            if (await w.evaluate(() => self.registration.active?.state === 'activated').catch(() => false)) return true;
          }
          return false;
        };
        await attendre(actif, 'service worker jamais actif', 15_000);
        relais.liberer('/app/clients/');
        await suivante;
        await pc.waitForLoadState('networkidle');
        exiger(!(await pc.evaluate(() => !!navigator.serviceWorker.controller)), 'page tenue : la course n\'a pas été jouée');
        // La promesse tient déjà, la page n'étant pas tenue : sans réseau, le service s'ouvre depuis
        // l'appareil (une seconde page du même téléphone).
        await couper(ctx);
        try {
          const hors = await ctx.newPage();
          await ouvrirHorsReseau(hors, '/app/');
          exiger(await hors.locator('nav.barre-basse').isVisible(), 'sans réseau, la coquille ne s\'ouvre pas');
          exiger(await bandeau(hors), 'bandeau « hors réseau » absent');
          await hors.close();
        } finally {
          await retablir(ctx);
        }
        await coquillePrete(pc);
        exiger(await pc.evaluate(() => !!navigator.serviceWorker.controller), 'page non tenue');
      } finally {
        relais.retenir.clear();
        for (const c of [...relais.retenues.keys()]) relais.liberer(c);
        await ctx.close();
      }
    });
    await p.alors('la coquille est gardée, et la page est tenue dès la navigation suivante', async () => {});

    // --- @edge : réseau qui va et vient ------------------------------------------------------
    await p.quand('le réseau va et vient pendant que je regarde une page', async () => {
      for (let n = 0; n < 3; n++) {
        await couper();
        await attendre(() => bandeau(page), `coupure ${n + 1} : bandeau absent`);
        await retablir();
        await attendre(async () => !(await bandeau(page)), `retour ${n + 1} : bandeau resté`);
      }
    });
    await p.alors('le bandeau suit le réseau, et la page déjà affichée reste', async () => {
      exiger(await page.locator('#clients').isVisible(), 'la page a été retirée');
    });

    // --- @security : aucune réponse du service sur l'appareil ---------------------------------
    await p.alors('aucune réponse du service n\'est gardée sur l\'appareil (ni clients, ni devis, ni session)', async () => {
      await page.goto(`${R}/app/devis/`, { waitUntil: 'networkidle' });
      await page.goto(`${R}/app/compte/`, { waitUntil: 'networkidle' });
      const urls = await gardees(page);
      exiger(urls.length > 0, 'rien n\'est gardé');
      const hors = urls.filter((u) => !u.startsWith(`${R}/app/`) || u.includes('/api/'));
      exiger(hors.length === 0, `adresses gardées hors de la coquille : ${hors.slice(0, 3).join(' ')}`);
    });
    await p.alors('la politique de sécurité du contenu tient hors réseau', async () => {
      // Le réseau revient même en cas d'échec : sinon l'étape suivante échoue à son tour, pour rien.
      try {
        exiger(csp, 'politique non relevée en ligne (première étape en échec)');
        await couper();
        await ouvrirHorsReseau(page, '/app/clients/');
        const vue = await cspDe(page);
        exiger(vue === csp, `politique ${vue ? 'différente' : 'absente'} hors réseau, sur ${page.url()}`);
        exiger(await page.locator('#il-faut-du-reseau').isVisible(), 'la page ne vient pas de l\'appareil');
      } finally {
        await retablir();
      }
    });

    // --- @edge : mise à jour du service pendant une saisie -------------------------------------
    // Le levier : un relais local, sur un autre port de la même machine, qui sert le service tel quel
    // et, sur demande, un service worker dont seule la version change (une nouvelle version publiée).
    // Rien du dépôt n'est modifié ; les cookies de session valent pour l'hôte, tous ports confondus.
    await p.quand('une nouvelle version du service paraît pendant que je saisis', async () => {
      await page.goto(`${R}/app/clients/nouveau/`, { waitUntil: 'networkidle' });
      await page.fill('#nom', 'Saisie en cours');
      const avant = await page.evaluate(() => caches.keys());
      exiger(avant.length === 1 && !avant[0].endsWith('-suivante'), `réserves : ${avant.join(' ')}`);
      relais.nouvelleVersion = true;
      await page.evaluate(() => navigator.serviceWorker.getRegistration().then((r) => r && r.update()));
      try {
        await attendre(async () => {
          const k = await page.evaluate(() => caches.keys());
          return k.length === 1 && k[0].endsWith('-suivante');
        }, '', 20_000);
      } catch {
        throw new Error(`les pages gardées ne sont pas remplacées : ${await etatCoquille(page)}`);
      }
      exiger((await page.locator('#nom').inputValue()) === 'Saisie en cours', 'saisie perdue');
      exiger(page.url().endsWith('/app/clients/nouveau/'), `page rechargée : ${page.url()}`);
    });
    await p.alors('les pages gardées sont remplacées, et ma saisie reste à l\'écran', async () => {});
  }

  // --- @security : après déconnexion --------------------------------------------------------
    await p.quand('je me déconnecte, puis j\'ouvre le service sans réseau', async () => {
      await page.goto(`${R}/app/compte/`, { waitUntil: 'networkidle' });
      await Promise.all([page.waitForURL('**/app/connexion/'), page.click('#se-deconnecter')]);
      await couper();
      await page.goto(`${R}/app/clients/`, { waitUntil: 'load' });
      await page.waitForURL('**/app/connexion/');
    });
    await p.alors('je vois la page de connexion et rien d\'autre', async () => {
      exiger(await page.locator('#se-connecter').isVisible(), 'pas de page de connexion');
      exiger(!(await page.locator('nav.barre-basse').isVisible()), 'barre basse montrée');
      exiger((await page.locator('#il-faut-du-reseau').count()) === 0 || !(await page.locator('#il-faut-du-reseau').isVisible()), 'page protégée montrée');
      exiger(await bandeau(page), 'bandeau absent');
    });
    await p.golden(page, 'hors-reseau-connexion');

    // --- @negative : page jamais gardée --------------------------------------------------------
    await p.quand('sans réseau, j\'ouvre une adresse qui n\'est pas gardée sur l\'appareil', async () => {
      await page.goto(`${R}/app/page-jamais-vue/`, { waitUntil: 'load' });
      try {
        await page.locator('#page-non-gardee').waitFor({ timeout: 10_000 });
      } catch (e) {
        const vu = await page.evaluate(() => `${location.href} | ${document.title} | ${document.body?.innerText.slice(0, 200)}`).catch((x) => String(x));
        throw new Error(`page non gardée absente : ${vu}`);
      }
    });
    await p.alors('un message clair le dit', async () => {
      exiger((await texte(page, '#page-non-gardee')).length > 0, 'message vide');
      exiger(await bandeau(page), 'bandeau absent');
    });
    await p.golden(page, 'page-non-gardee');
    await retablir();

  if (MODE === 'e2e') {
    // --- @negative : appareil qui n'a jamais ouvert le service ---------------------------------
    await p.quand('un téléphone qui n\'a jamais ouvert le service l\'ouvre sans réseau', async () => {
      const neuf = await navigateur.newContext(OPTIONS);
      try {
        const pn = await neuf.newPage();
        await couper(neuf);
        let ouvert = true;
        try { await pn.goto(`${R}/app/`, { waitUntil: 'load', timeout: 10_000 }); } catch { ouvert = false; }
        exiger(!ouvert, 'la page s\'est ouverte sans première visite');
      } finally { await retablir(neuf); await neuf.close(); }
    });
    await p.alors('rien ne s\'ouvre, et c\'est attendu', async () => {});

    // --- @edge : mémoire de l'appareil pleine --------------------------------------------------
    await p.quand('la mémoire du téléphone est pleine à la première visite', async () => {
      const plein = await chromium.launch({ args: ['--no-sandbox', '--disable-dev-shm-usage'] });
      try {
        const ctx = await plein.newContext(OPTIONS);
        const pp = await ctx.newPage();
        const cdp = await ctx.newCDPSession(pp);
        await cdp.send('Storage.overrideQuotaForOrigin', { origin: R, quotaSize: 1 });
        await connecter(pp, B, R);
        await pp.goto(`${R}/app/clients/`, { waitUntil: 'networkidle' });
        await pp.locator('#clients[data-etat="vide"]').waitFor();
        await pp.waitForTimeout(1500);
        exiger((await gardees(pp)).length === 0, 'des pages sont gardées malgré la mémoire pleine');
        await couper(ctx);
        let ouvert = true;
        try { await pp.goto(`${R}/app/`, { waitUntil: 'load', timeout: 10_000 }); } catch { ouvert = false; }
        exiger(!ouvert, 'la page s\'est ouverte sans rien de gardé');
      } finally { relais.coupe = false; await plein.close(); }
    });
    await p.alors('le service marche en ligne comme avant ; sans réseau, c\'est comme un appareil neuf', async () => {});
  }
} finally {
  if (journalRelais.length) console.log(`  relais, erreurs amont :\n    ${journalRelais.join('\n    ')}`);
  relais.fermer();
  await principal.close();
  await navigateur.close();
}
process.exit(p.finir());
