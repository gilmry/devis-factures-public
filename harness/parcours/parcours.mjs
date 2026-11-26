// Banc d'essai des parcours (S0.13) : UN parcours, écrit en « Étant donné, Quand, Alors », joué
// dans un vrai Chromium à 360 px de large, dans le conteneur du harnais, sous trois angles :
//   DF_PARCOURS_MODE=e2e     → gate `e2e` : chaque étape vérifiée (bloquant)
//   DF_PARCOURS_MODE=visuel  → gate `visuel` : goldens à 360 px du même parcours (bloquant)
//   DF_PARCOURS_MODE=film    → gate `doc-vivante` : le même parcours filmé en cadence, sa vitrine
// Écrit sur le modèle du banc de Carnet (harness/e2e/parcours.cjs, outils.cjs, visuel.cjs, commit
// 0599224c), en conteneur ; seule la fonction `accessibilite` est une pièce reprise et réduite de
// harness/e2e/accessibilite.cjs de Carnet (même commit, licence MIT, AVIS-TIERS.md : injection
// d'axe-core dans un contexte qui contourne la CSP, étiquettes WCAG 2.1 A et AA). Neufs : deux
// sessions isolées, deux onglets d'une même session, coupure et retour du réseau, goldens à 360 px,
// film du même parcours.
// Données fictives seulement (adresses en .invalid, posées par le jeu d'essai du harnais).
import { chromium } from 'playwright';
import { PNG } from 'pngjs';
import pixelmatch from 'pixelmatch';
import { existsSync, mkdirSync, readFileSync, writeFileSync, renameSync, unlinkSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { guetterArret } from './banc.mjs';

const BASE = process.env.DF_PARCOURS_BASE_URL ?? 'http://127.0.0.1:8080';
const MODE = process.env.DF_PARCOURS_MODE ?? 'e2e';
const CAPTURE = process.env.DF_VISUAL_MODE === 'capture';
const HERE = dirname(new URL(import.meta.url).pathname);
const GOLDENS = process.env.DF_PARCOURS_GOLDENS || resolve(HERE, '../visual/goldens');
const SORTIE = resolve(HERE, 'sortie');
const VIDEOS = resolve(HERE, '../demo/vitrine/videos');
const SLUG = 'premier-compte';
const TOLERANCE = 0.005;
// Jeu d'essai posé par le harnais (bin `jeu-essai`) : deux comptes fictifs, et le lien du dernier
// message déposé pour A, lu par le harnais dans la base d'essai (aucune route ne le rend).
const A = process.env.DF_PARCOURS_ADRESSE_A ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_B ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const LIEN = process.env.DF_PARCOURS_LIEN ?? '';
const NOUVEAU = 'un nouveau mot de passe du parcours';
// Story 1.1 : le compte créé par les écrans (adresse fictive neuve, tirée par parcours.sh) ; son lien
// de confirmation est lu dans la file par le guetteur de parcours.sh, qui le dépose dans sortie/.
const INSCRIT = process.env.DF_PARCOURS_INSCRIT ?? '';
const MDP_INSCRIT = 'le mot de passe du premier compte';
// Story 2.1 : l'identité de l'entreprise saisie par les écrans (données fictives).
const SAISIE = [
  ['#nom', 'Atelier Moussa'],
  ['#forme', 'Entreprise individuelle'],
  ['#activite', 'Couture et retouches'],
  ['#adresse-entreprise', 'Rue des essais\nPorte 4'],
  ['#ville', 'Ville d\'essai'],
  ['#telephone', '+000 00 00 00 00'],
  ['#courriel', 'atelier@parcours.invalid'],
];

if (!existsSync(SORTIE)) mkdirSync(SORTIE, { recursive: true });
let echecs = 0;
const narration = [];
const debut = Date.now();
const cadence = MODE === 'film' ? 1000 : 0; // une action par seconde dans le film
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

// --- Le langage du parcours : Étant donné, Quand, Alors -----------------------------------------
async function etape(mot, texte, action) {
  const libelle = `${mot} ${texte}`;
  narration.push({ t: Math.round((Date.now() - debut) / 1000), texte: libelle });
  try {
    await action();
    if (MODE === 'e2e') console.log(`  ✓ ${libelle}`);
  } catch (e) {
    echecs++;
    console.log(`  ✗ ${libelle} : ${e.message.split('\n')[0]}`);
  }
  if (cadence) await pause(cadence);
}
const etantDonne = (t, a) => etape('Étant donné', t, a);
const quand = (t, a) => etape('Quand', t, a);
const alors = (t, a) => etape('Alors', t, a);
const exiger = (cond, message) => { if (!cond) throw new Error(message); };
// Attendre une condition lue depuis le parcours (jamais par une fonction évaluée dans la page : la
// CSP des pages refuse l'évaluation d'un texte comme du script, et c'est voulu).
async function attendre(condition, message, delai = 10_000) {
  const fin = Date.now() + delai;
  while (Date.now() < fin) {
    if (await condition().catch(() => false)) return;
    await pause(100);
  }
  throw new Error(message);
}

// `masques` : ce qui change d'un passage à l'autre (une adresse tirée au hasard), recouvert d'un aplat.
async function golden(page, nom, masques = []) {
  if (MODE !== 'visuel') return;
  await page.evaluate(() => document.activeElement instanceof HTMLElement && document.activeElement.blur());
  const fichier = `parcours-${nom}.png`;
  const capture = resolve(SORTIE, fichier);
  await page.screenshot({ path: capture, animations: 'disabled', caret: 'hide', mask: masques });
  const ref = resolve(GOLDENS, fichier);
  if (CAPTURE || !existsSync(ref)) {
    writeFileSync(ref, readFileSync(capture));
    console.log(`  ⬇ golden écrit : ${fichier}`);
    return;
  }
  const a = PNG.sync.read(readFileSync(ref));
  const b = PNG.sync.read(readFileSync(capture));
  if (a.width !== b.width || a.height !== b.height) {
    echecs++;
    console.log(`  ✗ golden ${fichier} : dimensions différentes (${a.width}×${a.height} contre ${b.width}×${b.height})`);
    return;
  }
  const diff = new PNG({ width: a.width, height: a.height });
  const n = pixelmatch(a.data, b.data, diff.data, a.width, a.height, { threshold: 0.1 });
  const part = n / (a.width * a.height);
  if (part > TOLERANCE) {
    echecs++;
    writeFileSync(resolve(SORTIE, `parcours-${nom}.diff.png`), PNG.sync.write(diff));
    console.log(`  ✗ golden ${fichier} : ${(part * 100).toFixed(3)} % de pixels changés ; différence : harness/parcours/sortie/parcours-${nom}.diff.png`);
  } else {
    console.log(`  ✓ golden ${fichier} : ${(part * 100).toFixed(3)} %`);
  }
}

// Contrôle d'accessibilité automatique (axe-core, WCAG 2.1 A et AA) des pages publiques — repris
// et réduit de harness/e2e/accessibilite.cjs de Carnet (commit 0599224c) : un
// **rapport de jalon**, non bloquant (harness/parcours/sortie/accessibilite.json). L'outil s'injecte
// dans un contexte qui contourne la CSP (les pages, elles, n'acceptent aucun script ajouté).
async function accessibilite(page) {
  const axe = resolve(HERE, '../../frontend/node_modules/axe-core/axe.min.js');
  if (!existsSync(axe)) {
    console.log('  · accessibilité : axe-core absent (frontend/node_modules), rapport non produit');
    return;
  }
  // Pages publiques (story 1.2 : l'accueil est protégé, il renverrait à la connexion pendant l'audit).
  const pages = ['/app/inscription/', '/app/connexion/'];
  const ctx = await page.context().browser().newContext({ bypassCSP: true, viewport: { width: 360, height: 740 } });
  const rapport = [];
  for (const chemin of pages) {
    const p = await ctx.newPage();
    await p.goto(`${BASE}${chemin}`, { waitUntil: 'networkidle' });
    await p.evaluate(readFileSync(axe, 'utf8'));
    const r = await p.evaluate(() => window.axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'] } }));
    rapport.push({ page: chemin, violations: r.violations.map((v) => ({ id: v.id, impact: v.impact, cibles: v.nodes.map((n) => n.target.join(' ')).slice(0, 5) })) });
    await p.close();
  }
  await ctx.close();
  writeFileSync(resolve(SORTIE, 'accessibilite.json'), JSON.stringify(rapport, null, 2) + '\n');
  const n = rapport.reduce((t, r) => t + r.violations.length, 0);
  console.log(`  · accessibilité (rapport de jalon, non bloquant) : ${n} violation(s) WCAG 2.1 AA sur ${pages.join(', ')}`);
}

// Le lien de confirmation du compte créé pendant le parcours, déposé par le guetteur de parcours.sh.
async function lienDeConfirmation() {
  const fichier = resolve(SORTIE, 'lien-confirmation.txt');
  const fin = Date.now() + 20_000;
  while (Date.now() < fin) {
    if (existsSync(fichier)) return readFileSync(fichier, 'utf8').trim();
    await pause(250);
  }
  throw new Error('aucun lien de confirmation lu dans la file');
}

// Le service répond-il ? Sinon, échec rapide, avec la raison.
async function serviceJoignable() {
  const fin = Date.now() + 15_000;
  let raison = '';
  while (Date.now() < fin) {
    try {
      const r = await fetch(`${BASE}/api/v1/sante`, { signal: AbortSignal.timeout(2000) });
      if (r.ok) return null;
      raison = `santé ${r.status}`;
    } catch (e) {
      raison = e.cause?.code ?? e.message;
    }
    await pause(500);
  }
  return raison;
}

const raison = await serviceJoignable();
if (raison) {
  console.log(`  ✗ le service ne répond pas sur ${BASE} : ${raison}`);
  console.log('\nparcours: 🔴 (service injoignable)');
  process.exit(1);
}
exiger(A && B && MDP && LIEN && INSCRIT, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_A, _B, _MDP, _LIEN, _INSCRIT)');

const navigateur = guetterArret(await chromium.launch({ args: ['--no-sandbox', '--disable-dev-shm-usage'] }));
const options = { viewport: { width: 360, height: 740 }, reducedMotion: 'reduce' };
const ctxA = await navigateur.newContext(MODE === 'film' ? { ...options, recordVideo: { dir: VIDEOS, size: { width: 360, height: 740 } } } : options);
const ctxB = await navigateur.newContext(options);
const aJeter = [];
let film = null;
try {
  const page = await ctxA.newPage();
  if (page.video()) film = await page.video().path();
  if (MODE === 'e2e') await accessibilite(page);
  const session = (ctx) => ctx.cookies().then((cs) => cs.find((c) => c.name === 'df_session')?.value);
  const csrf = (ctx) => ctx.cookies().then((cs) => cs.find((c) => c.name === 'df_csrf')?.value ?? '');
  const lireSession = (p) => p.evaluate(() => fetch('/api/v1/session', { credentials: 'same-origin' }).then((r) => r.status).catch(() => 0));

  // --- FC-1, premier usage (story 1.1) : je donne mon adresse, je reçois un lien, je choisis mon mot
  // de passe, j'arrive sur un accueil vide.
  const texte = (p, sel) => p.locator(sel).innerText();
  await etantDonne('la page « créer un compte », ouverte à 360 px', async () => {
    const r = await page.goto(`${BASE}/app/inscription/`, { waitUntil: 'networkidle' });
    exiger(r.status() === 200, `page ${r.status()}`);
    exiger(!(await page.locator('nav.barre-basse').isVisible()), 'barre basse sur une page publique');
    exiger(await page.locator('#adresse').isVisible(), 'champ de l\'adresse absent');
  });
  await golden(page, 'inscription');
  if (MODE === 'e2e') {
    await quand('j\'envoie une adresse mal formée, puis rien', async () => {
      await page.fill('#adresse', 'pas une adresse');
      await page.click('#envoyer');
      await page.locator('#erreur').waitFor();
      exiger((await texte(page, '#erreur')).includes('n\'est pas valide'), 'refus de l\'adresse non dit');
      await page.fill('#adresse', '');
      await page.click('#envoyer');
      await attendre(async () => (await texte(page, '#erreur')).includes('obligatoire'), 'adresse vide : refus non dit');
      exiger(page.url().endsWith('/app/inscription/'), 'l\'écran a quitté la page');
    });
  }
  await quand('je donne mon adresse électronique', async () => {
    await page.fill('#adresse', `  ${INSCRIT.toUpperCase()} `);
    await Promise.all([page.waitForURL('**/app/inscription/envoye/'), page.click('#envoyer')]);
  });
  await alors('l\'écran répond « si cette adresse peut recevoir un compte, un message vient de partir »', async () => {
    exiger((await texte(page, '#message-parti')) === 'Si cette adresse peut recevoir un compte, un message vient de partir.', 'phrase attendue absente');
  });
  await golden(page, 'message-parti');
  let lien = '';
  await alors('un message portant un lien à usage unique est déposé dans la file des courriels', async () => {
    lien = await lienDeConfirmation();
    exiger(/^[0-9a-f]{64}$/.test(lien), 'lien mal formé');
  });
  if (MODE === 'e2e') {
    await quand('quelqu\'un demande une inscription avec une adresse qui a déjà un compte', async () => {
      const autre = await ctxB.newPage();
      await autre.goto(`${BASE}/app/inscription/`, { waitUntil: 'networkidle' });
      await autre.fill('#adresse', A);
      await Promise.all([autre.waitForURL('**/app/inscription/envoye/'), autre.click('#envoyer')]);
      exiger((await texte(autre, '#message-parti')).startsWith('Si cette adresse peut recevoir un compte'), 'la réponse diffère');
      await autre.close();
    });
  }
  await quand('j\'ouvre le lien sur un autre appareil', async () => {
    await ctxA.clearCookies();
    const r = await page.goto(`${BASE}/app/confirmer/#${lien}`, { waitUntil: 'networkidle' });
    exiger(r.status() === 200, `page ${r.status()}`);
    await page.locator('#mot-de-passe').waitFor();
    exiger((await page.locator('#mot-de-passe').getAttribute('type')) === 'password', 'le mot de passe serait affiché');
  });
  await alors('le lien quitte la barre d\'adresse dès qu\'il est lu', async () => {
    exiger(!page.url().includes('#') && !page.url().includes(lien), `adresse ${page.url()}`);
  });
  await golden(page, 'confirmer');
  if (MODE === 'e2e') {
    await quand('je choisis un mot de passe trop court', async () => {
      await page.fill('#mot-de-passe', 'court');
      await page.click('#valider');
      await page.locator('#erreur').waitFor();
      exiger((await texte(page, '#erreur')).includes('au moins 12 caractères'), 'refus du mot de passe non dit');
    });
  }
  await quand('je choisis un mot de passe accepté', async () => {
    await page.fill('#mot-de-passe', MDP_INSCRIT);
    await Promise.all([page.waitForURL(`${BASE}/app/`), page.click('#valider')]);
  });
  await alors('mon compte est actif, ma session est ouverte et j\'arrive sur l\'accueil, vide', async () => {
    await page.waitForLoadState('networkidle');
    exiger((await lireSession(page)) === 200, 'session non ouverte');
    exiger((await texte(page, 'h1')) === 'Accueil', 'pas sur l\'accueil');
  });
  // Story 7.1 : un compte neuf est guidé vers ses premières actions ; « nouveau devis » est le
  // premier geste proposé.
  await alors('« nouveau devis » est le premier geste proposé, et je suis guidé vers mes premières actions', async () => {
    await page.locator('#accueil[data-etat="neuf"]').waitFor();
    exiger((await page.locator('#accueil a').first().getAttribute('id')) === 'nouveau-devis', 'nouveau devis n\'est pas le premier geste');
    exiger((await page.locator('#guide-entreprise').count()) === 1 && (await page.locator('#guide-client').count()) === 1, 'guide absent');
  });
  await golden(page, 'accueil');
  if (MODE === 'e2e') {
    await quand('le même lien est rouvert', async () => {
      const autre = await ctxB.newPage();
      await autre.goto(`${BASE}/app/confirmer/#${lien}`, { waitUntil: 'networkidle' });
      await autre.fill('#mot-de-passe', 'un autre mot de passe assez long');
      await autre.click('#valider');
      await autre.locator('#perime').waitFor();
      await autre.close();
    });
    await alors('il ne vaut plus : une seule activation, et le premier mot de passe ouvre la session', async () => {
      const r = await ctxB.request.post(`${BASE}/api/v1/session`, { data: { adresse: INSCRIT, mot_de_passe: MDP_INSCRIT } });
      exiger(r.status() === 200, `connexion ${r.status()}`);
      await ctxB.clearCookies();
    });
  }

  // --- FC-1, « décrire son entreprise » (story 2.1) : depuis « Mon compte », la page « Mon entreprise ».
  const entreprisePrete = (p) => p.locator('#entreprise[data-pret]').waitFor();
  await quand('j\'ouvre « Mon entreprise » depuis « Mon compte »', async () => {
    await Promise.all([page.waitForURL('**/app/compte/'), page.click('nav.barre-basse a[data-cle="compte"]')]);
    await Promise.all([page.waitForURL('**/app/entreprise/'), page.click('#mon-entreprise')]);
    await entreprisePrete(page);
  });
  await alors('le formulaire est vide : rien n\'est encore enregistré', async () => {
    exiger((await page.locator('#nom').inputValue()) === '', 'nom déjà rempli');
    exiger((await page.locator('#entreprise').getAttribute('data-version')) === '', 'une version existe déjà');
  });
  await golden(page, 'entreprise-vide');
  await quand('j\'enregistre un nom fait d\'espaces et une adresse électronique mal formée', async () => {
    await page.fill('#nom', '   ');
    await page.fill('#courriel', 'pas une adresse');
    await page.click('#enregistrer');
    await page.locator('#erreur').waitFor();
  });
  await alors('rien n\'est enregistré, et l\'écran dit chaque règle non tenue', async () => {
    const e = await texte(page, '#erreur');
    exiger(e.includes('Le nom de l\'entreprise est obligatoire.') && e.includes('adresse électronique'), `message : ${e}`);
    exiger((await page.locator('#entreprise').getAttribute('data-version')) === '', 'une version est née');
  });
  await golden(page, 'entreprise-erreur');
  await quand('j\'enregistre le nom et les coordonnées de mon entreprise', async () => {
    for (const [champ, valeur] of SAISIE) await page.fill(champ, valeur);
    await page.click('#enregistrer');
    await page.locator('#information').waitFor();
  });
  await alors('l\'identité de mon entreprise est enregistrée', async () => {
    exiger((await texte(page, '#information')) === 'Enregistré.', 'enregistrement non dit');
    exiger((await page.locator('#entreprise').getAttribute('data-version')) === '1', 'version attendue : 1');
  });
  await golden(page, 'entreprise-remplie');
  if (MODE === 'e2e') {
    await quand('j\'enregistre sans rien changer', async () => {
      await page.click('#enregistrer');
      await attendre(async () => (await texte(page, '#information')) === 'Enregistré.', 'réponse absente');
    });
    await alors('rien n\'est écrit : la version ne monte pas', async () => {
      exiger((await page.locator('#entreprise').getAttribute('data-version')) === '1', 'la version a monté');
    });
  }

  // --- FC-1, suite (story S4) : le logo de l'entreprise, sur la même page. Images fictives,
  // fabriquées ici (pngjs) ; un faux fichier (un texte nommé .png) pour le refus.
  const imagePng = (r, g, b) => {
    const png = new PNG({ width: 160, height: 80 });
    for (let i = 0; i < png.data.length; i += 4) png.data.set([r, g, b, 255], i);
    return PNG.sync.write(png);
  };
  const logoPret = () => page.locator('#logo[data-pret]').waitFor();
  await quand('je dépose comme logo un fichier qui n\'est pas une image', async () => {
    await logoPret();
    await page.setInputFiles('#logo-fichier', { name: 'logo.png', mimeType: 'image/png', buffer: Buffer.from('ceci est un texte, pas une image') });
    await page.locator('#logo-erreur').waitFor();
  });
  await alors('il est refusé, nommé, et aucun logo n\'est posé', async () => {
    exiger((await texte(page, '#logo-erreur')).includes('pas une image'), `message : ${await texte(page, '#logo-erreur')}`);
    exiger((await page.locator('#logo').getAttribute('data-logo')) === 'absent', 'un logo est apparu');
  });
  await quand('je dépose le logo de mon entreprise', async () => {
    await page.setInputFiles('#logo-fichier', { name: 'logo.png', mimeType: 'image/png', buffer: imagePng(20, 90, 160) });
    await page.locator('#logo-information').waitFor();
  });
  let premier = '';
  await alors('je le vois sur la page', async () => {
    exiger((await page.locator('#logo').getAttribute('data-logo')) === 'present', 'logo absent');
    premier = (await page.locator('#logo-image').getAttribute('src')) ?? '';
    exiger(premier.startsWith('data:image/'), 'image non montrée');
    await page.locator('#logo').scrollIntoViewIfNeeded();
  });
  await golden(page, 'entreprise-logo');
  if (MODE === 'e2e') {
    await alors('le service le ressert avec un type fixe, ré-encodé, et je le retrouve en rouvrant la page', async () => {
      const r = await page.request.get(`${BASE}/api/v1/entreprise/logo`);
      exiger(r.status() === 200 && ['image/png', 'image/jpeg'].includes(r.headers()['content-type']), `relecture ${r.status()} ${r.headers()['content-type']}`);
      await page.reload({ waitUntil: 'networkidle' });
      await logoPret();
      exiger((await page.locator('#logo').getAttribute('data-logo')) === 'present', 'logo perdu au rechargement');
    });
  }
  await quand('je remplace le logo', async () => {
    await page.setInputFiles('#logo-fichier', { name: 'autre.png', mimeType: 'image/png', buffer: imagePng(200, 120, 20) });
    await attendre(async () => ((await page.locator('#logo-image').getAttribute('src')) ?? '') !== premier, 'logo non remplacé');
  });
  await alors('le nouveau logo remplace l\'ancien', async () => {
    exiger((await texte(page, '#logo-information')) === 'Logo enregistré.', 'remplacement non dit');
  });
  await quand('je retire le logo', async () => {
    await page.click('#logo-retirer');
    await attendre(async () => (await page.locator('#logo').getAttribute('data-logo')) === 'absent', 'logo encore là');
  });
  await alors('l\'ancien n\'est plus servi', async () => {
    exiger((await texte(page, '#logo-information')) === 'Logo retiré.', 'retrait non dit');
    if (MODE === 'e2e') {
      const r = await page.request.get(`${BASE}/api/v1/entreprise/logo`);
      exiger(r.status() === 404, `logo encore servi : ${r.status()}`);
    }
  });

  // --- FC-1, suite (story 1.2) : « Mon compte », se déconnecter, se reconnecter sur un autre appareil.
  await quand('j\'ouvre « Mon compte »', async () => {
    await Promise.all([page.waitForURL('**/app/compte/'), page.click('nav.barre-basse a[data-cle="compte"]')]);
    await attendre(async () => (await texte(page, '#adresse-du-compte')).includes('@'), 'adresse du compte non lue');
  });
  await alors('j\'y vois l\'adresse de mon compte et le bouton « se déconnecter »', async () => {
    exiger((await texte(page, '#adresse-du-compte')) === INSCRIT, 'adresse du compte absente');
    exiger(await page.locator('#se-deconnecter').isVisible(), 'bouton absent');
  });
  await golden(page, 'compte', [page.locator('#adresse-du-compte')]);
  await quand('je passe par l\'accueil, reviens à « Mon compte », puis me déconnecte', async () => {
    await Promise.all([page.waitForURL(`${BASE}/app/`), page.click('nav.barre-basse a[data-cle="accueil"]')]);
    await Promise.all([page.waitForURL('**/app/compte/'), page.click('nav.barre-basse a[data-cle="compte"]')]);
    await attendre(async () => (await texte(page, '#adresse-du-compte')) === INSCRIT, 'adresse du compte non lue');
    await Promise.all([page.waitForURL('**/app/connexion/'), page.click('#se-deconnecter')]);
  });
  await alors('plus rien de mes données n\'est consultable, même par le retour en arrière', async () => {
    // La déconnexion remplace l'entrée de « Mon compte » ; deux pages en arrière, c'est la première
    // visite de « Mon compte », celle qui a montré l'adresse.
    // Un seul saut de deux pages : deux retours successifs croiseraient le renvoi de la garde.
    const vues = [];
    const noter = (f) => f === page.mainFrame() && vues.push(new URL(f.url()).pathname);
    page.on('framenavigated', noter);
    await page.evaluate(() => history.go(-2));
    await page.waitForURL('**/app/compte/', { timeout: 5_000 }).catch(() => {});
    const adresseVisible = await page.locator('#adresse-du-compte').innerText({ timeout: 500 }).then((t) => t.includes('@')).catch(() => false);
    exiger(!adresseVisible, 'l\'adresse du compte se montre au retour en arrière');
    await page.waitForURL('**/app/connexion/');
    page.off('framenavigated', noter);
    exiger(vues[0] === '/app/compte/', `le retour n'est pas revenu à « Mon compte » : ${vues.join(' → ')}`);
    await page.waitForLoadState('networkidle');
    exiger((await lireSession(page)) === 401, 'la session vit encore');
    exiger(!(await page.content()).includes(INSCRIT), 'l\'adresse du compte est encore à l\'écran');
  });
  if (MODE === 'e2e') {
    await quand('j\'ouvre une page protégée sans être connecté', async () => {
      await page.goto(`${BASE}/app/compte/`);
      await page.waitForURL('**/app/connexion/');
    });
    await alors('je suis renvoyé à la connexion, et rien ne s\'est montré', async () => {
      exiger(!(await page.content()).includes(INSCRIT), 'adresse montrée');
    });
  }
  await etantDonne('la page « se connecter »', async () => {
    const r = await page.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
    exiger(r.status() === 200, `page ${r.status()}`);
    exiger(!(await page.locator('nav.barre-basse').isVisible()), 'barre basse sur une page publique');
  });
  await golden(page, 'connexion');
  const essayer = async (p, adresse, mdp) => {
    await p.fill('#adresse', adresse);
    await p.fill('#mot-de-passe', mdp);
    const avant = await p.locator('#connexion').getAttribute('data-echecs');
    await p.click('#se-connecter');
    await attendre(async () => (await p.locator('#connexion').getAttribute('data-echecs')) !== avant, 'aucune réponse à l\'essai');
    await p.locator('#erreur').waitFor();
    exiger((await p.locator('#mot-de-passe').inputValue()) === '', 'le mot de passe reste dans le champ');
    return texte(p, '#erreur');
  };
  await quand('je me trompe de mot de passe, puis d\'adresse', async () => {
    const faux = await essayer(page, INSCRIT, 'pas le bon mot de passe');
    const inconnue = await essayer(page, 'personne@parcours.invalid', MDP_INSCRIT);
    exiger(faux === 'Adresse ou mot de passe incorrect.', `message : ${faux}`);
    exiger(inconnue === faux, 'les deux refus diffèrent');
  });
  await golden(page, 'connexion-erreur');
  if (MODE === 'e2e') {
    await quand('j\'envoie des champs vides, puis l\'adresse d\'un compte en attente', async () => {
      await page.fill('#adresse', '');
      await page.fill('#mot-de-passe', '');
      await page.click('#se-connecter');
      await attendre(async () => (await texte(page, '#erreur')).includes('Donnez votre adresse'), 'champs vides : refus non dit');
      const attente = `attente-${Date.now()}@parcours.invalid`;
      const r = await ctxB.request.post(`${BASE}/api/v1/inscription`, { data: { adresse: attente } });
      exiger(r.status() === 202, `inscription ${r.status()}`);
      exiger((await essayer(page, attente, MDP_INSCRIT)) === 'Adresse ou mot de passe incorrect.', 'un compte en attente se distingue');
    });
  }
  await quand('cinq essais échouent de suite', async () => {
    const autre = await ctxB.newPage();
    await autre.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
    for (let i = 0; i < 5; i++) await essayer(autre, 'verrou@parcours.invalid', 'pas le bon mot de passe');
    exiger((await texte(autre, '#erreur')).startsWith('Trop d\'essais'), 'verrou non dit');
    await golden(autre, 'connexion-verrou');
    await autre.close();
  });
  await quand('je me connecte avec mon adresse et mon mot de passe', async () => {
    await page.fill('#adresse', INSCRIT);
    await page.fill('#mot-de-passe', MDP_INSCRIT);
    await Promise.all([page.waitForURL(`${BASE}/app/`), page.click('#se-connecter')]);
  });
  await alors('j\'arrive sur l\'accueil de mon compte', async () => {
    await page.waitForLoadState('networkidle');
    exiger((await lireSession(page)) === 200 && (await texte(page, 'h1')) === 'Accueil', 'pas sur l\'accueil');
  });
  if (MODE === 'e2e') {
    const ctxC = await navigateur.newContext(options);
    try {
      const pc = await ctxC.newPage();
      await quand('je me connecte aussi depuis un autre appareil', async () => {
        await pc.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
        await pc.fill('#adresse', INSCRIT);
        await pc.fill('#mot-de-passe', MDP_INSCRIT);
        await Promise.all([pc.waitForURL(`${BASE}/app/`), pc.click('#se-connecter')]);
      });
      await alors('les deux appareils gardent chacun leur session', async () => {
        exiger((await lireSession(page)) === 200 && (await lireSession(pc)) === 200, 'une des sessions est tombée');
      });
      // Story 2.1 : relecture sur un autre appareil, après déconnexion et reconnexion.
      await quand('j\'ouvre « Mon entreprise » sur cet autre appareil', async () => {
        await pc.goto(`${BASE}/app/entreprise/`, { waitUntil: 'networkidle' });
        await entreprisePrete(pc);
      });
      await alors('j\'y retrouve l\'identité enregistrée sur le premier', async () => {
        for (const [champ, valeur] of SAISIE) exiger((await pc.locator(champ).inputValue()) === valeur, `${champ} non relu`);
      });
      await quand('je la modifie dans deux onglets ouverts sur la même version', async () => {
        const onglet = await ctxA.newPage();
        await page.goto(`${BASE}/app/entreprise/`, { waitUntil: 'networkidle' });
        await onglet.goto(`${BASE}/app/entreprise/`, { waitUntil: 'networkidle' });
        await Promise.all([entreprisePrete(page), entreprisePrete(onglet)]);
        await onglet.fill('#nom', 'Atelier Moussa et fils');
        await onglet.click('#enregistrer');
        await onglet.locator('#information').waitFor();
        await onglet.close();
        await page.fill('#telephone', '+000 11 11 11 11');
        await page.click('#enregistrer');
        await page.locator('#erreur').waitFor();
      });
      await alors('le second est refusé : rien n\'est écrasé, je suis prévenu, ma saisie reste à l\'écran', async () => {
        exiger((await texte(page, '#erreur')).includes('modifiée sur un autre appareil'), 'conflit non dit');
        exiger((await page.locator('#telephone').inputValue()) === '+000 11 11 11 11', 'saisie perdue');
        exiger((await page.locator('#nom').inputValue()) === 'Atelier Moussa', 'saisie remplacée');
        const r = await pc.request.get(`${BASE}/api/v1/entreprise`);
        const v = await r.json();
        exiger(v.identite.nom === 'Atelier Moussa et fils' && v.identite.telephone === '+000 00 00 00 00', `en ligne : ${JSON.stringify(v.identite)}`);
      });
      await quand('j\'enregistre un nom piégé, puis rouvre la page', async () => {
        let alerte = false;
        pc.on('dialog', (d) => { alerte = true; d.dismiss(); });
        await pc.reload({ waitUntil: 'networkidle' });
        await entreprisePrete(pc);
        await pc.fill('#nom', '<img src=x onerror=alert(1)>Atelier');
        await pc.click('#enregistrer');
        await pc.locator('#information').waitFor();
        await pc.reload({ waitUntil: 'networkidle' });
        await entreprisePrete(pc);
        exiger((await pc.locator('#nom').inputValue()) === '<img src=x onerror=alert(1)>Atelier', 'texte non gardé tel quel');
        exiger(!alerte && (await pc.locator('#entreprise img').count()) === 0, 'le texte piégé a eu un effet');
      });
      await quand('la session de cet appareil prend fin pendant l\'usage d\'une page', async () => {
        await pc.goto(`${BASE}/app/compte/`, { waitUntil: 'networkidle' });
        await ctxC.clearCookies();
        await Promise.all([pc.waitForURL('**/app/connexion/?fin=session'), pc.click('#se-deconnecter')]);
      });
      await alors('je suis renvoyé à la connexion, avec un message clair', async () => {
        await pc.locator('#information').waitFor();
        exiger((await texte(pc, '#information')).startsWith('Votre session a pris fin'), 'message absent');
        exiger((await lireSession(page)) === 200, 'l\'autre appareil a perdu sa session');
      });
    } finally {
      await ctxC.close();
    }
  }

  // --- Le banc du socle (S0.13) : deux sessions, deux onglets, réseau coupé, lien lu dans la file.

  await quand('A ouvre sa session', async () => {
    const r = await ctxA.request.post(`${BASE}/api/v1/session`, { data: { adresse: A, mot_de_passe: MDP } });
    exiger(r.status() === 200, `connexion ${r.status()}`);
  });
  await alors('la page la reconnaît', async () => {
    exiger((await lireSession(page)) === 200, 'session non reconnue par la page');
  });

  await quand('B ouvre la sienne, dans un autre navigateur', async () => {
    const r = await ctxB.request.post(`${BASE}/api/v1/session`, { data: { adresse: B, mot_de_passe: MDP } });
    exiger(r.status() === 200, `connexion de B ${r.status()}`);
  });
  await alors('chacune garde ses cookies', async () => {
    const [sa, sb] = [await session(ctxA), await session(ctxB)];
    exiger(sa && sb && sa !== sb, 'les deux sessions partagent un cookie');
  });
  if (MODE === 'e2e') {
    await alors('B ne lit pas l\'entreprise d\'un autre compte : il n\'en a pas (story 2.1)', async () => {
      const r = await ctxB.request.get(`${BASE}/api/v1/entreprise`);
      exiger(r.status() === 404, `lecture ${r.status()}`);
    });
  }

  await quand('A ouvre un second onglet', async () => {
    const onglet = await ctxA.newPage();
    if (onglet.video()) aJeter.push(await onglet.video().path());
    await onglet.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
    exiger((await lireSession(onglet)) === 200, 'le second onglet ne partage pas la session');
    await onglet.close();
  });

  await quand('le réseau est coupé', async () => {
    await ctxA.setOffline(true);
    exiger((await lireSession(page)) === 0, 'une requête est passée sans réseau');
  });
  await alors('les requêtes échouent, puis repassent au retour du réseau', async () => {
    await ctxA.setOffline(false);
    exiger((await lireSession(page)) === 200, 'la requête ne repasse pas au retour du réseau');
  });

  await quand('A choisit un nouveau mot de passe par le lien lu dans la file des courriels', async () => {
    const r = await ctxA.request.post(`${BASE}/api/v1/mot-de-passe`, { data: { jeton: LIEN, mot_de_passe: NOUVEAU } });
    exiger(r.status() === 204, `lien ${r.status()}`);
  });
  await alors('ses sessions sont fermées, celle de B non', async () => {
    exiger((await lireSession(page)) === 401, 'la session de A vit encore');
    const pb = await ctxB.newPage();
    await pb.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
    exiger((await lireSession(pb)) === 200, 'la session de B a été touchée');
    await pb.close();
  });
  await alors('A se reconnecte avec le nouveau mot de passe, puis ferme sa session', async () => {
    const r = await ctxA.request.post(`${BASE}/api/v1/session`, { data: { adresse: A, mot_de_passe: NOUVEAU } });
    exiger(r.status() === 200, `reconnexion ${r.status()}`);
    const f = await ctxA.request.delete(`${BASE}/api/v1/session`, { headers: { 'X-DF-CSRF': await csrf(ctxA) } });
    exiger(f.status() === 204, `fermeture ${f.status()}`);
  });
  await page.goto(`${BASE}/app/page-inconnue`, { waitUntil: 'networkidle' });
  await golden(page, 'introuvable');
  await page.close();
} finally {
  await ctxA.close();
  await ctxB.close();
  await navigateur.close();
}

if (MODE === 'film') {
  // La vidéo de la page principale, nommée ; celle du second onglet est retirée.
  for (const f of aJeter) if (existsSync(f)) unlinkSync(f);
  if (film && existsSync(film)) renameSync(film, resolve(VIDEOS, `${SLUG}.webm`));
  writeFileSync(resolve(VIDEOS, `${SLUG}.json`), JSON.stringify({ slug: SLUG, title: 'Premier compte (FC-1) : mon adresse, le lien reçu, mon mot de passe, l\'accueil, mon entreprise ; puis le banc du socle (360 px)', narration }, null, 2) + '\n');
  console.log(`film : harness/demo/vitrine/videos/${SLUG}.webm`);
}
console.log('');
console.log(`parcours (${MODE}): ${echecs === 0 ? '🟢' : '🔴'}`);
process.exit(echecs === 0 ? 0 : 1);
