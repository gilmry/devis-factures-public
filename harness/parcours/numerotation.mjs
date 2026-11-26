// Voir, et régler si le profil le permet, la forme de ses numéros (story 2.3, FR-012) : zone
// « numérotation » de « Mon entreprise », sous le logo. Joué sur deux comptes neufs du jeu d'essai
// (passés en C et D par parcours-suite.sh). Aucun nom de pays ici : le pays est le premier profil
// offert par le service, comme le choisirait le professionnel. Le catalogue livré ne porte qu'un
// profil sans réglage ; la forme « réglable » de la zone se voit sur une réponse simulée du service
// (profil d'essai, jamais livré) et ce que le service refuse se prouve contre le vrai service.
// Mêmes trois angles que le banc : e2e, visuel (zone en lecture ; zone réglable), film.
import { BASE, MODE, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('numerotation', 'La forme de mes numéros (FR-012) : comment mes documents seront numérotés ; rien à régler si la règle de mon pays ne le permet pas (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const zone = (etat) => page.locator(`#numerotation[data-etat="${etat}"]`);
const ouvrirMonEntreprise = async () => {
  await page.goto(`${BASE}/app/entreprise/`, { waitUntil: 'networkidle' });
  await page.locator('#numerotation:not([data-etat="chargement"])').waitFor();
  await page.locator('#numerotation').scrollIntoViewIfNeeded();
};
const ecrire = async (methode, chemin, data) => {
  const r = await principal.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(principal) }, data });
  return { statut: r.status(), corps: await r.json().catch(() => null) };
};
try {
  await p.etantDonne('un compte neuf, dont l\'entreprise est décrite, sans pays choisi', async () => {
    await connecter(page, A);
    exiger((await ecrire('PUT', '/api/v1/entreprise', { nom: 'Atelier des numéros' })).statut === 200, 'entreprise non décrite');
  });
  await p.quand('j\'ouvre « Mon entreprise »', ouvrirMonEntreprise);
  await p.alors('la zone « numérotation » me dit de choisir d\'abord mon pays', async () => {
    await zone('sans-pays').waitFor();
    exiger((await texte(page, '#numerotation-sans-pays')).startsWith('Choisissez d\'abord votre pays'), 'consigne absente');
  });
  await p.quand('je choisis mon pays et mon régime, puis rouvre la page', async () => {
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    const r = await ecrire('PUT', '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: [] });
    exiger(r.statut === 200, `pays ${r.statut}`);
    await ouvrirMonEntreprise();
  });
  await p.alors('je vois comment mes documents seront numérotés, sans rien à régler', async () => {
    await zone('fixe').waitFor();
    exiger((await texte(page, '#numerotation-fixe')).includes('sans remise à zéro'), 'règle non dite');
    const exemples = await page.locator('#numerotation dd').allInnerTexts();
    exiger(exemples.length > 0 && exemples.every((e) => e === '1, 2, 3…'), `exemples : ${exemples.join(' | ')}`);
    exiger((await page.locator('#numerotation input, #numerotation button').count()) === 0, 'un réglage est proposé');
  });
  await p.golden(page, 'numerotation-lecture');

  await p.quand('un réglage est envoyé directement au service, quel que soit l\'écran', async () => {
    const r = await ecrire('PUT', '/api/v1/entreprise/numerotation', { version: 1, prefixes: [{ type: 'devis', prefixe: 'DEV-' }] });
    exiger(r.statut === 400, `réglage ${r.statut}`);
    exiger(r.corps.details.some((d) => d.includes('ne permet aucun réglage')), `motif : ${JSON.stringify(r.corps)}`);
  });
  await p.alors('il est refusé, nommé, et rien n\'est écrit', async () => {
    const v = await (await principal.request.get(`${BASE}/api/v1/entreprise/numerotation`)).json();
    exiger(v.version === 1 && v.series.every((s) => !s.prefixe), `en ligne : ${JSON.stringify(v)}`);
  });

  // La forme « réglable » de la zone, sur une réponse simulée (profil d'essai) ; l'enregistrement
  // part vers le vrai service, qui refuse ce que le profil livré ne permet pas.
  await p.quand('la règle du pays permettrait un préfixe par type (réponse simulée)', async () => {
    await page.route('**/api/v1/entreprise/numerotation', async (route) => {
      if (route.request().method() !== 'GET') return route.continue();
      await route.fulfill({ json: { version: 1, pays_choisi: true, reglable: true, series: [
        { type: 'devis', prefixe: null, exemples: ['1', '2', '3'] },
        { type: 'facture', prefixe: 'Q-', exemples: ['Q-1', 'Q-2', 'Q-3'] },
      ] } });
    });
    await ouvrirMonEntreprise();
    await zone('reglable').waitFor();
  });
  await p.alors('un champ « préfixe » par type, avec ses premiers numéros, et aucun champ de numéro', async () => {
    exiger((await page.locator('#prefixe-devis').inputValue()) === '' && (await page.locator('#prefixe-facture').inputValue()) === 'Q-', 'préfixes non repris');
    exiger((await page.locator('#numerotation input').count()) === 2, 'un autre champ que les préfixes');
  });
  await p.golden(page, 'numerotation-reglable');
  if (MODE === 'e2e') {
    await p.quand('j\'enregistre un préfixe', async () => {
      await page.fill('#prefixe-devis', 'DEV-');
      await page.click('#numerotation-enregistrer');
      await page.locator('#numerotation-erreur').waitFor();
    });
    await p.alors('le service décide : sous le profil livré, il refuse, et l\'écran le dit', async () => {
      exiger((await texte(page, '#numerotation-erreur')).includes('ne permet aucun réglage'), `erreur : ${await texte(page, '#numerotation-erreur')}`);
      exiger((await page.locator('#prefixe-devis').inputValue()) === 'DEV-', 'saisie perdue');
    });
    await page.unroute('**/api/v1/entreprise/numerotation');

    await p.alors('le réglage de A ne se lit ni ne s\'écrit depuis B (réservé au propriétaire)', async () => {
      const ctxB = await navigateur.newContext();
      try {
        const pb = await ctxB.newPage();
        await connecter(pb, B);
        const vb = await (await ctxB.request.get(`${BASE}/api/v1/entreprise/numerotation`)).json();
        exiger(vb.pays_choisi === false && vb.series.length === 0, `B lit : ${JSON.stringify(vb)}`);
        const r = await ctxB.request.put(`${BASE}/api/v1/entreprise/numerotation`, { headers: { 'X-DF-CSRF': await csrf(ctxB) }, data: { version: 1, prefixes: [] } });
        exiger(r.status() === 404, `B règle : ${r.status()}`);
        const va = await (await principal.request.get(`${BASE}/api/v1/entreprise/numerotation`)).json();
        exiger(va.version === 1, 'le réglage de A a changé');
      } finally { await ctxB.close(); }
    });
    await p.alors('aucun numéro ne se choisit : un champ de rang est refusé par le service', async () => {
      const r = await ecrire('PUT', '/api/v1/entreprise/numerotation', { version: 1, prefixes: [], rang: 42 });
      exiger(r.statut === 400 && r.corps.code === 'validation_champ_inconnu', `rang : ${r.statut}`);
    });
  }
} finally {
  await principal.close();
  await navigateur.close();
}
process.exit(p.finir());
