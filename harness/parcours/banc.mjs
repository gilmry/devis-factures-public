// Outils communs des parcours ajoutés au banc (stories 1.3, 3.1 à 3.3) : le langage « Étant donné,
// Quand, Alors », les goldens à 360 px, l'attente lue depuis le parcours (jamais par une fonction
// évaluée dans la page : la CSP la refuse), le lien déposé par un guetteur de parcours-suite.sh, le
// film. Mêmes règles que parcours.mjs (S0.13), dont ils sont tirés ; parcours.mjs garde ses propres
// copies, pour ne pas toucher au parcours de FC-1 pendant que d'autres stories l'allongent.
import { chromium } from 'playwright';
import { PNG } from 'pngjs';
import pixelmatch from 'pixelmatch';
import { existsSync, mkdirSync, readFileSync, writeFileSync, renameSync, unlinkSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

export const BASE = process.env.DF_PARCOURS_BASE_URL ?? 'http://127.0.0.1:8080';
export const MODE = process.env.DF_PARCOURS_MODE ?? 'e2e';
const CAPTURE = process.env.DF_VISUAL_MODE === 'capture';
const HERE = dirname(new URL(import.meta.url).pathname);
const GOLDENS = process.env.DF_PARCOURS_GOLDENS || resolve(HERE, '../visual/goldens');
export const SORTIE = resolve(HERE, 'sortie');
const VIDEOS = resolve(HERE, '../demo/vitrine/videos');
const TOLERANCE = 0.005;
export const OPTIONS = { viewport: { width: 360, height: 740 }, reducedMotion: 'reduce' };

export const pause = (ms) => new Promise((r) => setTimeout(r, ms));

/** S8VA-E20 : un navigateur qui s'arrête de lui-même (et non par `close()`) le dit, avec l'état de la
 *  machine à cet instant (mémoire disponible, échange libre, charge) : un rouge « browser has been
 *  closed » se lit sans être rejoué. Diagnostic seul : rien n'est relancé. */
export function guetterArret(navigateur) {
  let voulu = false;
  const fermer = navigateur.close.bind(navigateur);
  navigateur.close = (...a) => { voulu = true; return fermer(...a); };
  navigateur.on('disconnected', () => {
    if (voulu) return;
    let machine = '';
    try {
      const m = readFileSync('/proc/meminfo', 'utf8');
      const ko = (n) => Math.round(Number((m.match(new RegExp(`^${n}:\\s+(\\d+)`, 'm')) ?? [])[1] ?? 0) / 1024);
      machine = `mémoire disponible ${ko('MemAvailable')} Mio, échange libre ${ko('SwapFree')} Mio, charge ${readFileSync('/proc/loadavg', 'utf8').trim()}`;
    } catch (e) { machine = `état de la machine illisible (${e.message})`; }
    console.log(`  ✗ le navigateur s'est arrêté de lui-même, à ${new Date().toISOString()} : ${machine}`);
  });
  return navigateur;
}
export const exiger = (cond, message) => { if (!cond) throw new Error(message); };

/** Un parcours : ses étapes, son récit (film), ses échecs. */
export function parcours(slug, titre) {
  if (!existsSync(SORTIE)) mkdirSync(SORTIE, { recursive: true });
  const etat = { echecs: 0, narration: [], debut: Date.now(), film: null, aJeter: [] };
  const cadence = MODE === 'film' ? 1000 : 0;

  async function etape(mot, texte, action) {
    const libelle = `${mot} ${texte}`;
    etat.narration.push({ t: Math.round((Date.now() - etat.debut) / 1000), texte: libelle });
    try {
      await action();
      if (MODE === 'e2e') console.log(`  ✓ ${libelle}`);
    } catch (e) {
      etat.echecs++;
      console.log(`  ✗ ${libelle} : ${e.message.split('\n')[0]}`);
    }
    if (cadence) await pause(cadence);
  }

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
      etat.echecs++;
      console.log(`  ✗ golden ${fichier} : dimensions différentes (${a.width}×${a.height} contre ${b.width}×${b.height})`);
      return;
    }
    const diff = new PNG({ width: a.width, height: a.height });
    const n = pixelmatch(a.data, b.data, diff.data, a.width, a.height, { threshold: 0.1 });
    const part = n / (a.width * a.height);
    if (part > TOLERANCE) {
      etat.echecs++;
      writeFileSync(resolve(SORTIE, `parcours-${nom}.diff.png`), PNG.sync.write(diff));
      console.log(`  ✗ golden ${fichier} : ${(part * 100).toFixed(3)} % de pixels changés ; différence : harness/parcours/sortie/parcours-${nom}.diff.png`);
    } else {
      console.log(`  ✓ golden ${fichier} : ${(part * 100).toFixed(3)} %`);
    }
  }

  /** Le navigateur et le contexte principal (filmé en mode film), et un second contexte. `plus` :
   *  options du contexte en plus de celles du banc (story 4.1 : la langue du navigateur, pour les
   *  champs de date). */
  async function ouvrir(plus = {}) {
    const navigateur = guetterArret(await chromium.launch({ args: ['--no-sandbox', '--disable-dev-shm-usage'] }));
    const options = { ...OPTIONS, ...plus };
    const principal = await navigateur.newContext(MODE === 'film' ? { ...options, recordVideo: { dir: VIDEOS, size: { width: 360, height: 740 } } } : options);
    const page = await principal.newPage();
    if (page.video()) etat.film = await page.video().path();
    return { navigateur, principal, page };
  }

  /** Une page de plus dans le contexte filmé : sa vidéo est retirée du film. */
  async function pageEnPlus(contexte) {
    const p = await contexte.newPage();
    if (p.video()) etat.aJeter.push(await p.video().path());
    return p;
  }

  function finir() {
    if (MODE === 'film') {
      for (const f of etat.aJeter) if (existsSync(f)) unlinkSync(f);
      if (etat.film && existsSync(etat.film)) renameSync(etat.film, resolve(VIDEOS, `${slug}.webm`));
      writeFileSync(resolve(VIDEOS, `${slug}.json`), JSON.stringify({ slug, title: titre, narration: etat.narration }, null, 2) + '\n');
      console.log(`film : harness/demo/vitrine/videos/${slug}.webm`);
    }
    console.log('');
    console.log(`parcours ${slug} (${MODE}): ${etat.echecs === 0 ? '🟢' : '🔴'}`);
    return etat.echecs === 0 ? 0 : 1;
  }

  return {
    etantDonne: (t, a) => etape('Étant donné', t, a),
    quand: (t, a) => etape('Quand', t, a),
    alors: (t, a) => etape('Alors', t, a),
    golden,
    ouvrir,
    pageEnPlus,
    finir,
  };
}

/** Attendre une condition lue depuis le parcours. */
export async function attendre(condition, message, delai = 10_000) {
  const fin = Date.now() + delai;
  while (Date.now() < fin) {
    if (await condition().catch(() => false)) return;
    await pause(100);
  }
  throw new Error(message);
}

/** Le lien déposé par un guetteur de parcours-suite.sh dans sortie/<fichier>. */
export async function lienDuGuetteur(fichier) {
  const chemin = resolve(SORTIE, fichier);
  const fin = Date.now() + 20_000;
  while (Date.now() < fin) {
    if (existsSync(chemin)) return readFileSync(chemin, 'utf8').trim();
    await pause(250);
  }
  throw new Error(`aucun lien lu dans la file (${fichier})`);
}

export const texte = (p, sel) => p.locator(sel).innerText();
export const lireSession = (p) => p.evaluate(() => fetch('/api/v1/session', { credentials: 'same-origin' }).then((r) => r.status).catch(() => 0));
export const csrf = (ctx) => ctx.cookies().then((cs) => cs.find((c) => c.name === 'df_csrf')?.value ?? '');
