// Envoyer un devis (story 4.7) : FC-6, étape « envoyer » ; puis noter la réponse (4.8) et annuler un
// devis envoyé par erreur (4.9) ; FC-8 commence ici (un document émis ne
// change plus). Joué sur deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh).
// Aucune monnaie, aucun régime, aucun traitement ni aucune mention d'un pays n'est écrit ici : le
// parcours lit le premier profil offert et choisit un régime sous lequel une ligne porte un traitement ;
// il compare l'écran à ce que le service rend. e2e : envoi, liste de ce qui manque ; visuel : golden
// du devis envoyé (écran neuf).
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('envoyer', 'Envoyer un devis (FC-6) : ce qui manque est listé ; envoyé, il reçoit sa référence et ne se modifie plus (360 px)');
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
const ouvrirFiche = async (id) => {
  await page.goto(`${BASE}/app/devis/fiche/?id=${id}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
};
let regle = null;
const clientId = crypto.randomUUID();
const devisId = crypto.randomUUID();
try {
  await p.etantDonne('mon entreprise décrite, mon pays et un régime choisis, un client', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier de l\'envoi', ville: 'Ville d\'essai' })) === 200, 'entreprise');
    const profil = (await lire('/api/v1/profils')).profils[0];
    let version = 1;
    for (const r of profil.regimes) {
      exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version, pays: profil.code, regime: r.id, declarations: [] })) === 200, 'réglage');
      version += 1;
      regle = await lire('/api/v1/entreprise/regle-des-lignes');
      if (regle.impose || regle.traitements.length) break;
    }
    exiger(regle.impose || regle.traitements.length, 'aucun régime du profil ne porte de traitement');
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise' })) === 201, 'client');
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: devisId, client_id: clientId, validite: '2099-12-31', notes: 'Accès par la cour.' })) === 201, 'brouillon');
  });
  await p.quand('j\'envoie un brouillon sans ligne', async () => {
    await ouvrirFiche(devisId);
    await page.click('#envoyer');
    await page.locator('#manques-envoi').waitFor();
  });
  await p.alors('c\'est refusé, avec la liste de ce qui manque ; rien n\'est envoyé', async () => {
    const manques = await page.locator('#manques-envoi li').allInnerTexts();
    exiger(manques.length >= 1 && manques.some((m) => m.toLowerCase().includes('ligne')), `manques : ${manques.join(' | ')}`);
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger(lu.etat === 'brouillon' && lu.envoi == null, `état : ${lu.etat}`);
  });
  await p.quand('je complète le brouillon (une ligne, son prix, son traitement) et je l\'envoie', async () => {
    const traitement = regle.impose ? null : regle.traitements[0].id;
    const ligne = { designation: 'Pose de carrelage', quantite: '2,5', unite: 'm²', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement };
    exiger((await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: 1, client_id: clientId, validite: '2099-12-31', notes: 'Accès par la cour.', lignes: [ligne] })) === 200, 'compléter');
    await ouvrirFiche(devisId);
    await page.click('#envoyer');
    await page.locator('#devis-reference').waitFor();
  });
  await p.alors('il passe à « envoyé », reçoit sa référence ; ses montants sont ceux de l\'envoi', async () => {
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger(lu.etat === 'envoye' && lu.envoi && lu.envoi.reference, `envoi : ${JSON.stringify(lu.envoi)}`);
    exiger((await texte(page, '#devis-reference')) === lu.envoi.reference, 'référence affichée');
    exiger((await texte(page, '#devis-etat')).startsWith('Envoyé'), 'état affiché');
    exiger(lu.indicatif === false && lu.manquants.length === 0 && lu.montants, 'montants scellés');
    exiger((await texte(page, '#total-hors-taxe')) === lu.montants.total_hors_taxe.affiche, 'total hors taxe');
  });
  await p.alors('il ne se modifie plus et ne se supprime plus : ni à l\'écran, ni par le service', async () => {
    exiger((await page.locator('#modifier').count()) === 0 && (await page.locator('#supprimer').count()) === 0, 'gestes d\'un brouillon');
    exiger((await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: 2, client_id: clientId })) === 409, 'modification');
    exiger((await ecrire(principal, 'DELETE', `/api/v1/devis/${devisId}`, { version: 2 })) === 409, 'suppression');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisId}/envoi`, { version: 2 })) === 409, 'second envoi');
  });
  await page.evaluate(() => window.scrollTo(0, 0));
  await p.golden(page, 'devis-envoye', [page.locator('#devis-emis-le')]);
  await p.alors('la liste de mes devis le dit envoyé, avec sa référence', async () => {
    await page.goto(`${BASE}/app/devis/`, { waitUntil: 'networkidle' });
    await page.locator('#devis[data-etat="liste"]').waitFor();
    const ligne = page.locator(`.ligne-devis-liste[data-id="${devisId}"]`);
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger((await ligne.innerText()).includes('Envoyé') && (await ligne.innerText()).includes(lu.envoi.reference), 'liste');
  });
  // Stories 4.8 et 4.9 : la réponse du client, puis un second devis envoyé par erreur, annulé.
  await p.quand('le client accepte, et je le note depuis la fiche', async () => {
    await ouvrirFiche(devisId);
    await page.click('#noter-accepte');
    await page.locator('#devis-reponse').waitFor();
  });
  await p.alors('le devis passe à « accepté », la réponse est notée ; elle ne change plus', async () => {
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger(lu.etat === 'accepte' && lu.envoi.reponse && lu.envoi.reponse.sens === 'accepte', `réponse : ${JSON.stringify(lu.envoi)}`);
    exiger((await texte(page, '#devis-etat')).startsWith('Accepté'), 'état affiché');
    exiger((await page.locator('#noter-accepte').count()) === 0 && (await page.locator('#annuler-devis').count()) === 0, 'gestes d\'un devis envoyé');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisId}/reponse`, { version: lu.version, sens: 'refuse' })) === 409, 'seconde réponse');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisId}/annulation`, { version: lu.version, confirmation: true })) === 409, 'annuler un accepté');
  });
  const devisAnnule = crypto.randomUUID();
  await p.quand('j\'annule un devis envoyé par erreur, et je confirme', async () => {
    const ligne = { designation: 'Pose de carrelage', quantite: '1', unite: 'm²', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement: regle.impose ? null : regle.traitements[0].id };
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: devisAnnule, client_id: clientId, validite: '2099-12-31', lignes: [ligne] })) === 201, 'second brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisAnnule}/annulation`, { version: 1, confirmation: true })) === 409, 'un brouillon ne s\'annule pas');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisAnnule}/envoi`, { version: 1 })) === 200, 'second envoi');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisAnnule}/annulation`, { version: 2 })) === 400, 'annulation non confirmée');
    await ouvrirFiche(devisAnnule);
    await page.click('#annuler-devis');
    await page.locator('#confirmation-annulation').waitFor();
    await page.click('#confirmer-annulation');
    await page.locator('#devis-annule').waitFor();
  });
  await p.alors('il est « annulé », toujours lisible, sa référence gardée', async () => {
    const lu = await lire(`/api/v1/devis/${devisAnnule}`);
    exiger(lu.etat === 'annule' && lu.envoi && lu.envoi.reference, `annulé : ${JSON.stringify(lu.envoi)}`);
    exiger((await texte(page, '#devis-reference')) === lu.envoi.reference, 'référence gardée');
    exiger((await texte(page, '#devis-etat')).startsWith('Annulé'), 'état affiché');
  });
  await p.quand('un autre compte tente d\'envoyer, de lire ou de modifier mon devis', async () => {
    await connecter(await ctxB.newPage(), B);
  });
  await p.alors('il reçoit la réponse d\'un devis absent', async () => {
    exiger((await ecrire(ctxB, 'POST', `/api/v1/devis/${devisId}/envoi`, { version: 2 })) === 404, 'envoi croisé');
    exiger((await ctxB.request.get(`${BASE}/api/v1/devis/${devisId}`)).status() === 404, 'lecture croisée');
    exiger((await ecrire(ctxB, 'PUT', `/api/v1/devis/${devisId}`, { version: 2 })) === 404, 'modification croisée');
    exiger((await ecrire(ctxB, 'POST', `/api/v1/devis/${devisId}/reponse`, { version: 3, sens: 'refuse' })) === 404, 'réponse croisée');
    exiger((await ecrire(ctxB, 'POST', `/api/v1/devis/${devisId}/annulation`, { version: 3, confirmation: true })) === 404, 'annulation croisée');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
