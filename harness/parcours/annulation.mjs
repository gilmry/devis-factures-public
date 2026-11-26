// Annuler une facture émise par un avoir total (story 6.4) : depuis la fiche de la facture, « Annuler
// la facture » demande confirmation, prévient quand la facture a reçu des paiements, exige le motif
// quand la règle du pays l'exige, montre l'avertissement du profil ; l'avoir de tout le reste est émis,
// la facture ne change pas, elle est dite « annulée » (déduit) sur sa fiche et au suivi ; ses paiements
// restent tels quels, elle n'en reçoit plus ; rien ne la marque « annulée » sans avoir ; un autre
// compte n'y peut rien. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par
// parcours-suite.sh). Aucune monnaie, aucun moyen, aucun régime ni aucun pays n'est écrit ici.
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('annulation', 'Annuler une facture émise par un avoir total (FR-053) : confirmation, paiements gardés, motif, facture inchangée dite « annulée », plus aucun paiement (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR' });
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const appel = async (ctx, methode, chemin, data) => ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data });
const ecrire = async (ctx, methode, chemin, data) => (await appel(ctx, methode, chemin, data)).status();
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
const clientId = crypto.randomUUID();
const facture = crypto.randomUUID();
const brouillon = crypto.randomUUID();
let avant = null;
let paiements = null;
let regleAvoirs = null;
try {
  await p.etantDonne('une facture émise à « Awa Essai », déjà créditée d\'une unité, qui a reçu un paiement', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier des annulations', ville: 'Ville d\'essai' })) === 200, 'entreprise');
    const profil = (await lire('/api/v1/profils')).profils[0];
    let version = 1;
    let regle = null;
    for (const r of profil.regimes) {
      exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version, pays: profil.code, regime: r.id, declarations: [] })) === 200, 'réglage');
      version += 1;
      regle = await lire('/api/v1/entreprise/regle-des-lignes');
      if (regle.impose || regle.traitements.length) break;
    }
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise' })) === 201, 'client');
    const traitement = regle.impose ? null : regle.traitements[0].id;
    const prix = { montant: '1500', monnaie: regle.monnaie.code };
    const lignes = [{ designation: 'Pose de carrelage', quantite: '4', prix_unitaire: prix, traitement }, { designation: 'Déplacement', quantite: '1', prix_unitaire: prix, traitement }];
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: brouillon, client_id: clientId, lignes })) === 201, 'brouillon gardé');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${brouillon}/annulation`, { id: crypto.randomUUID(), motif: 'Essai' })) === 422, 'annuler un brouillon');
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: facture, client_id: clientId, lignes })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
    const partiel = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs/avertissement`, { avoir: partiel })) === 200, 'avertissement de l\'avoir');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: partiel, motif: 'Erreur de quantité', lignes: [{ ligne: 0, quantite: '1' }] })) === 201, 'avoir partiel');
    paiements = await lire(`/api/v1/factures/${facture}/paiements`);
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: '1000', moyen: paiements.moyens[0].cle })) === 201, 'paiement reçu');
    avant = await lire(`/api/v1/factures/${facture}`);
    regleAvoirs = await lire(`/api/v1/factures/${facture}/avoirs`);
    exiger(regleAvoirs.avoirs.length === 1 && !regleAvoirs.annulee, `avoirs : ${JSON.stringify(regleAvoirs)}`);
  });
  await p.quand('j\'ouvre la facture et je demande son annulation', async () => {
    await page.goto(`${BASE}/app/factures/fiche/?id=${facture}`, { waitUntil: 'networkidle' });
    await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
    await page.locator('#avoirs[data-annulee="false"]').waitFor();
    await page.click('#annuler-facture');
    await page.locator('#annulation').waitFor();
  });
  await p.alors('une confirmation est demandée, et je suis prévenu : ses paiements restent tels quels', async () => {
    await page.locator('#annulation-paiements').waitFor();
    exiger((await page.locator('#confirmer-annulation').count()) === 1, 'confirmation');
    exiger((await lire(`/api/v1/factures/${facture}/avoirs`)).avoirs.length === 1, 'rien n\'est émis avant la confirmation');
  });
  await page.locator('#annulation').scrollIntoViewIfNeeded();
  await p.golden(page, 'facture-annulation', [page.locator('#liste-avoirs .designation-lue'), page.locator('#liste-paiements .designation-lue')]);
  // Confirmer : appuyer ; si l'avertissement du profil s'affiche (6.10), appuyer encore.
  const confirmer = async () => {
    await page.click('#confirmer-annulation');
    await Promise.race([
      page.locator('#avoirs-erreur').waitFor(),
      page.locator('#annulation-avertissement').waitFor(),
      page.locator('#avoirs[data-annulee="true"]').waitFor(),
    ]);
    if ((await page.locator('#annulation-avertissement').count()) && !(await page.locator('#avoirs-erreur').count())) {
      await page.locator('#confirmer-annulation:not([disabled])').waitFor();
      await page.click('#confirmer-annulation');
      await Promise.race([page.locator('#avoirs-erreur').waitFor(), page.locator('#avoirs[data-annulee="true"]').waitFor()]);
    }
  };
  if (regleAvoirs?.motif_obligatoire) {
    await p.quand('je confirme sans motif, alors que la règle de mon pays l\'exige', confirmer);
    await p.alors('l\'annulation est refusée, la cause nommée ; rien n\'est émis', async () => {
      await page.locator('#avoirs-erreur').waitFor();
      exiger((await texte(page, '#avoirs-erreur')).trim().length > 0, 'refus sans texte');
      exiger((await lire(`/api/v1/factures/${facture}/avoirs`)).avoirs.length === 1, 'un avoir a été émis sans motif');
    });
  }
  await p.quand('je donne le motif et je confirme', async () => {
    await page.fill('#annulation-motif', 'Facture émise à tort');
    await confirmer();
    await page.locator('#facture-annulee').waitFor();
  });
  await p.alors('un avoir de tout le reste est émis ; la facture ne change pas, elle est dite « annulée »', async () => {
    const l = await lire(`/api/v1/factures/${facture}/avoirs`);
    exiger(l.annulee && l.avoirs.length === 2 && l.avoirs[1].solde && l.avoirs[1].motif === 'Facture émise à tort', `avoirs : ${JSON.stringify(l.avoirs)}`);
    exiger(l.reste_du.unites_mineures === 0 && l.lignes.every((x) => !x.reste), `reste : ${JSON.stringify(l)}`);
    exiger(l.avoirs[0].total_du.unites_mineures + l.avoirs[1].total_du.unites_mineures === l.total_du.unites_mineures, 'la somme des avoirs n\'est pas la facture');
    const apres = await lire(`/api/v1/factures/${facture}`);
    exiger(apres.etat === 'emise' && apres.reference === avant.reference && JSON.stringify(apres.montants) === JSON.stringify(avant.montants), 'la facture a changé');
    exiger((await page.locator('#corriger-par-avoir').count()) === 0 && (await page.locator('#annuler-facture').count()) === 0, 'un avoir de plus est encore offert');
  });
  await page.locator('#avoirs').scrollIntoViewIfNeeded();
  await p.golden(page, 'facture-annulee', [page.locator('#liste-avoirs .designation-lue'), page.locator('#liste-paiements .designation-lue')]);
  await p.alors('ses paiements restent tels quels ; elle n\'en reçoit plus, et ne s\'annule pas deux fois', async () => {
    const l = await lire(`/api/v1/factures/${facture}/paiements`);
    exiger(l.paiements.length === 1 && l.recu.unites_mineures > 0, `paiements : ${JSON.stringify(l.paiements)}`);
    const r = await appel(principal, 'POST', `/api/v1/factures/${facture}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: '1', moyen: paiements.moyens[0].cle });
    exiger(r.status() === 422 && (await r.json()).code === 'facture_annulee', `paiement sur une facture annulée : ${r.status()}`);
    const encore = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/annulation`, { id: encore, motif: 'Encore' })) === 422, 'seconde annulation');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: crypto.randomUUID(), motif: 'Encore', lignes: [{ ligne: 1, quantite: '1' }] })) === 422, 'avoir sur une facture annulée');
    exiger((await lire(`/api/v1/factures/${facture}/avoirs`)).avoirs.length === 2, 'un avoir de trop');
  });
  await p.quand('j\'ouvre le suivi de mes factures', async () => {
    await page.goto(`${BASE}/app/suivi/?type=facture`, { waitUntil: 'networkidle' });
    await page.locator('#documents li').first().waitFor();
  });
  await p.alors('la facture y est montrée « annulée », sans reste dû', async () => {
    const document = (await lire('/api/v1/documents?type=facture')).documents.find((d) => d.facture_id === facture);
    exiger(document && document.etat === 'annule', `suivi : ${JSON.stringify(document)}`);
    const ligne = page.locator(`#documents [data-id="${document.document_id}"]`);
    exiger((await ligne.getAttribute('data-etat')) === 'annule', 'état au suivi');
    exiger((await ligne.locator('.reste-du').count()) === 0 || !document.reste_du || document.reste_du.unites_mineures === 0, 'un reste dû est montré');
    const s = await lire('/api/v1/sommes-en-jeu');
    exiger(s.reste_a_encaisser.unites_mineures === 0, `sommes en jeu : ${JSON.stringify(s)}`);
  });
  await p.alors('un autre compte n\'annule pas ma facture (introuvable) ; rien ne la marque « annulée » sans avoir', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    exiger((await ecrire(ctxB, 'POST', `/api/v1/factures/${facture}/annulation`, { id: crypto.randomUUID(), motif: 'x' })) === 404, 'annulation croisée');
    exiger((await ecrire(ctxB, 'POST', `/api/v1/factures/${brouillon}/annulation`, { id: crypto.randomUUID(), motif: 'x' })) === 404, 'annulation croisée d\'un brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/annulation`, { id: crypto.randomUUID(), motif: 'x', annulee: true })) === 400, 'un état envoyé par l\'écran est refusé');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/annulation`, { id: crypto.randomUUID(), motif: 'x', lignes: [] })) === 400, 'des lignes envoyées par l\'écran sont refusées');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
