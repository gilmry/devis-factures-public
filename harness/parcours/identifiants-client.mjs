// Renseigner les identifiants et les qualités d'un client (story 3.4). Joué sur deux comptes neufs du
// jeu d'essai (passés en C et D par parcours-suite.sh). Aucun nom d'identifiant ni de qualité d'un
// pays n'est écrit ici : le parcours choisit le premier profil offert et lit ce que le service
// propose. Mêmes trois angles que le banc : e2e, visuel (golden du bloc), film.
import { BASE, MODE, OPTIONS, parcours, exiger, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('identifiants-client', 'Identifiants et qualités d\'un client (FC-6) : ceux que la règle de mon pays prévoit pour lui ; ses qualités déclarées, jamais déduites (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ecrire = async (ctx, methode, chemin, data) => (await ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data })).status();
const clientId = crypto.randomUUID();
let vue = null;
try {
  await p.etantDonne('mon pays choisi, et une fiche client', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier des clients' })) === 200, 'entreprise');
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: [] })) === 200, 'réglage');
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Office du Fleuve', type: 'entreprise' })) === 201, 'fiche');
    vue = await (await principal.request.get(`${BASE}/api/v1/clients/${clientId}/identifiants`)).json();
    exiger(vue.types.length > 0, 'aucun type proposé');
  });
  await p.quand('j\'ouvre la fiche en modification', async () => {
    await page.goto(`${BASE}/app/clients/modifier/?id=${clientId}`, { waitUntil: 'networkidle' });
    await page.locator('#identifiants-client[data-etat="saisie"]').waitFor();
  });
  await p.alors('les types d\'identifiants du profil pour ce client me sont proposés, et ses qualités', async () => {
    const libelles = await page.locator('#identifiants-client label[for^="identifiant-client-"]').allInnerTexts();
    exiger(JSON.stringify(libelles) === JSON.stringify(vue.types.map((t) => t.nom)), `types : ${libelles.join(' | ')}`);
    exiger((await page.locator('#qualites-client input').count()) === vue.qualites_offertes.length, 'qualités');
  });
  await page.locator('#identifiants-client').scrollIntoViewIfNeeded();
  await p.golden(page, 'identifiants-client');
  const premier = vue.types[0];
  await p.quand('je saisis un identifiant, je déclare ses qualités et j\'enregistre', async () => {
    await page.fill(`#identifiant-client-${premier.id}`, 'AB 123');
    for (const c of await page.locator('#qualites-client input').all()) await c.check();
    await page.click('#identifiants-client-enregistrer');
    await page.locator('#identifiants-client-information').waitFor();
  });
  await p.alors('ils sont gardés, et relus tels quels', async () => {
    await page.reload({ waitUntil: 'networkidle' });
    await page.locator('#identifiants-client[data-etat="saisie"]').waitFor();
    exiger((await page.locator(`#identifiant-client-${premier.id}`).inputValue()) === 'AB 123', 'identifiant non relu');
    exiger((await page.locator('#qualites-client input:checked').count()) === vue.qualites_offertes.length, 'qualités non relues');
  });
  if (MODE === 'e2e') {
    await p.quand('je retire les qualités puis les déclare de nouveau', async () => {
      for (const c of await page.locator('#qualites-client input').all()) await c.uncheck();
      await page.click('#identifiants-client-enregistrer');
      await page.locator('#identifiants-client-information').waitFor();
      const r = await (await principal.request.get(`${BASE}/api/v1/clients/${clientId}/identifiants`)).json();
      exiger(r.qualites.length === 0 && r.version === 3, `en ligne : ${JSON.stringify(r)}`);
    });
    await p.alors('le service garde ce que je déclare, rien d\'autre', async () => {
      exiger((await ecrire(principal, 'PUT', `/api/v1/clients/${clientId}/identifiants`, { version: 3, qualites: ['qualite_hors_du_profil'] })) === 400, 'qualité hors du profil');
    });
    await p.quand('un autre compte tente de lire ou d\'écrire les identifiants de ma fiche', async () => {
      await connecter(await ctxB.newPage(), B);
      const r = await ctxB.request.get(`${BASE}/api/v1/clients/${clientId}/identifiants`);
      exiger(r.status() === 404 && !(await r.text()).includes('AB 123'), `lecture d'un autre : ${r.status()}`);
      exiger((await ecrire(ctxB, 'PUT', `/api/v1/clients/${clientId}/identifiants`, { version: 3 })) === 404, 'écriture d\'un autre');
    });
    await p.alors('il reçoit la réponse d\'une fiche absente', async () => {});
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
