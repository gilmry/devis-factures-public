// Suivre ses documents émis (story 7.2) : chacun avec son type, sa référence, son client tel que
// l'instantané le porte et son état ; filtre par type et par état, levé en un geste. Joué sur deux
// comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucune monnaie, aucun régime
// ni aucun pays n'est écrit ici : le parcours lit le premier profil offert. e2e : états, filtre,
// client figé, accès croisé, devis accepté qui n'attend plus ; visuel : goldens du suivi et de
// l'accueil qui attend (écrans neufs ; les dates, qui changent chaque jour, sont masquées).
import { BASE, MODE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('suivi', 'Suivre mes documents émis (FR-061) : type, référence, client figé, état ; filtre levé en un geste (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR' });
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ecrire = async (ctx, methode, chemin, data) => (await ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data })).status();
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
const ouvrirSuivi = async (requete = '') => {
  await page.goto(`${BASE}/app/suivi/${requete}`, { waitUntil: 'networkidle' });
  await page.locator('#suivi:not([data-etat="chargement"])').waitFor();
};
const clientId = crypto.randomUUID();
const devis = [crypto.randomUUID(), crypto.randomUUID(), crypto.randomUUID()];
try {
  await p.etantDonne('trois devis envoyés à « Awa Essai » : l\'un sans réponse, l\'un accepté, l\'un refusé', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier du suivi', ville: 'Ville d\'essai' })) === 200, 'entreprise');
    const profil = (await lire('/api/v1/profils')).profils[0];
    let version = 1;
    let regle = null;
    for (const r of profil.regimes) {
      exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version, pays: profil.code, regime: r.id, declarations: [] })) === 200, 'réglage');
      version += 1;
      regle = await lire('/api/v1/entreprise/regle-des-lignes');
      if (regle.impose || regle.traitements.length) break;
    }
    exiger(regle.impose || regle.traitements.length, 'aucun régime du profil ne porte de traitement');
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise' })) === 201, 'client');
    const traitement = regle.impose ? null : regle.traitements[0].id;
    const ligne = { designation: 'Pose de carrelage', quantite: '2', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement };
    for (const id of devis) {
      exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id, client_id: clientId, validite: '2099-12-31', lignes: [ligne] })) === 201, 'brouillon');
      exiger((await ecrire(principal, 'POST', `/api/v1/devis/${id}/envoi`, { version: 1 })) === 200, 'envoi');
    }
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis[1]}/reponse`, { version: 2, sens: 'accepte' })) === 200, 'acceptation');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis[2]}/reponse`, { version: 2, sens: 'refuse' })) === 200, 'refus');
    // Le client renommé après l'envoi : le suivi montre le nom figé à l'émission.
    exiger((await ecrire(principal, 'PUT', `/api/v1/clients/${clientId}`, { version: 1, nom: 'Awa Essai Renommée', type: 'entreprise' })) === 200, 'renommer');
  });
  await p.quand('j\'ouvre le suivi de mes documents émis', async () => ouvrirSuivi());
  await p.alors('je vois chacun avec son type, sa référence, son client tel qu\'il était à l\'envoi et son état', async () => {
    const lignes = page.locator('#documents li');
    exiger((await lignes.count()) === 3, `${await lignes.count()} documents`);
    const noms = await page.locator('#documents .nom-fiche').allInnerTexts();
    exiger(noms.every((n) => n === 'Awa Essai'), `clients : ${noms.join(', ')}`);
    const etats = (await page.locator('#documents .etat-document').allInnerTexts()).sort();
    exiger(etats.join() === ['Accepté', 'Envoyé', 'Refusé'].sort().join(), `états : ${etats.join(', ')}`);
    const refs = await page.locator('#documents .reference-devis').allInnerTexts();
    exiger(refs.length === 3 && new Set(refs).size === 3, `références : ${refs.join(', ')}`);
  });
  await p.golden(page, 'suivi', [page.locator('#documents .date-document')]);
  await p.quand('je filtre les devis acceptés', async () => {
    await page.selectOption('#filtre-type', 'devis');
    await page.selectOption('#filtre-etat', 'accepte');
    await page.locator('#suivi[data-filtre="true"] #lever-filtre').waitFor();
    await page.locator('#documents li').nth(1).waitFor({ state: 'detached' });
  });
  await p.alors('seul le devis accepté reste, et le filtre se lève en un geste', async () => {
    exiger((await texte(page, '#documents .etat-document')) === 'Accepté', 'filtre');
    exiger(page.url().includes('etat=accepte'), 'le filtre suit l\'adresse');
    await page.click('#lever-filtre');
    await page.locator('#documents li').nth(2).waitFor();
    exiger((await page.locator('#lever-filtre').count()) === 0, 'filtre levé');
  });
  // Story 7.4 : l'accueil dit ce qui attend une action (le seul devis sans réponse) et les derniers
  // documents émis ; « nouveau devis » reste le premier geste.
  await p.quand('j\'arrive sur l\'accueil', async () => {
    await page.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
    await page.locator('#accueil:not([data-etat="chargement"])').waitFor();
  });
  await p.alors('le devis sans réponse attend une action ; mes derniers documents émis sont là ; « nouveau devis » d\'abord', async () => {
    const attente = page.locator('#accueil-en-attente li');
    exiger((await attente.count()) === 1, `${await attente.count()} devis en attente`);
    exiger((await page.locator(`#accueil-en-attente a[href*="${devis[0]}"]`).count()) === 1, 'le devis sans réponse');
    exiger((await texte(page, '#accueil-en-attente .nom-fiche')) === 'Awa Essai', 'client de l\'instantané');
    exiger((await page.locator('#accueil-documents li').count()) === 3, 'documents récents');
    const premier = await page.locator('#accueil a').first().getAttribute('id');
    exiger(premier === 'nouveau-devis', `premier geste : ${premier}`);
  });
  await p.golden(page, 'accueil-en-attente', [page.locator('#accueil .date-document'), page.locator('#accueil-devis .detail-fiche')]);
  if (MODE !== 'visuel') {
    await p.quand('le client accepte le devis qui attendait', async () => {
      exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis[0]}/reponse`, { version: 2, sens: 'accepte' })) === 200, 'acceptation');
      await page.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
      await page.locator('#accueil:not([data-etat="chargement"])').waitFor();
    });
    await p.alors('rien n\'attend plus', async () => {
      exiger((await page.locator('#accueil-en-attente').count()) === 0, 'toujours en attente');
    });
    await p.alors('un filtre sans document le dit ; une ligne ouvre la fiche du devis', async () => {
      await ouvrirSuivi('?etat=annule');
      await page.locator('#aucun-resultat').waitFor();
      await ouvrirSuivi('?etat=accepte');
      await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.locator('#documents .ligne-fiche').first().click()]);
      exiger(page.url().includes(devis[1]), 'fiche du devis accepté');
    });
    await p.quand('un autre compte ouvre son suivi', async () => {
      await connecter(await ctxB.newPage(), B);
    });
    await p.alors('il ne voit aucun de mes documents', async () => {
      const r = await ctxB.request.get(`${BASE}/api/v1/documents`);
      exiger(r.status() === 200, `suivi de B ${r.status()}`);
      exiger((await r.json()).documents.length === 0, 'un document de A chez B');
    });
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
