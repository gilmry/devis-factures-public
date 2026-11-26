// FC-5, « accès perdu » (story 1.3) : mot de passe oublié, lien lu dans la file des courriels,
// nouveau mot de passe, reconnexion ; puis changement depuis « Mon compte », en donnant l'actuel.
// Joué sur le compte B du jeu d'essai (A a déjà un lien « nouveau mot de passe » déposé par le jeu
// d'essai), après le parcours de FC-1 ; son lien est lu dans la file par le guetteur de
// parcours-suite.sh. Mêmes trois angles que le banc : e2e, visuel, film.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, lienDuGuetteur, texte, lireSession } from './banc.mjs';

const B = process.env.DF_PARCOURS_ADRESSE_B ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const NOUVEAU = 'le mot de passe choisi par le lien';
const DERNIER = 'le mot de passe choisi depuis mon compte';

const p = parcours('acces-perdu', 'Accès perdu (FC-5) : mot de passe oublié, le lien reçu, un nouveau mot de passe, puis le changer depuis « Mon compte » (360 px)');
exiger(B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_B, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const autreAppareil = await navigateur.newContext(OPTIONS);
try {
  await p.etantDonne('la page « se connecter », et un mot de passe oublié', async () => {
    const r = await page.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
    exiger(r.status() === 200, `page ${r.status()}`);
  });
  await p.quand('je choisis « mot de passe oublié »', async () => {
    await Promise.all([page.waitForURL('**/app/mot-de-passe-oublie/'), page.click('#lien-oubli')]);
    await page.waitForLoadState('networkidle');
    exiger(await page.locator('#adresse').isVisible(), 'champ de l\'adresse absent');
    exiger(!(await page.locator('nav.barre-basse').isVisible()), 'barre basse sur une page publique');
  });
  await p.golden(page, 'mot-de-passe-oublie');
  if (MODE === 'e2e') {
    await p.quand('j\'envoie l\'adresse vide, puis mal formée', async () => {
      await page.click('#envoyer');
      await attendre(async () => (await texte(page, '#erreur')).includes('obligatoire'), 'adresse vide : refus non dit');
      await page.fill('#adresse', 'pas une adresse');
      await page.click('#envoyer');
      await attendre(async () => (await texte(page, '#erreur')).includes('n\'est pas valide'), 'adresse mal formée : refus non dit');
    });
    await p.quand('quelqu\'un fait la même demande pour une adresse sans compte', async () => {
      const autre = await autreAppareil.newPage();
      await autre.goto(`${BASE}/app/mot-de-passe-oublie/`, { waitUntil: 'networkidle' });
      await autre.fill('#adresse', 'personne@parcours.invalid');
      await autre.click('#envoyer');
      await autre.locator('#message-parti').waitFor();
      exiger((await texte(autre, '#message-parti')) === 'Si cette adresse a un compte, un message vient de partir.', 'la réponse diffère');
      await autre.close();
    });
  }
  await p.quand('je donne l\'adresse de mon compte', async () => {
    await page.fill('#adresse', B);
    await page.click('#envoyer');
    await page.locator('#message-parti').waitFor();
  });
  await p.alors('l\'écran répond la même phrase, que l\'adresse ait un compte ou non', async () => {
    exiger((await texte(page, '#message-parti')) === 'Si cette adresse a un compte, un message vient de partir.', 'phrase attendue absente');
  });
  let lien = '';
  await p.alors('un message portant un lien à usage unique est déposé dans la file des courriels', async () => {
    lien = await lienDuGuetteur('lien-nouveau-mot-de-passe.txt');
    exiger(/^[0-9a-f]{64}$/.test(lien), 'lien mal formé');
  });
  await p.quand('j\'ouvre le lien', async () => {
    const r = await page.goto(`${BASE}/app/mot-de-passe/#${lien}`, { waitUntil: 'networkidle' });
    exiger(r.status() === 200, `page ${r.status()}`);
    await page.locator('#mot-de-passe').waitFor();
    exiger((await page.locator('#mot-de-passe').getAttribute('type')) === 'password', 'le mot de passe serait affiché');
  });
  await p.alors('le lien quitte la barre d\'adresse dès qu\'il est lu', async () => {
    exiger(!page.url().includes('#') && !page.url().includes(lien), `adresse ${page.url()}`);
  });
  await p.golden(page, 'nouveau-mot-de-passe');
  if (MODE === 'e2e') {
    await p.quand('je choisis un mot de passe trop court', async () => {
      await page.fill('#mot-de-passe', 'court');
      await page.click('#valider');
      await page.locator('#erreur').waitFor();
      exiger((await texte(page, '#erreur')).includes('au moins 12 caractères'), 'refus non dit');
    });
  }
  await p.quand('je choisis un nouveau mot de passe', async () => {
    await page.fill('#mot-de-passe', NOUVEAU);
    await page.click('#valider');
    await page.locator('#fait').waitFor();
  });
  if (MODE === 'e2e') {
    await p.quand('le même lien est rouvert', async () => {
      const autre = await autreAppareil.newPage();
      await autre.goto(`${BASE}/app/mot-de-passe/#${lien}`, { waitUntil: 'networkidle' });
      await autre.fill('#mot-de-passe', 'encore un autre mot de passe');
      await autre.click('#valider');
      await autre.locator('#perime').waitFor();
      await autre.close();
    });
    await p.alors('il ne vaut plus, et l\'ancien mot de passe non plus', async () => {
      const r = await autreAppareil.request.post(`${BASE}/api/v1/session`, { data: { adresse: B, mot_de_passe: MDP } });
      exiger(r.status() === 401, `ancien mot de passe : ${r.status()}`);
    });
  }
  await p.quand('je me connecte avec le nouveau', async () => {
    await Promise.all([page.waitForURL('**/app/connexion/'), page.click('#se-connecter')]);
    await page.fill('#adresse', B);
    await page.fill('#mot-de-passe', NOUVEAU);
    await Promise.all([page.waitForURL(`${BASE}/app/`), page.click('#se-connecter')]);
  });
  await p.alors('j\'arrive sur l\'accueil de mon compte', async () => {
    await page.waitForLoadState('networkidle');
    exiger((await lireSession(page)) === 200 && (await texte(page, 'h1')) === 'Accueil', 'pas sur l\'accueil');
  });
  let ailleurs = null;
  if (MODE === 'e2e') {
    await p.etantDonne('une autre session ouverte sur un autre appareil', async () => {
      const r = await autreAppareil.request.post(`${BASE}/api/v1/session`, { data: { adresse: B, mot_de_passe: NOUVEAU } });
      exiger(r.status() === 200, `connexion ${r.status()}`);
      ailleurs = await autreAppareil.newPage();
      await ailleurs.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
      exiger((await lireSession(ailleurs)) === 200, 'session non ouverte');
    });
  }
  await p.quand('j\'ouvre « Mon compte »', async () => {
    await Promise.all([page.waitForURL('**/app/compte/'), page.click('nav.barre-basse a[data-cle="compte"]')]);
    await page.locator('#actuel').waitFor();
  });
  if (MODE === 'e2e') {
    await p.quand('je donne un mot de passe actuel faux', async () => {
      await page.fill('#actuel', 'pas le bon mot de passe');
      await page.fill('#nouveau', DERNIER);
      await page.click('#changer');
      await page.locator('#erreur-changer').waitFor();
      exiger((await texte(page, '#erreur-changer')).includes('actuel n\'est pas le bon'), 'refus non dit');
      exiger((await page.locator('#actuel').inputValue()) === '' && (await page.locator('#nouveau').inputValue()) === '', 'les mots de passe restent dans les champs');
      exiger((await lireSession(page)) === 200, 'la session est tombée');
    });
  }
  await p.quand('je change mon mot de passe en donnant l\'actuel', async () => {
    await page.fill('#actuel', NOUVEAU);
    await page.fill('#nouveau', DERNIER);
    await page.click('#changer');
    await page.locator('#fait').waitFor();
  });
  await p.alors('le nouveau remplace l\'ancien, et cette session reste ouverte', async () => {
    exiger((await lireSession(page)) === 200, 'la session du changement est tombée');
    const r = await page.request.post(`${BASE}/api/v1/session`, { data: { adresse: B, mot_de_passe: DERNIER } });
    exiger(r.status() === 200, `connexion avec le dernier mot de passe : ${r.status()}`);
  });
  if (MODE === 'e2e') {
    await p.alors('mes autres sessions sont fermées', async () => {
      exiger((await lireSession(ailleurs)) === 401, 'l\'autre session vit encore');
    });
  }
} finally {
  await principal.close();
  await autreAppareil.close();
  await navigateur.close();
}
process.exit(p.finir());
