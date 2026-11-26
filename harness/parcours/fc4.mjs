// FC-4, « cloisonnement » (story 1.4) : deux professionnels, A et B, chacun dans son navigateur. B
// connaît les adresses des fiches de A et tente de les ouvrir, de les modifier, puis de les modifier
// par le service directement : chaque fois, la réponse est celle d'une fiche qui n'existe pas, et la
// fiche de A est intacte. Joué sur deux comptes neufs du jeu d'essai (E et F), tirés par
// parcours-suite.sh. Mêmes trois angles que le banc : e2e, visuel (la fiche d'un autre vue par B),
// film. Aucun écran nouveau : la page « introuvable » des clients existe depuis 3.2.
import { BASE, MODE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_E ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_F ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const INCONNU = '00000000-0000-4000-8000-000000000000';

const p = parcours('cloisonnement', 'Cloisonnement (FC-4) : un autre compte tente de lire et de modifier mes clients, et n\'y arrive pas (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_E, _F, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const ctxA = await navigateur.newContext(OPTIONS);
const pageA = await ctxA.newPage();
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
// Une fiche créée par le service, au nom d'un compte (identifiant tiré ici, comme le fait l'écran).
const creer = async (ctx, nom) => {
  const id = crypto.randomUUID();
  const r = await ctx.request.post(`${BASE}/api/v1/clients`, {
    headers: { 'X-DF-CSRF': await csrf(ctx) },
    data: { id, nom, type: 'entreprise', telephone: '00 11 22 33' },
  });
  exiger(r.status() === 201, `création ${r.status()}`);
  return id;
};
let ficheA = '';
try {
  await p.etantDonne('deux professionnels, A et B, chacun connecté dans son navigateur', async () => {
    await connecter(pageA, A);
    await connecter(page, B);
  });
  await p.etantDonne('que A et B ont chacun un client du même nom, et A un client à lui', async () => {
    ficheA = await creer(ctxA, 'Atelier partagé');
    await creer(ctxA, 'Client de A seulement');
    await creer(principal, 'Atelier partagé');
  });
  await p.quand('B ouvre la liste de ses clients', async () => {
    await page.goto(`${BASE}/app/clients/`, { waitUntil: 'networkidle' });
    await page.locator('#clients .ligne-fiche').first().waitFor();
  });
  await p.alors('il n\'y voit que le sien, rien de A', async () => {
    const noms = await page.locator('#clients .nom-fiche').allInnerTexts();
    exiger(noms.length === 1 && noms[0] === 'Atelier partagé', `liste de B : ${noms.join(', ')}`);
  });
  let absente = '';
  await p.quand('B ouvre l\'adresse d\'une fiche qui n\'existe pas, puis celle d\'une fiche de A', async () => {
    await page.goto(`${BASE}/app/clients/fiche/?id=${INCONNU}`, { waitUntil: 'networkidle' });
    await page.locator('#introuvable').waitFor();
    absente = await texte(page, '#introuvable');
    await page.goto(`${BASE}/app/clients/fiche/?id=${ficheA}`, { waitUntil: 'networkidle' });
    await page.locator('#introuvable').waitFor();
  });
  await p.alors('la fiche de A répond exactement comme une fiche absente, sans rien en montrer', async () => {
    exiger((await texte(page, '#introuvable')) === absente, 'la fiche d\'un autre ne répond pas comme une fiche absente');
    const contenu = await page.content();
    exiger(!contenu.includes('Atelier partagé') && !contenu.includes('00 11 22 33'), 'une donnée de A se montre');
  });
  await p.golden(page, 'fiche-d-un-autre');
  await p.quand('B ouvre l\'écran « modifier » sur la fiche de A', async () => {
    await page.goto(`${BASE}/app/clients/modifier/?id=${ficheA}`, { waitUntil: 'networkidle' });
    await page.locator('#introuvable').waitFor();
  });
  await p.alors('rien ne se charge : la fiche est introuvable', async () => {
    exiger(!(await page.content()).includes('Atelier partagé'), 'la fiche de A se charge chez B');
  });
  if (MODE === 'e2e') {
    await p.quand('B envoie au service une modification et une lecture de la fiche de A, avec un champ « propriétaire »', async () => {
      const jeton = await csrf(principal);
      const modif = { version: 1, nom: 'Pris par B', type: 'particulier' };
      const surA = await principal.request.put(`${BASE}/api/v1/clients/${ficheA}`, { headers: { 'X-DF-CSRF': jeton }, data: modif });
      const surAbsente = await principal.request.put(`${BASE}/api/v1/clients/${INCONNU}`, { headers: { 'X-DF-CSRF': jeton }, data: modif });
      exiger(surA.status() === 404 && surAbsente.status() === 404, `modification : ${surA.status()} et ${surAbsente.status()}`);
      exiger((await surA.text()) === (await surAbsente.text()), 'le corps diffère d\'une fiche absente');
      const lu = await principal.request.get(`${BASE}/api/v1/clients/${ficheA}`);
      const luAbsente = await principal.request.get(`${BASE}/api/v1/clients/${INCONNU}`);
      exiger(lu.status() === 404 && (await lu.text()) === (await luAbsente.text()), 'lecture : pas la réponse d\'une fiche absente');
      const proprietaire = await principal.request.put(`${BASE}/api/v1/clients/${ficheA}`, {
        headers: { 'X-DF-CSRF': jeton }, data: { ...modif, proprietaire: INCONNU },
      });
      exiger(proprietaire.status() === 400, `champ « propriétaire » : ${proprietaire.status()}`);
    });
  }
  await p.alors('la fiche de A est intacte, et A la voit toujours', async () => {
    await pageA.goto(`${BASE}/app/clients/fiche/?id=${ficheA}`, { waitUntil: 'networkidle' });
    await pageA.locator('#nom-du-client').waitFor();
    exiger((await texte(pageA, '#nom-du-client')) === 'Atelier partagé', 'la fiche de A a changé');
    exiger((await texte(pageA, '#fiche-telephone')) === '00 11 22 33', 'le téléphone de A a changé');
  });
} finally {
  await ctxA.close();
  await principal.close();
  await navigateur.close();
}
process.exit(p.finir());
