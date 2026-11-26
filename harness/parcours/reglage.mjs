// Choisir son pays et son régime, faire ses déclarations (story 2.2) : première étape de FC-6, et FC-1
// étendu. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucun
// nom de pays ni de régime n'est écrit ici : le parcours lit les profils offerts par le service et
// choisit le premier, comme le ferait le professionnel. Mêmes trois angles que le banc : e2e, visuel
// (goldens du bloc « pays et régime », vide et rempli), film.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('pays-et-regime', 'Mon pays et mon régime (FC-6, FC-1) : choisis parmi les profils livrés, sous leurs noms ; rien d\'autre à saisir (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const bloc = (etat) => page.locator(`#pays-et-regime[data-etat="${etat}"]`);
let profils = [];
try {
  await p.etantDonne('un compte neuf, connecté', async () => {
    await connecter(page, A);
    await page.locator('#accueil[data-etat="neuf"]').waitFor();
    const r = await principal.request.get(`${BASE}/api/v1/profils`);
    exiger(r.status() === 200, `profils ${r.status()}`);
    profils = (await r.json()).profils;
    exiger(profils.length > 0, 'aucun profil offert');
  });
  await p.alors('le guide de l\'accueil propose aussi « choisir mon pays et mon régime »', async () => {
    exiger((await texte(page, '#guide-pays')) === 'Choisir mon pays et mon régime', 'guide absent');
  });
  await p.quand('je le choisis, sans avoir encore décrit mon entreprise', async () => {
    await Promise.all([page.waitForURL('**/app/entreprise/**'), page.click('#guide-pays')]);
    await bloc('sans-entreprise').waitFor();
  });
  await p.alors('l\'écran me dit d\'enregistrer d\'abord l\'identité de mon entreprise', async () => {
    exiger((await texte(page, '#reglage-sans-entreprise')).startsWith('Enregistrez d\'abord'), 'consigne absente');
  });
  await p.quand('j\'enregistre le nom de mon entreprise, puis choisis mon pays et mon régime', async () => {
    await page.locator('#entreprise[data-pret]').waitFor();
    await page.fill('#nom', 'Atelier du réglage');
    await page.click('#enregistrer');
    await page.locator('#information').waitFor();
    await page.click('#reglage-relire');
    await bloc('saisie').waitFor();
  });
  await p.alors('seuls les profils livrés me sont proposés', async () => {
    const options = await page.locator('#reglage-pays option').allInnerTexts();
    exiger(JSON.stringify(options.slice(1)) === JSON.stringify(profils.map((x) => x.nom)), `pays : ${options.join(' | ')}`);
    exiger((await page.locator('#reglage-regime').count()) === 0, 'un régime est proposé avant le pays');
  });
  await page.locator('#pays-et-regime').scrollIntoViewIfNeeded();
  await p.golden(page, 'pays-et-regime-vide');
  const profil = () => profils[0];
  await p.quand('je choisis mon pays', async () => {
    await page.selectOption('#reglage-pays', profil().code);
    await page.locator('#reglage-regime').waitFor();
  });
  await p.alors('seuls les régimes de ce pays sont proposés, sous leurs noms d\'affichage, puis ses déclarations', async () => {
    const regimes = (await page.locator('#reglage-regime option').allInnerTexts()).slice(1);
    exiger(regimes.length === profil().regimes.length, `régimes : ${regimes.join(' | ')}`);
    exiger(regimes.every((n, i) => n.startsWith(profil().regimes[i].nom)), 'noms d\'affichage');
    exiger((await page.locator('#reglage-declarations input').count()) === profil().declarations.length, 'déclarations');
  });
  await p.quand('je choisis mon régime, je fais mes déclarations et j\'enregistre', async () => {
    await page.selectOption('#reglage-regime', profil().regimes[0].id);
    for (const c of await page.locator('#reglage-declarations input').all()) await c.check();
    await page.locator('#pays-et-regime').scrollIntoViewIfNeeded();
  });
  await p.golden(page, 'pays-et-regime-rempli');
  await p.quand('j\'enregistre', async () => {
    await page.click('#reglage-enregistrer');
    await page.locator('#reglage-information').waitFor();
  });
  await p.alors('mon choix est enregistré, et relu tel quel', async () => {
    await page.reload({ waitUntil: 'networkidle' });
    await bloc('saisie').waitFor();
    exiger((await page.locator('#reglage-pays').inputValue()) === profil().code, 'pays non relu');
    exiger((await page.locator('#reglage-regime').inputValue()) === profil().regimes[0].id, 'régime non relu');
    exiger((await page.locator('#pays-et-regime').getAttribute('data-version')) === '2', 'version du réglage');
  });
  if (MODE === 'e2e') {
    await p.quand('je change de régime avant tout document', async () => {
      const dernier = profil().regimes[profil().regimes.length - 1].id;
      await page.selectOption('#reglage-regime', dernier);
      await page.click('#reglage-enregistrer');
      await page.locator('#reglage-information').waitFor();
      await page.reload({ waitUntil: 'networkidle' });
      await bloc('saisie').waitFor();
      exiger((await page.locator('#reglage-regime').inputValue()) === dernier, 'le nouveau régime ne vaut pas');
    });
    await p.alors('le nouveau régime vaut, et l\'identité de mon entreprise n\'a pas changé', async () => {
      exiger((await page.locator('#nom').inputValue()) === 'Atelier du réglage', 'identité changée');
    });
    await p.quand('j\'envoie au service un taux, une monnaie, ou un régime hors du profil', async () => {
      const envoyer = async (data) => {
        const r = await principal.request.put(`${BASE}/api/v1/entreprise/pays-et-regime`, { headers: { 'X-DF-CSRF': await csrf(principal) }, data });
        return [r.status(), (await r.json()).code];
      };
      const base = { version: 3, pays: profil().code, regime: profil().regimes[0].id, declarations: [] };
      for (const intrus of [{ taux: '19' }, { monnaie: 'ZZZ' }, { mention: 'texte' }]) {
        const [s, c] = await envoyer({ ...base, ...intrus });
        exiger(s === 400 && c === 'validation_champ_inconnu', `champ ${Object.keys(intrus)[0]} : ${s} ${c}`);
      }
      const [s] = await envoyer({ ...base, regime: 'regime_hors_du_profil' });
      exiger(s === 400, `régime hors du profil : ${s}`);
      const [s2] = await envoyer({ ...base, declarations: ['declaration_hors_du_profil'] });
      exiger(s2 === 400, `déclaration hors du profil : ${s2}`);
    });
    await p.alors('le service refuse tout cela, et rien ne change', async () => {
      await page.reload({ waitUntil: 'networkidle' });
      await bloc('saisie').waitFor();
      exiger((await page.locator('#pays-et-regime').getAttribute('data-version')) === '3', 'une écriture refusée a changé le réglage');
    });
    await p.quand('un autre compte lit les réglages', async () => {
      await connecter(await ctxB.newPage(), B);
      const r = await ctxB.request.get(`${BASE}/api/v1/entreprise/pays-et-regime`);
      exiger(r.status() === 404, `réglage d'un autre : ${r.status()}`);
    });
    await p.alors('il ne voit que les siens (aucun : son entreprise n\'est pas décrite)', async () => {});
  }
  await p.quand('je reviens à l\'accueil', async () => {
    await Promise.all([page.waitForURL(`${BASE}/app/`), page.click('nav.barre-basse a[data-cle="accueil"]')]);
    await page.locator('#accueil[data-etat]').waitFor();
    await attendre(async () => (await page.locator('#accueil').getAttribute('data-etat')) !== 'chargement', 'accueil non chargé');
  });
  await p.alors('le guide ne propose plus de choisir mon pays ni de décrire mon entreprise', async () => {
    exiger((await page.locator('#guide-pays').count()) === 0 && (await page.locator('#guide-entreprise').count()) === 0, 'guide inchangé');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
