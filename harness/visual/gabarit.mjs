// S0.7 — pages légères, pensées pour le téléphone : quatre classes de tests dans un vrai Chromium,
// à 360 px de large, sur la page du gabarit servie par le programme (gate `visuel`).
//   @happy    page du gabarit à 360 px : sans défilement de côté, zones tactiles ≥ 44 px, barre basse ;
//             golden `gabarit-360.png` (pris s'il n'existe pas ; jamais réécrit sans relecture humaine)
//   @negative page inconnue : 404, page « introuvable » en français, pas une erreur brute
//   @edge     largeur de 320 px ; texte très long dans la barre ; texte agrandi à 200 %
//   @security script et style ajoutés sans empreinte : bloqués par la CSP ; rien chargé d'un autre
//             site ; affichage dans un cadre interdit par le serveur
import { chromium } from 'playwright';
import { PNG } from 'pngjs';
import pixelmatch from 'pixelmatch';
import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

const BASE = process.env.DF_VISUAL_BASE_URL ?? 'http://127.0.0.1:8080';
const MODE = process.env.DF_VISUAL_MODE ?? 'compare';
const TOLERANCE = Number(process.env.VISUAL_TOLERANCE ?? '0.005');
const HERE = dirname(new URL(import.meta.url).pathname);
const GOLDEN = resolve(HERE, 'goldens', 'gabarit-360.png');
const OUT = resolve(HERE, 'test-results');
if (!existsSync(OUT)) mkdirSync(OUT, { recursive: true });

let echecs = 0;
const verifier = (libelle, ok, detail = '') => {
  console.log(`  ${ok ? '✓' : '✗'} ${libelle}${ok || !detail ? '' : ` : ${detail}`}`);
  if (!ok) echecs++;
};

// Mesures d'une page ouverte : défilement de côté, position de la barre, taille des zones tactiles.
const mesurer = (page) =>
  page.evaluate(() => {
    const barre = document.querySelector('nav.barre-basse');
    const r = barre?.getBoundingClientRect();
    const tactiles = [...document.querySelectorAll('nav.barre-basse a, a.bouton, button')].map((e) => {
      const b = e.getBoundingClientRect();
      return { h: b.height, w: b.width };
    });
    return {
      defilementDeCote: document.documentElement.scrollWidth > window.innerWidth,
      largeur: document.documentElement.scrollWidth,
      barreEnBas: !!r && Math.abs(r.bottom - window.innerHeight) < 1 && getComputedStyle(barre).position === 'fixed',
      tactilesMin: tactiles.length ? Math.min(...tactiles.map((t) => Math.min(t.h, t.w))) : 0,
    };
  });

