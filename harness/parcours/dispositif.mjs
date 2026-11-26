// Le service et votre pays (story 6.10, FR-072, part « avertissement ») : l'état du dispositif
// d'émission du pays de l'entreprise et l'avertissement montré avant chaque facture. Joué sur deux
// comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucun nom de pays ni texte
// d'avertissement ici : le pays est le premier profil offert par le service, le texte celui qu'il rend.
// Mêmes trois angles que le banc : e2e, visuel (page sans pays ; page « requis, non raccordé »), film.
import { BASE, MODE, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('dispositif', 'Le service et mon pays (FR-072) : l\'état du dispositif d\'émission, et l\'avertissement montré avant chaque facture (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ouvrir = async () => {
  await page.goto(`${BASE}/app/information/`, { waitUntil: 'networkidle' });
};
const ecrire = async (methode, chemin, data) => {
  const r = await principal.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(principal) }, data });
  return { statut: r.status(), corps: await r.json().catch(() => null) };
};
try {
  await p.etantDonne('un compte neuf, dont l\'entreprise est décrite, sans pays choisi', async () => {
    await connecter(page, A);
    exiger((await ecrire('PUT', '/api/v1/entreprise', { nom: 'Atelier du dispositif' })).statut === 200, 'entreprise non décrite');
  });
  await p.quand('j\'ouvre « Le service et votre pays »', ouvrir);
  await p.alors('la page me dit de choisir d\'abord mon pays', async () => {
    await page.locator('#dispositif-sans-pays').waitFor();
  });
  await p.golden(page, 'dispositif-sans-pays');

  await p.quand('je choisis le premier pays proposé, puis rouvre la page', async () => {
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    const r = await ecrire('PUT', '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: [] });
    exiger(r.statut === 200, `pays ${r.statut}`);
    await ouvrir();
  });
  await p.alors('l\'état « requis, non raccordé » et l\'avertissement du service y figurent, tels que le service les rend', async () => {
    const vue = await (await principal.request.get(`${BASE}/api/v1/entreprise/dispositif`)).json();
    exiger(vue.etat === 'requis_non_raccorde' && vue.avertissement, `dispositif : ${JSON.stringify(vue)}`);
    await page.locator('#dispositif-etat[data-etat="requis_non_raccorde"]').waitFor();
    exiger((await texte(page, '#dispositif-avertissement')) === vue.avertissement, 'avertissement différent de celui du service');
  });
  await p.golden(page, 'dispositif-requis');

  if (MODE === 'e2e') {
    await p.alors('l\'état du dispositif d\'un autre compte ne se lit pas : chacun lit le sien', async () => {
      const ctxB = await navigateur.newContext();
      try {
        const pb = await ctxB.newPage();
        await connecter(pb, B);
        const r = await ctxB.request.get(`${BASE}/api/v1/entreprise/dispositif`);
        exiger(r.status() === 404, `B lit : ${r.status()}`);
      } finally { await ctxB.close(); }
    });
    await p.alors('rien ne s\'écrit par cette route', async () => {
      const r = await ecrire('PUT', '/api/v1/entreprise/dispositif', { etat: 'raccorde' });
      exiger(r.statut === 404 || r.statut === 405, `écriture : ${r.statut}`);
    });
  }
} finally {
  await principal.close();
  await navigateur.close();
}
process.exit(p.finir());
