// Les clients (stories 3.1 à 3.3) : FC-1, étape « ajouter un client » (création, double appui), puis
// FC-2, « retrouver un client » (liste, fiche, fiche inconnue) et sa variante « corriger une fiche »
// (modification, refus à deux onglets, saisie abandonnée). Joué sur deux comptes neufs du jeu
// d'essai (C et D), tirés par parcours-suite.sh : D tente l'adresse d'une fiche de C. Mêmes trois
// angles que le banc : e2e, visuel, film.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, texte, lireSession } from './banc.mjs';

const C = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const D = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const PIEGE = '<img src=x onerror=alert(1)>';

const p = parcours('clients', 'Mes clients (FC-1 et FC-2) : ajouter un client, le retrouver, ouvrir sa fiche, la corriger (360 px)');
exiger(C && D && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const ctxD = await navigateur.newContext(OPTIONS);
let alertes = 0;
page.on('dialog', async (d) => { alertes++; await d.dismiss(); });
const lignes = (pg) => pg.locator('#clients .ligne-fiche');
try {
  await p.etantDonne('que je suis connecté, sans aucun client', async () => {
    await page.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
    await page.fill('#adresse', C);
    await page.fill('#mot-de-passe', MDP);
    await Promise.all([page.waitForURL(`${BASE}/app/`), page.click('#se-connecter')]);
  });
  await p.quand('j\'ouvre « Clients »', async () => {
    await Promise.all([page.waitForURL('**/app/clients/'), page.click('nav.barre-basse a[data-cle="clients"]')]);
    await page.locator('#aucun-client').waitFor();
  });
  await p.alors('un message m\'invite à ajouter mon premier client', async () => {
    exiger((await texte(page, '#aucun-client')).startsWith('Vous n\'avez encore aucun client'), 'invitation absente');
  });
  await p.golden(page, 'clients-vide');
  await p.quand('je choisis « ajouter un client »', async () => {
    await Promise.all([page.waitForURL('**/app/clients/nouveau/'), page.click('#ajouter')]);
    await page.locator('#nom').waitFor();
  });
  await p.golden(page, 'nouveau-client');
  await p.quand('j\'enregistre sans nom', async () => {
    await page.click('#enregistrer');
    await page.locator('#erreur').waitFor();
  });
  await p.alors('rien n\'est créé, et je suis prévenu que le nom est obligatoire', async () => {
    exiger((await texte(page, '#erreur')) === 'Le nom est obligatoire.', 'message absent');
    exiger(page.url().endsWith('/app/clients/nouveau/'), 'l\'écran a quitté le formulaire');
  });
  await p.golden(page, 'nouveau-client-erreur');
  if (MODE === 'e2e') {
    await p.quand('le nom n\'est fait que d\'espaces, et l\'adresse électronique est mal formée', async () => {
      await page.fill('#nom', '   ');
      await page.click('#enregistrer');
      await attendre(async () => (await texte(page, '#erreur')) === 'Le nom est obligatoire.', 'nom d\'espaces accepté');
      await page.fill('#nom', 'Awa');
      await page.fill('#adresse-electronique', 'pas une adresse');
      await page.click('#enregistrer');
      await attendre(async () => (await texte(page, '#erreur')).includes('n\'est pas valide'), 'refus du service non dit');
      await page.fill('#adresse-electronique', '');
    });
  }
  await p.quand('j\'enregistre un client entreprise, avec son nom et son téléphone, en appuyant deux fois', async () => {
    await page.fill('#nom', 'Atelier du Fleuve');
    await page.check('input[name="type"][value="entreprise"]');
    await page.fill('#telephone', '00 11 22 33');
    await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.dblclick('#enregistrer')]);
    await page.locator('#nom-du-client').waitFor();
  });
  await p.alors('sa fiche existe et je la vois', async () => {
    exiger((await texte(page, '#nom-du-client')) === 'Atelier du Fleuve', 'nom absent');
    exiger((await texte(page, '#fiche-type')) === 'Entreprise', 'type absent');
    exiger((await texte(page, '#fiche-telephone')) === '00 11 22 33', 'téléphone absent');
  });
  await p.quand('j\'ajoute un second client, particulier, avec son seul nom', async () => {
    await page.goto(`${BASE}/app/clients/nouveau/`, { waitUntil: 'networkidle' });
    await page.fill('#nom', 'Awa Diallo');
    await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.click('#enregistrer')]);
    await page.locator('#nom-du-client').waitFor();
  });
  if (MODE === 'e2e') {
    await p.quand('un nom porte un texte piégé, et un autre est très long', async () => {
      for (const nom of [PIEGE, `Établissements ${'très '.repeat(17)}longs`.slice(0, 100)]) {
        await page.goto(`${BASE}/app/clients/nouveau/`, { waitUntil: 'networkidle' });
        await page.fill('#nom', nom);
        await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.click('#enregistrer')]);
        await page.locator('#nom-du-client').waitFor();
      }
      exiger((await page.locator('img').count()) === 0, 'une image a été insérée');
    });
  }
  await p.quand('j\'ouvre la liste de mes clients', async () => {
    await page.goto(`${BASE}/app/clients/`, { waitUntil: 'networkidle' });
    await lignes(page).first().waitFor();
  });
  await p.alors('je les vois tous, une seule fois chacun, rangés par nom, avec leur type et leur téléphone', async () => {
    const noms = await page.locator('#clients .nom-fiche').allInnerTexts();
    const attendus = MODE === 'e2e' ? 4 : 2;
    exiger(noms.length === attendus, `${noms.length} lignes au lieu de ${attendus} (double appui : une seule fiche)`);
    exiger(noms.filter((n) => n === 'Atelier du Fleuve').length === 1, 'fiche en double');
    exiger(noms.indexOf('Atelier du Fleuve') < noms.indexOf('Awa Diallo'), `ordre : ${noms.join(', ')}`);
    exiger((await page.locator('#clients .detail-fiche').allInnerTexts()).includes('Entreprise · 00 11 22 33'), 'type et téléphone absents');
    if (MODE === 'e2e') {
      exiger(noms.includes(PIEGE), 'le texte piégé n\'est pas montré tel quel');
      exiger(alertes === 0 && (await page.locator('#clients img').count()) === 0, 'le texte piégé a eu un effet');
    }
  });
  await p.golden(page, 'clients');
  await p.quand('j\'ouvre un client', async () => {
    await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), lignes(page).filter({ hasText: 'Atelier du Fleuve' }).click()]);
    await page.locator('#nom-du-client').waitFor();
  });
  let adresseFiche = '';
  await p.alors('je vois toute sa fiche', async () => {
    adresseFiche = page.url();
    exiger((await texte(page, '#fiche-telephone')) === '00 11 22 33', 'téléphone absent');
    exiger((await texte(page, '#fiche-notes')) === 'Non renseigné', 'champ vide mal dit');
  });
  await p.golden(page, 'fiche-client');
  if (MODE === 'e2e') {
    let reponseInconnue = '';
    await p.quand('j\'ouvre une fiche qui n\'existe pas', async () => {
      await page.goto(`${BASE}/app/clients/fiche/?id=00000000-0000-4000-8000-000000000000`, { waitUntil: 'networkidle' });
      await page.locator('#introuvable').waitFor();
      reponseInconnue = await texte(page, '#introuvable');
    });
    await p.alors('un message clair le dit, sans erreur brute', async () => {
      exiger(reponseInconnue.startsWith('Ce client est introuvable'), `message : ${reponseInconnue}`);
    });
    await p.quand('un autre compte ouvre l\'adresse de ma fiche', async () => {
      const r = await ctxD.request.post(`${BASE}/api/v1/session`, { data: { adresse: D, mot_de_passe: MDP } });
      exiger(r.status() === 200, `connexion de D ${r.status()}`);
      const pd = await ctxD.newPage();
      await pd.goto(adresseFiche, { waitUntil: 'networkidle' });
      await pd.locator('#introuvable').waitFor();
      exiger((await texte(pd, '#introuvable')) === reponseInconnue, 'la fiche d\'un autre ne répond pas comme une fiche absente');
      exiger(!(await pd.content()).includes('00 11 22 33'), 'une donnée de la fiche se montre');
      await pd.goto(`${BASE}/app/clients/`, { waitUntil: 'networkidle' });
      await pd.locator('#aucun-client').waitFor();
      await pd.close();
    });
    await p.alors('il la trouve introuvable, exactement comme une fiche absente, et sa liste est vide', async () => {});
    await page.goto(adresseFiche, { waitUntil: 'networkidle' });
    await page.locator('#nom-du-client').waitFor();
  }
  await p.quand('je choisis « modifier la fiche »', async () => {
    await Promise.all([page.waitForURL('**/app/clients/modifier/?id=*'), page.click('#modifier')]);
    await attendre(async () => (await page.locator('#nom').inputValue()) === 'Atelier du Fleuve', 'fiche non chargée dans le formulaire');
  });
  await p.golden(page, 'modifier-client');
  if (MODE === 'e2e') {
    await p.quand('j\'efface le nom et j\'enregistre', async () => {
      await page.fill('#nom', '');
      await page.click('#enregistrer');
      await page.locator('#erreur').waitFor();
      exiger((await texte(page, '#erreur')) === 'Le nom est obligatoire.', 'refus non dit');
      await page.fill('#nom', 'Atelier du Fleuve');
    });
  }
  await p.quand('je change le téléphone et j\'enregistre', async () => {
    await page.fill('#telephone', '44 55 66 77');
    await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.click('#enregistrer')]);
    await page.locator('#nom-du-client').waitFor();
  });
  await p.alors('la fiche montre le nouveau téléphone', async () => {
    await attendre(async () => (await texte(page, '#fiche-telephone')) === '44 55 66 77', 'nouveau téléphone absent');
  });
  if (MODE === 'e2e') {
    await p.quand('je commence une saisie, puis l\'abandonne', async () => {
      await Promise.all([page.waitForURL('**/app/clients/modifier/?id=*'), page.click('#modifier')]);
      await attendre(async () => (await page.locator('#telephone').inputValue()) === '44 55 66 77', 'fiche non chargée');
      await page.fill('#telephone', 'abandonné');
      await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.click('#abandonner')]);
      await page.locator('#nom-du-client').waitFor();
      exiger((await texte(page, '#fiche-telephone')) === '44 55 66 77', 'une saisie abandonnée a changé la fiche');
    });
    const onglet = await principal.newPage();
    await p.quand('la même fiche est ouverte dans deux onglets, et j\'enregistre sur le premier', async () => {
      await page.click('#modifier');
      await page.waitForURL('**/app/clients/modifier/?id=*');
      await attendre(async () => (await page.locator('#nom').inputValue()) === 'Atelier du Fleuve', 'fiche non chargée');
      await onglet.goto(page.url(), { waitUntil: 'networkidle' });
      await attendre(async () => (await onglet.locator('#nom').inputValue()) === 'Atelier du Fleuve', 'fiche non chargée (second onglet)');
      await onglet.fill('#telephone', '88 88 88 88');
      await Promise.all([onglet.waitForURL('**/app/clients/fiche/?id=*'), onglet.click('#enregistrer')]);
    });
    await p.quand('j\'enregistre ensuite sur le second', async () => {
      await page.fill('#telephone', '99 99 99 99');
      await page.fill('#notes', 'Ma saisie du second onglet');
      await page.click('#enregistrer');
      await page.locator('#conflit').waitFor();
    });
    await p.alors('le service refuse, rien n\'est écrasé, je suis prévenu et ma saisie n\'est pas perdue', async () => {
      exiger((await page.locator('#telephone').inputValue()) === '99 99 99 99', 'saisie perdue');
      exiger((await page.locator('#notes').inputValue()) === 'Ma saisie du second onglet', 'saisie perdue (notes)');
      exiger((await texte(page, '#conflit')).includes('88 88 88 88'), 'la fiche en ligne n\'est pas montrée');
      await onglet.reload({ waitUntil: 'networkidle' });
      await onglet.locator('#nom-du-client').waitFor();
      exiger((await texte(onglet, '#fiche-telephone')) === '88 88 88 88', 'la fiche en ligne a été écrasée');
    });
    await onglet.close();
    await p.alors('ma session tient du début à la fin', async () => {
      exiger((await lireSession(page)) === 200, 'session tombée');
    });
  }
} finally {
  await principal.close();
  await ctxD.close();
  await navigateur.close();
}
process.exit(p.finir());
