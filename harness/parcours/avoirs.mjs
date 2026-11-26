// Corriger une facture émise par un avoir (story 6.5 ; 6.4, 6.12 s'y ajoutent) : depuis la fiche de la
// facture, « Corriger par un avoir » ouvre la page « avoir — nouveau » ; ses lignes avec ce qui reste à
// créditer, la quantité et le motif ; l'avertissement du profil d'abord ; l'avoir s'ajoute aux avoirs
// de la facture, qui ne change pas, et se télécharge ; une quantité au-delà de la facture est refusée,
// la cause nommée ; un autre compte ne voit ni n'émet rien. Joué sur deux comptes neufs du jeu d'essai
// (passés en C et D par parcours-suite.sh). Aucune monnaie, aucun régime ni aucun pays n'est écrit ici.
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('avoirs', 'Corriger une facture émise par un avoir (FR-050, FR-051) : lignes et quantités, motif, avertissement, refus nommé, cloisonnement (360 px)');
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
let avant = null;
const ouvrirFacture = async () => {
  await page.goto(`${BASE}/app/factures/fiche/?id=${facture}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
  await page.locator('#avoirs').waitFor();
};
try {
  await p.etantDonne('une facture émise à « Awa Essai », deux lignes', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier des avoirs', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: facture, client_id: clientId, lignes })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: crypto.randomUUID(), motif: 'Essai', lignes: [{ ligne: 0, quantite: '1' }] })) === 422, 'avoir sur un brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
    avant = await lire(`/api/v1/factures/${facture}`);
  });
  await p.quand('j\'ouvre la facture émise et je la corrige par un avoir', async () => {
    await ouvrirFacture();
    exiger((await page.locator('#aucun-avoir').count()) === 1, 'aucun avoir annoncé');
    await Promise.all([page.waitForURL('**/app/factures/avoir/?id=*'), page.click('#corriger-par-avoir')]);
    await page.locator('#nouvel-avoir[data-etat="formulaire"]').waitFor();
  });
  await p.alors('la page montre les lignes de la facture et ce qui reste à créditer de chacune', async () => {
    exiger((await page.locator('.ligne-a-crediter').count()) === 2, 'deux lignes');
    exiger((await texte(page, '#lignes-a-crediter')).includes('Pose de carrelage'), 'désignation');
  });
  await p.golden(page, 'avoir-nouveau');
  // Émettre : appuyer, puis confirmer si l'avertissement du profil s'affiche (6.10).
  const emettre = async () => {
    await page.click('#avoir-emettre');
    const avert = page.locator('#avoir-avertissement');
    await Promise.race([page.locator('#avoir-erreur').waitFor(), avert.waitFor(), page.waitForURL('**/app/factures/fiche/?id=*')]);
    if (await avert.count()) await page.click('#avoir-confirmer');
  };
  await p.quand('je demande plus que la facture, puis une quantité juste avec un motif', async () => {
    await page.fill('#crediter-0', '5');
    await page.fill('#avoir-motif', 'Erreur de quantité');
    await emettre();
    await page.locator('#avoir-erreur').waitFor();
    await page.fill('#crediter-0', '1');
    await Promise.all([page.waitForURL('**/app/factures/fiche/?id=*'), emettre()]);
    await page.locator('#liste-avoirs').waitFor();
  });
  await p.alors('le refus est nommé, puis l\'avoir s\'ajoute aux avoirs de la facture, qui ne change pas', async () => {
    const l = await lire(`/api/v1/factures/${facture}/avoirs`);
    exiger(l.avoirs.length === 1 && l.avoirs[0].reference && l.avoirs[0].motif === 'Erreur de quantité' && !l.avoirs[0].solde, `avoirs : ${JSON.stringify(l.avoirs)}`);
    exiger(l.lignes[0].reste === '3' && l.reste_du.unites_mineures < l.total_du.unites_mineures, `reste : ${JSON.stringify(l)}`);
    exiger((await texte(page, '#avoirs-reste-du')) === l.reste_du.affiche, 'reste montré');
    const apres = await lire(`/api/v1/factures/${facture}`);
    exiger(apres.etat === 'emise' && JSON.stringify(apres.montants) === JSON.stringify(avant.montants), 'la facture a changé');
  });
  await page.locator('#avoirs').scrollIntoViewIfNeeded();
  await p.golden(page, 'facture-avoirs', [page.locator('#liste-avoirs .designation-lue')]);
  await p.alors('le fichier de l\'avoir se télécharge, un PDF nommé par sa référence', async () => {
    const [dl] = await Promise.all([page.waitForEvent('download'), page.click('.fichier-avoir')]);
    exiger(dl.suggestedFilename().startsWith('avoir-') && dl.suggestedFilename().endsWith('.pdf'), `nom : ${dl.suggestedFilename()}`);
  });
  await p.alors('un autre compte ne lit ni n\'émet d\'avoir sur ma facture (introuvable) ; un prix envoyé par l\'écran est refusé', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${facture}/avoirs`)).status() === 404, 'lecture croisée');
    exiger((await ecrire(ctxB, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: crypto.randomUUID(), motif: 'x', lignes: [{ ligne: 0, quantite: '1' }] })) === 404, 'écriture croisée');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: crypto.randomUUID(), motif: 'x', lignes: [{ ligne: 0, quantite: '1', prix_unitaire: '1' }] })) === 400, 'un prix envoyé par l\'écran est refusé');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
