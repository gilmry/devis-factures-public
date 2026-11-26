// Créer un client depuis le brouillon de devis (story 3.6, FR-026) : FC-2, étape « nouveau client
// depuis le brouillon ». Le panneau s'ouvre dans la page du brouillon ; la saisie du brouillon reste ;
// la fiche créée est rattachée au brouillon, en une écriture. Joué sur deux comptes neufs du jeu
// d'essai (passés en C et D). Mêmes trois angles que le banc : e2e (création, abandon, 409, réseau
// coupé), visuel (le panneau ouvert à 360 px), film.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const PIEGE = '<img src=x onerror=alert(1)>';

const p = parcours('nouveau-client-depuis-devis', 'Créer un client sans quitter le devis (FC-2) : le panneau, la fiche créée et rattachée, la saisie du devis gardée (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const autre = await p.pageEnPlus(principal);
const ctxB = await navigateur.newContext(OPTIONS);
let alertes = 0;
page.on('dialog', async (d) => { alertes++; await d.dismiss(); });
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const nombreDeClients = async (ctx = principal) => (await (await ctx.request.get(`${BASE}/api/v1/clients`)).json()).clients.length;
const nouveauDevis = async () => {
  await page.goto(`${BASE}/app/devis/nouveau/`, { waitUntil: 'networkidle' });
  await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
};
const saisirLeDevis = async () => {
  await page.click('#ajouter-ligne');
  await page.locator('.ligne-devis').nth(0).locator('.designation').fill('Pose de carrelage');
  await page.locator('.ligne-devis').nth(0).locator('.quantite').fill('12,5');
  await page.fill('#notes', 'Accès par la cour.');
};
try {
  await p.etantDonne('que je prépare un devis et que j\'ai déjà un client, Awa', async () => {
    await connecter(page, A);
    const r = await principal.request.post(`${BASE}/api/v1/clients`, { headers: { 'X-DF-CSRF': await csrf(principal) }, data: { id: crypto.randomUUID(), nom: 'Awa', type: 'particulier' } });
    exiger(r.status() === 201, `client ${r.status()}`);
    await nouveauDevis();
    await saisirLeDevis();
  });
  await p.quand('je choisis « nouveau client »', async () => {
    await page.click('#nouveau-client-brouillon');
    await page.locator('#panneau-client').waitFor();
  });
  await p.alors('un panneau s\'ouvre, dans la même page', async () => {
    exiger(page.url().endsWith('/app/devis/nouveau/'), 'la page a changé');
  });
  await p.golden(page, 'panneau-nouveau-client');
  if (MODE === 'e2e') {
    await p.quand('j\'enregistre une fiche sans nom, puis avec une adresse mal formée', async () => {
      await page.click('#panneau-enregistrer');
      await page.locator('#panneau-erreur').waitFor();
      exiger((await texte(page, '#panneau-erreur')) === 'Le nom est obligatoire.', 'refus du nom non dit');
      await page.fill('#panneau-nom', 'Bintou');
      await page.fill('#panneau-adresse-electronique', 'pas une adresse');
      await page.click('#panneau-enregistrer');
      await attendre(async () => (await texte(page, '#panneau-erreur')).includes('n\'est pas valide'), 'refus de l\'adresse non dit');
    });
    await p.alors('rien n\'est créé, et je suis prévenu', async () => {
      exiger((await nombreDeClients()) === 1, 'une fiche a été créée');
    });
    await p.quand('j\'abandonne la création', async () => {
      await page.click('#panneau-abandonner');
      await attendre(async () => (await page.locator('#panneau-client').count()) === 0, 'le panneau reste ouvert');
    });
    await p.alors('le devis est tel que je l\'ai laissé', async () => {
      exiger((await page.locator('.ligne-devis .designation').inputValue()) === 'Pose de carrelage', 'saisie du devis perdue');
      exiger((await page.locator('#notes').inputValue()) === 'Accès par la cour.', 'notes perdues');
      exiger((await nombreDeClients()) === 1, 'une fiche a été créée');
    });
    await p.quand('le réseau est coupé au moment d\'enregistrer la fiche', async () => {
      await page.click('#nouveau-client-brouillon');
      await page.fill('#panneau-nom', PIEGE);
      await principal.setOffline(true);
      await page.click('#panneau-enregistrer');
      await page.locator('#panneau-erreur').waitFor();
      await principal.setOffline(false);
    });
    await p.alors('rien n\'est perdu à l\'écran ; je reprends, et une seule fiche est créée', async () => {
      exiger((await page.locator('#panneau-nom').inputValue()) === PIEGE, 'saisie du panneau perdue');
      await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#panneau-enregistrer')]);
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
      exiger((await nombreDeClients()) === 2, `${await nombreDeClients()} fiches`);
      exiger(alertes === 0 && (await page.locator('img').count()) === 0, 'le texte piégé a eu un effet');
      exiger((await texte(page, '#devis-client')) === PIEGE, 'le brouillon n\'est pas rattaché');
    });
    await nouveauDevis();
    await saisirLeDevis();
    await page.click('#nouveau-client-brouillon');
  }
  await p.quand('je remplis la fiche de Bintou et l\'enregistre, en appuyant deux fois', async () => {
    await page.fill('#panneau-nom', 'Bintou');
    await page.fill('#panneau-adresse-electronique', '');
    await page.check('input[name="panneau-type"][value="entreprise"]');
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.dblclick('#panneau-enregistrer')]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.alors('la fiche est créée, le brouillon lui est rattaché, et ma saisie du devis n\'est pas perdue', async () => {
    exiger((await texte(page, '#devis-client')) === 'Bintou', `client : ${await texte(page, '#devis-client')}`);
    exiger((await page.locator('#devis-lignes .designation-lue').allInnerTexts()).join() === 'Pose de carrelage', 'lignes perdues');
    exiger((await texte(page, '#devis-notes')) === 'Accès par la cour.', 'notes perdues');
    const bintous = (await (await principal.request.get(`${BASE}/api/v1/clients?texte=bintou`)).json()).clients;
    exiger(bintous.length === 1, `double appui : ${bintous.length} fiches`);
  });
  if (MODE === 'e2e') {
    await p.quand('je cherche un client qui n\'existe pas, depuis un brouillon « à rattacher », et choisis de le créer', async () => {
      const id = crypto.randomUUID();
      const r = await principal.request.post(`${BASE}/api/v1/devis`, { headers: { 'X-DF-CSRF': await csrf(principal) }, data: { id, lignes: [{ designation: 'Préparé sans réseau', quantite: '1' }] } });
      exiger(r.status() === 201, `brouillon ${r.status()}`);
      await page.goto(`${BASE}/app/devis/modifier/?id=${id}`, { waitUntil: 'networkidle' });
      await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      await page.fill('#recherche-client', 'Awa');
      await attendre(async () => (await page.locator('#client option').count()) === 2, 'recherche sans réponse');
      await page.fill('#recherche-client', 'Bintou Diallo');
      await page.locator('#recherche-aucun').waitFor();
      await page.click('#creer-client-recherche');
      await page.locator('#panneau-client').waitFor();
    });
    await p.alors('le panneau s\'ouvre avec le nom tapé', async () => {
      exiger((await page.locator('#panneau-nom').inputValue()) === 'Bintou Diallo', 'nom non repris');
    });
    await p.quand('ce brouillon est modifié ailleurs pendant que je crée le client', async () => {
      await autre.goto(page.url(), { waitUntil: 'networkidle' });
      await autre.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      await autre.fill('#notes', 'Modifié ailleurs');
      await Promise.all([autre.waitForURL('**/app/devis/fiche/?id=*'), autre.click('#enregistrer')]);
      await page.click('#panneau-enregistrer');
      await page.locator('#deux-versions').waitFor();
    });
    await p.alors('le choix entre deux versions s\'ouvre, et la fiche reste créée', async () => {
      exiger((await texte(page, '#ma-version')).includes('Bintou Diallo'), 'ma version sans le client');
      const n = (await (await principal.request.get(`${BASE}/api/v1/clients?texte=bintou diallo`)).json()).clients.length;
      exiger(n === 1, `fiche : ${n}`);
      await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#garder-la-mienne')]);
      exiger((await texte(page, '#devis-client')) === 'Bintou Diallo', 'brouillon non rattaché');
    });
    await p.quand('je crée un client du même nom qu\'un client existant', async () => {
      await nouveauDevis();
      await page.click('#nouveau-client-brouillon');
      await page.fill('#panneau-nom', 'Awa');
      await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#panneau-enregistrer')]);
    });
    await p.alors('deux fiches existent, et un autre compte n\'en voit aucune', async () => {
      const awas = (await (await principal.request.get(`${BASE}/api/v1/clients?texte=awa`)).json()).clients.length;
      exiger(awas === 2, `${awas} fiches Awa`);
      await connecter(await ctxB.newPage(), B);
      exiger((await nombreDeClients(ctxB)) === 0, 'un autre compte voit mes fiches');
    });
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