// Story 1.2 : l'accueil est protégé ; le gabarit s'y mesure avec une session simulée (ce test n'a
// pas de compte : la lecture de la session est servie par le harnais, le reste par le programme).
// Story 7.1 : l'accueil lit aussi le sien, simulé de même (un compte neuf).
// Story 7.4 : la réponse simulée suit le contrat (rien qui attend, aucun document récent).
// Story 6.7 (S10, voie 1) : et les factures à encaisser (aucune).
const sessionSimulee = async (c) => {
  await c.route('**/api/v1/session', (r) => r.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ etat: 'complete', adresse: 'gabarit@exemple.invalid' }) }));
  await c.route('**/api/v1/accueil', (r) => r.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ brouillons: [], clients: [], entreprise_decrite: false, pays_choisi: false, neuf: true, en_attente: [], en_attente_total: 0, documents_recents: [], a_encaisser: [], a_encaisser_total: 0 }) }));
};
const navigateur = await chromium.launch({ args: ['--no-sandbox', '--disable-dev-shm-usage'] });
try {
  // --- @happy ---------------------------------------------------------------------------------
  const ctx = await navigateur.newContext({ viewport: { width: 360, height: 740 }, reducedMotion: 'reduce' });
  await sessionSimulee(ctx);
  const page = await ctx.newPage();
  const autresSites = [];
  const violations = [];
  page.on('request', (req) => { if (!req.url().startsWith(BASE)) autresSites.push(req.url()); });
  page.on('console', (m) => { if (/Content Security Policy|Content-Security-Policy/i.test(m.text())) violations.push(m.text()); });
  const rep = await page.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
  verifier('@happy page du gabarit servie (200)', rep.status() === 200, `code ${rep.status()}`);
  let m = await mesurer(page);
  verifier('@happy 360 px : aucun défilement de côté', !m.defilementDeCote, `largeur ${m.largeur}`);
  verifier('@happy la navigation est une barre basse', m.barreEnBas);
  verifier('@happy zones tactiles d\'au moins 44 px', m.tactilesMin >= 44, `${m.tactilesMin} px`);
  const textes = await page.evaluate(() => document.body.innerText);
  verifier('@happy textes en français, venus du catalogue', textes.includes('Accueil') && textes.includes('Devis-Factures'));
  await page.evaluate(() => document.activeElement instanceof HTMLElement && document.activeElement.blur());
  const capture = resolve(OUT, 'gabarit-360.png');
  await page.screenshot({ path: capture, animations: 'disabled', caret: 'hide' });
  if (MODE === 'capture' || !existsSync(GOLDEN)) {
    writeFileSync(GOLDEN, readFileSync(capture));
    console.log('  ⬇ golden écrit : gabarit-360.png');
  } else {
    const a = PNG.sync.read(readFileSync(GOLDEN));
    const b = PNG.sync.read(readFileSync(capture));
    if (a.width !== b.width || a.height !== b.height) verifier('@happy golden gabarit-360', false, 'dimensions différentes');
    else {
      const diff = new PNG({ width: a.width, height: a.height });
      const n = pixelmatch(a.data, b.data, diff.data, a.width, a.height, { threshold: 0.1 });
      if (n / (a.width * a.height) > TOLERANCE) writeFileSync(resolve(OUT, 'gabarit-360.diff.png'), PNG.sync.write(diff));
      verifier('@happy golden gabarit-360 (360 px)', n / (a.width * a.height) <= TOLERANCE, `${((100 * n) / (a.width * a.height)).toFixed(3)} % de pixels changés`);
    }
  }

  // --- @security ------------------------------------------------------------------------------
  const csp = await page.evaluate(() => document.querySelector('meta[http-equiv="content-security-policy"]')?.getAttribute('content') ?? '');
  verifier('@security la page porte sa politique de sécurité du contenu (empreintes)', /script-src[^;]*'sha256-/.test(csp) && /default-src 'self'|script-src 'self'/.test(csp), csp.slice(0, 80));
  const injection = await page.evaluate(async () => {
    const s = document.createElement('script');
    s.textContent = 'window.__injecte = 1;';
    document.body.appendChild(s);
    const st = document.createElement('style');
    st.textContent = 'body { background: rgb(255, 0, 0) !important; }';
    document.head.appendChild(st);
    await new Promise((r) => setTimeout(r, 200));
    return { script: window.__injecte === 1, fond: getComputedStyle(document.body).backgroundColor };
  });
  verifier('@security script ajouté sans empreinte : bloqué', !injection.script);
  verifier('@security style ajouté sans empreinte : bloqué', injection.fond !== 'rgb(255, 0, 0)', injection.fond);
  verifier('@security rien n\'est chargé d\'un autre site', autresSites.length === 0, autresSites.join(' '));
  const entetes = rep.headers();
  verifier('@security affichage dans un cadre interdit (X-Frame-Options: DENY)', (entetes['x-frame-options'] ?? '').toUpperCase() === 'DENY');
  await ctx.close();

  // --- @negative ------------------------------------------------------------------------------
  const ctx404 = await navigateur.newContext({ viewport: { width: 360, height: 740 } });
  const p404 = await ctx404.newPage();
  const r404 = await p404.goto(`${BASE}/app/page-qui-n-existe-pas`, { waitUntil: 'networkidle' });
  const t404 = await p404.evaluate(() => document.body.innerText);
  verifier('@negative page inconnue : 404', r404.status() === 404, `code ${r404.status()}`);
  verifier('@negative page inconnue : « introuvable », en français, dans le gabarit', /introuvable/i.test(t404) && (await p404.$('nav.barre-basse')) !== null, t404.slice(0, 60));
  const r404b = await p404.goto(`${BASE}/inconnue.html`);
  verifier('@negative hors de /app aussi : page « introuvable », pas une erreur brute', r404b.status() === 404 && /introuvable/i.test(await p404.evaluate(() => document.body.innerText)));
  await ctx404.close();

  // --- @edge ----------------------------------------------------------------------------------
  const etroit = await navigateur.newContext({ viewport: { width: 320, height: 640 } });
  await sessionSimulee(etroit);
  const pe = await etroit.newPage();
  await pe.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
  m = await mesurer(pe);
  verifier('@edge 320 px : aucun défilement de côté, barre basse', !m.defilementDeCote && m.barreEnBas, `largeur ${m.largeur}`);
  await pe.evaluate(() => {
    const a = document.querySelector('nav.barre-basse a');
    a.textContent = 'Un libellé de navigation exagérément long pour une barre de téléphone '.repeat(3);
    document.querySelector('nav.barre-basse').append(a.cloneNode(true), a.cloneNode(true), a.cloneNode(true));
  });
  m = await mesurer(pe);
  verifier('@edge texte très long dans la barre : aucun défilement de côté', !m.defilementDeCote, `largeur ${m.largeur}`);
  await pe.reload({ waitUntil: 'networkidle' });
  await pe.evaluate(() => { document.documentElement.style.fontSize = '200%'; });
  m = await mesurer(pe);
  verifier('@edge texte agrandi à 200 % : aucun défilement de côté, barre basse, zones ≥ 44 px', !m.defilementDeCote && m.barreEnBas && m.tactilesMin >= 44, JSON.stringify(m));
  await etroit.close();
} finally {
  await navigateur.close();
}
console.log('');
console.log(`gabarit (S0.7): ${echecs === 0 ? '🟢' : '🔴'}`);
process.exit(echecs === 0 ? 0 : 1);
