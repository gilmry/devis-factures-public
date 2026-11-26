// Chercher un client par son nom (story 3.5) : FC-2, étape « retrouver un client », étendue par la
// recherche, dans la liste des clients puis dans le choix du client d'un brouillon de devis. Joué sur
// deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Mêmes trois angles que
// le banc : e2e, visuel (liste filtrée, « aucun résultat », « affinez »), film.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('recherche-clients', 'Retrouver un client (FC-2) : taper une partie de son nom, avec ou sans accents, dans la liste et depuis un brouillon (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const creer = async (ctx, nom) => {
  const r = await ctx.request.post(`${BASE}/api/v1/clients`, { headers: { 'X-DF-CSRF': await csrf(ctx) }, data: { id: crypto.randomUUID(), nom, type: 'particulier' } });
  exiger(r.status() === 201, `création ${r.status()}`);
};
const noms = () => page.locator('#clients .nom-fiche').allInnerTexts();
// Taper un texte, et attendre que la liste le reflète (la recherche part après 300 ms).
const taper = async (t) => {
  await page.fill('#recherche', t);
  await attendre(async () => (await page.locator('#clients').getAttribute('data-cherche')) === t.trim() && (await page.locator('#clients').getAttribute('data-etat')) !== 'chargement', `recherche « ${t} » sans réponse`);
};
try {
  await p.etantDonne('un fichier de 55 clients, dont Élodie Dupré et deux Awa', async () => {
    await connecter(page, A);
    for (const nom of ['Élodie Dupré', 'Atelier du Fleuve', 'Awa', 'Awa']) await creer(principal, nom);
    for (let n = 0; n < 51; n++) await creer(principal, `Client ${String(n).padStart(2, '0')}`);
  });
  await p.quand('j\'ouvre la liste de mes clients et tape « dupre »', async () => {
    await Promise.all([page.waitForURL('**/app/clients/'), page.click('nav.barre-basse a[data-cle="clients"]')]);
    await page.locator('#clients[data-etat="liste"]').waitFor();
    await taper('dupre');
  });
  await p.alors('seule Élodie Dupré est montrée, accents ou non', async () => {
    exiger(JSON.stringify(await noms()) === JSON.stringify(['Élodie Dupré']), `résultat : ${(await noms()).join(' | ')}`);
  });
  await p.golden(page, 'clients-filtres');
  if (MODE === 'e2e') {
    await p.quand('j\'écris le nom avec accents, majuscules et espaces autour', async () => {
      for (const t of ['  ÉLODIE ', 'Dupré', 'lodie dup']) {
        await taper(t);
        exiger(JSON.stringify(await noms()) === JSON.stringify(['Élodie Dupré']), `« ${t} » : ${(await noms()).join(' | ')}`);
      }
    });
    await p.alors('le résultat est le même', async () => {});
    await p.quand('je cherche « awa », puis un texte qui porte % ou _', async () => {
      await taper('awa');
      exiger((await noms()).length === 2, 'deux fiches du même nom');
      await taper('%');
      exiger((await page.locator('#aucun-resultat').count()) === 1, '% pris pour un joker');
      await taper('_');
      exiger((await page.locator('#aucun-resultat').count()) === 1, '_ pris pour un joker');
    });
    await p.quand('je tape un texte plus long que le nom d\'un client', async () => {
      await page.fill('#recherche', 'x'.repeat(101));
      await page.locator('#erreur').waitFor();
      exiger((await texte(page, '#erreur')).includes('100 caractères'), 'refus non dit');
    });
    await p.alors('l\'écran dit la borne, sans tronquer', async () => {});
    await p.quand('un autre compte cherche le même nom', async () => {
      await connecter(await ctxB.newPage(), B);
      const r = await ctxB.request.get(`${BASE}/api/v1/clients?texte=dupre`);
      exiger(r.status() === 200 && (await r.json()).clients.length === 0, 'un autre compte trouve mes clients');
    });
    await p.alors('il ne trouve rien de moi', async () => {});
  }
  await p.quand('je cherche un nom qui n\'existe pas', async () => { await taper('Zakari'); });
  await p.alors('l\'écran le dit et propose de créer un client', async () => {
    exiger((await texte(page, '#aucun-resultat')) === 'Aucun client ne porte ce nom.', 'message absent');
    exiger((await page.locator('#creer-depuis-recherche').getAttribute('href')) === '/app/clients/nouveau/', 'proposition absente');
  });
  await p.golden(page, 'clients-aucun-resultat');
  await p.quand('je cherche « client », que 51 fiches portent', async () => { await taper('client'); });
  await p.alors('50 sont montrées, rangées par nom, et l\'écran dit d\'affiner', async () => {
    exiger((await noms()).length === 50, `${(await noms()).length} lignes`);
    await page.locator('#affinez').scrollIntoViewIfNeeded();
    exiger((await texte(page, '#affinez')).startsWith('Plus de 50'), '« affinez » absent');
  });
  await p.golden(page, 'clients-affinez');
  await p.quand('j\'efface le texte', async () => { await taper(''); });
  await p.alors('ce n\'est plus une recherche : tous mes clients, sans « affinez »', async () => {
    exiger((await noms()).length === 55 && (await page.locator('#affinez').count()) === 0, `${(await noms()).length} lignes`);
  });
  await p.quand('je prépare un devis et cherche son client de la même façon', async () => {
    await page.goto(`${BASE}/app/devis/nouveau/`, { waitUntil: 'networkidle' });
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    await page.fill('#recherche-client', 'DUPRE');
    await attendre(async () => (await page.locator('#client option').count()) === 2, 'le choix du client n\'est pas filtré');
    await page.selectOption('#client', { label: 'Élodie Dupré' });
    await page.click('#ajouter-ligne');
    await page.locator('.ligne-devis .designation').fill('Conseil');
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#enregistrer')]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.alors('le brouillon est pour le client trouvé', async () => {
    exiger((await texte(page, '#devis-client')) === 'Élodie Dupré', `client : ${await texte(page, '#devis-client')}`);
  });
  if (MODE === 'e2e') {
    await p.quand('dans un brouillon, la recherche ne trouve rien', async () => {
      await page.goto(`${BASE}/app/devis/nouveau/`, { waitUntil: 'networkidle' });
      await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      await page.fill('#recherche-client', 'Zakari');
      await page.locator('#recherche-aucun').waitFor();
    });
    await p.alors('l\'écran le dit et propose de créer un client', async () => {
      exiger((await page.locator('#creer-client-recherche').count()) === 1, 'proposition absente');
    });
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
