// Déclarer ses identifiants et ses références bancaires (story 2.4) : FC-6, étape « identifiants ».
// Joué sur deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucun nom
// d'identifiant d'un pays n'est écrit ici : le parcours choisit le premier profil offert et lit les
// types que le service propose. Mêmes trois angles que le banc : e2e, visuel (golden du bloc
// « identifiants »), film.
import { BASE, MODE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('identifiants', 'Mes identifiants (FC-6) : les types que la règle de mon pays demande, sous leurs noms ; références bancaires si mon régime les demande (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ecrire = async (ctx, chemin, data) => (await ctx.request.put(`${BASE}${chemin}`, { headers: { 'X-DF-CSRF': await csrf(ctx) }, data })).status();
let vue = null;
try {
  await p.etantDonne('mon entreprise décrite, mon pays et mon régime choisis', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, '/api/v1/entreprise', { nom: 'Atelier des identifiants' })) === 200, 'entreprise');
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    exiger((await ecrire(principal, '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: [] })) === 200, 'réglage');
    vue = await (await principal.request.get(`${BASE}/api/v1/entreprise/identifiants`)).json();
    exiger(vue.types.length > 0, 'aucun type proposé');
  });
  await p.quand('j\'ouvre « Mon entreprise »', async () => {
    await page.goto(`${BASE}/app/entreprise/`, { waitUntil: 'networkidle' });
    await page.locator('#identifiants[data-etat="saisie"]').waitFor();
  });
  await p.alors('les types d\'identifiants du profil me sont proposés, sous leurs noms, avec leur caractère obligatoire', async () => {
    const libelles = await page.locator('#identifiants label[for^="identifiant-"]').allInnerTexts();
    exiger(JSON.stringify(libelles) === JSON.stringify(vue.types.map((t) => t.nom)), `types : ${libelles.join(' | ')}`);
    exiger((await page.locator('#identifiants-references').count()) === (vue.references_demandees ? 1 : 0), 'zone des références bancaires');
  });
  await page.locator('#identifiants').scrollIntoViewIfNeeded();
  await p.golden(page, 'identifiants');
  const premier = vue.types[0];
  await p.quand('je saisis un identifiant et j\'enregistre', async () => {
    await page.fill(`#identifiant-${premier.id}`, '123 456');
    if (vue.references_demandees) await page.fill('#identifiants-references', 'Banque d\'essai, compte 42');
    await page.click('#identifiants-enregistrer');
    await page.locator('#identifiants-information').waitFor();
  });
  await p.alors('il est enregistré une fois, et relu tel quel', async () => {
    await page.reload({ waitUntil: 'networkidle' });
    await page.locator('#identifiants[data-etat="saisie"]').waitFor();
    exiger((await page.locator(`#identifiant-${premier.id}`).inputValue()) === '123 456', 'identifiant non relu');
    exiger((await page.locator('#identifiants').getAttribute('data-version')) === '2', 'version des identifiants');
  });
  if (MODE === 'e2e') {
    await p.quand('j\'envoie au service un type hors du profil, ou un champ inconnu', async () => {
      exiger((await ecrire(principal, '/api/v1/entreprise/identifiants', { version: 2, identifiants: [{ type: 'type_hors_du_profil', valeur: '1' }] })) === 400, 'type hors du profil');
      exiger((await ecrire(principal, '/api/v1/entreprise/identifiants', { version: 2, identifiants: [], taux: '19' })) === 400, 'champ inconnu');
    });
    await p.alors('il refuse, et rien ne change', async () => {
      const r = await (await principal.request.get(`${BASE}/api/v1/entreprise/identifiants`)).json();
      exiger(r.version === 2 && r.identifiants.length === 1, `en ligne : ${JSON.stringify(r)}`);
    });
    await p.quand('un autre compte lit les identifiants', async () => {
      await connecter(await ctxB.newPage(), B);
      const r = await ctxB.request.get(`${BASE}/api/v1/entreprise/identifiants`);
      exiger(r.status() === 404 && !(await r.text()).includes('123 456'), `identifiants d'un autre : ${r.status()}`);
    });
    await p.alors('il ne voit pas les miens', async () => {
      exiger((await texte(page, `label[for="identifiant-${premier.id}"]`)) === premier.nom, 'mon écran a changé');
    });
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
