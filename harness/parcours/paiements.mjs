// Les paiements reçus d'une facture émise (story 6.6, puis 6.7, 7.3 et 6.13 qui s'y ajoutent) : depuis la
// fiche de la facture, « Noter un paiement reçu » ouvre la page « paiement — nouveau » ; le paiement
// s'ajoute aux paiements de la facture, qui ne change pas ; un paiement erroné se contre-passe, rien
// n'est effacé ; un trop-perçu est accepté avec un avertissement ; un autre compte ne voit ni ne note
// rien. 6.7 : l'état de paiement (non payée, payée en partie, payée) et le reste dû, sur la fiche, au
// suivi et à l'accueil. 7.3 : les sommes en jeu. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucune
// monnaie, aucun moyen, aucun régime ni aucun pays n'est écrit ici : tout est lu du service.
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('paiements', 'Noter les paiements reçus d\'une facture (FR-055, FR-056, FR-062) : moyen du profil, état de paiement, contre-passation, trop-perçu, sommes en jeu (360 px)');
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
let paiements = null;
const ouvrirFacture = async () => {
  await page.goto(`${BASE}/app/factures/fiche/?id=${facture}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
  await page.locator('#paiements').waitFor();
};
try {
  await p.etantDonne('une facture émise à « Awa Essai »', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier des paiements', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    const ligne = { designation: 'Pose de carrelage', quantite: '2', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement };
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: facture, client_id: clientId, lignes: [ligne] })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/paiements`, { id: crypto.randomUUID(), date: '2026-01-01', somme: '1', moyen: 'x' })) === 422, 'paiement sur un brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
    paiements = await lire(`/api/v1/factures/${facture}/paiements`);
    exiger(paiements.emise && paiements.moyens.length > 0 && paiements.attendu, `paiements : ${JSON.stringify(paiements)}`);
  });
  await p.quand('j\'ouvre la facture et je note un paiement reçu', async () => {
    await ouvrirFacture();
    exiger((await page.locator('#aucun-paiement').count()) === 1, 'aucun paiement annoncé');
    await Promise.all([page.waitForURL('**/app/factures/paiement/?id=*'), page.click('#noter-paiement')]);
    await page.locator('#nouveau-paiement[data-etat="formulaire"]').waitFor();
  });
  await p.alors('la page propose la date du jour et les moyens que nomme la règle de mon pays', async () => {
    exiger((await page.inputValue('#paiement-date')) === paiements.aujourd_hui, 'date du jour');
    const options = await page.locator('#paiement-moyen option').allTextContents();
    exiger(paiements.moyens.every((m) => options.includes(m.libelle)), `moyens : ${options}`);
  });
  await p.golden(page, 'paiement-nouveau', [page.locator('#paiement-date')]);
  await p.quand('je saisis une somme trop fine, puis une somme juste, avec un moyen et une note', async () => {
    await page.fill('#paiement-somme', '1000,123');
    await page.selectOption('#paiement-moyen', paiements.moyens[0].cle);
    await page.click('#paiement-enregistrer');
    await page.locator('#paiement-erreur').waitFor();
    await page.fill('#paiement-somme', '1000');
    await page.fill('#paiement-note', 'Reçu au comptoir');
    await Promise.all([page.waitForURL('**/app/factures/fiche/?id=*'), page.click('#paiement-enregistrer')]);
    await page.locator('#liste-paiements').waitFor();
  });
  await p.alors('le refus est dit, puis le paiement s\'ajoute aux paiements de la facture, qui ne change pas', async () => {
    const l = await lire(`/api/v1/factures/${facture}/paiements`);
    exiger(l.paiements.length === 1 && l.paiements[0].somme.unites_mineures > 0 && l.paiements[0].note === 'Reçu au comptoir', `paiements : ${JSON.stringify(l.paiements)}`);
    exiger((await texte(page, '#liste-paiements')).includes(paiements.moyens[0].libelle), 'moyen montré par son libellé');
    exiger((await lire(`/api/v1/factures/${facture}`)).etat === 'emise', 'la facture a changé');
  });
  await p.alors('la facture est « payée en partie », avec le reste dû que le service calcule', async () => {
    const l = await lire(`/api/v1/factures/${facture}/paiements`);
    exiger(l.etat_paiement === 'payee_en_partie' && l.reste.unites_mineures === l.attendu.unites_mineures - l.recu.unites_mineures, `état : ${JSON.stringify(l)}`);
    exiger((await page.getAttribute('#etat-paiement', 'data-etat')) === 'payee_en_partie', 'état montré');
    exiger((await texte(page, '#paiements-reste')) === l.reste.affiche, 'reste dû montré');
  });
  await page.locator('#paiements').scrollIntoViewIfNeeded();
  await p.golden(page, 'facture-paiements', [page.locator('#liste-paiements .designation-lue')]);
  await p.quand('je contre-passe ce paiement erroné, après confirmation', async () => {
    await page.click('.contre-passer');
    await page.click('.confirmer-contre-passation');
    await page.locator('#liste-paiements .paiement').nth(1).waitFor();
  });
  await p.alors('rien n\'est effacé : une contre-passation de somme opposée le cite, la somme reçue redescend', async () => {
    const l = await lire(`/api/v1/factures/${facture}/paiements`);
    exiger(l.paiements.length === 2 && l.paiements[1].contre_passe === l.paiements[0].id && l.recu.unites_mineures === 0, `paiements : ${JSON.stringify(l)}`);
    exiger((await page.locator('.contre-passer').count()) === 0, 'contre-passer encore offert');
    exiger((await page.getAttribute('#etat-paiement', 'data-etat')) === 'non_payee', 'la facture n\'est pas redevenue « non payée »');
  });
  let document = '';
  await p.quand('j\'arrive sur l\'accueil', async () => {
    document = (await lire('/api/v1/documents?type=facture')).documents[0].document_id;
    await page.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
    await page.locator('#accueil-a-encaisser').waitFor();
  });
  await p.alors('la facture non payée est parmi ce qui attend une action, avec son reste dû', async () => {
    const ligne = page.locator(`#accueil-a-encaisser [data-id="${document}"]`);
    exiger((await ligne.getAttribute('data-etat')) === 'non_payee', 'facture à encaisser');
    exiger((await ligne.textContent()).includes(paiements.attendu.affiche), `reste dû : ${await ligne.textContent()}`);
  });
  await p.quand('j\'ouvre les sommes en jeu', async () => {
    await Promise.all([page.waitForURL('**/app/suivi/sommes/'), page.click('#vers-sommes')]);
    await page.locator('#sommes-en-jeu[data-etat="fourni"]').waitFor();
  });
  await p.alors('le reste à encaisser est le net à payer attendu, calculé par le service ; aucun devis en attente', async () => {
    const s = await lire('/api/v1/sommes-en-jeu');
    exiger(s.reste_a_encaisser.unites_mineures === paiements.attendu.unites_mineures && s.factures === 1 && s.devis === 0 && s.laisses_de_cote === 0, `sommes : ${JSON.stringify(s)}`);
    exiger((await texte(page, '#reste-a-encaisser')).includes(s.reste_a_encaisser.affiche), 'reste à encaisser montré');
  });
  await p.golden(page, 'sommes-en-jeu');
  await p.quand('je note un paiement qui dépasse le net à payer attendu', async () => {
    const trop = String(paiements.attendu.unites_mineures + 1);
    const r = await appel(principal, 'POST', `/api/v1/factures/${facture}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: paiements.attendu.decimales ? `${trop.slice(0, -paiements.attendu.decimales) || '0'},${trop.slice(-paiements.attendu.decimales)}` : trop, moyen: paiements.moyens[0].cle });
    exiger(r.status() === 201, `trop-perçu : ${r.status()}`);
    await ouvrirFacture();
  });
  await p.alors('il est accepté, avec un avertissement de trop-perçu ; la facture est « payée »', async () => {
    await page.locator('#trop-percu').waitFor();
    exiger((await page.getAttribute('#etat-paiement', 'data-etat')) === 'payee', 'payée');
  });
  await p.alors('au suivi, la facture est « payée » ; plus rien n\'est à encaisser', async () => {
    await page.goto(`${BASE}/app/suivi/?type=facture`, { waitUntil: 'networkidle' });
    exiger((await page.locator(`#documents [data-id="${document}"]`).getAttribute('data-etat')) === 'payee', 'état au suivi');
    const s = await lire('/api/v1/sommes-en-jeu');
    exiger(s.reste_a_encaisser.unites_mineures === 0 && s.factures === 0, `sommes : ${JSON.stringify(s)}`);
  });
  await p.alors('un autre compte ne lit ni ne note les paiements de ma facture (introuvable)', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${facture}/paiements`)).status() === 404, 'lecture croisée');
    exiger((await ecrire(ctxB, 'POST', `/api/v1/factures/${facture}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: '1', moyen: paiements.moyens[0].cle })) === 404, 'écriture croisée');
    const s = await (await ctxB.request.get(`${BASE}/api/v1/sommes-en-jeu`)).json();
    exiger(s.factures === 0 && s.devis === 0, `sommes de l'autre compte : ${JSON.stringify(s)}`);
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: '1', moyen: paiements.moyens[0].cle, etat: 'payee' })) === 400, 'un état envoyé par l\'écran est refusé');
  });
  // 6.13 : le droit sur l'encaissement. Une facture assez grosse pour qu'aucune dispense de seuil ne
  // joue ; un paiement par moyen du profil (lu du service) : le service dit lesquels font naître un
  // droit ; l'écran le montre à part, et ni la facture ni son net à payer attendu ne changent.
  const grosse = crypto.randomUUID();
  let avecDroit = null;
  let montantsAvant = null;
  await p.quand('je note, sur une autre facture, un paiement par chacun des moyens de mon pays', async () => {
    const regle = await lire('/api/v1/entreprise/regle-des-lignes');
    const ligne = { designation: 'Gros œuvre', quantite: '1', prix_unitaire: { montant: '10000000', monnaie: regle.monnaie.code }, traitement: regle.impose ? null : regle.traitements[0].id };
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: grosse, client_id: clientId, lignes: [ligne] })) === 201, 'grosse facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${grosse}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${grosse}/emission`, { version: 1 })) === 200, 'émission');
    montantsAvant = JSON.stringify((await lire(`/api/v1/factures/${grosse}`)).montants);
    for (const m of paiements.moyens) {
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${grosse}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: '1', moyen: m.cle, droits: [{ libelle: 'pirate', montant: 1 }] })) === 400, 'un droit envoyé par l\'écran est refusé');
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${grosse}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: '1', moyen: m.cle })) === 201, `paiement ${m.cle}`);
    }
    avecDroit = await lire(`/api/v1/factures/${grosse}/paiements`);
    await page.goto(`${BASE}/app/factures/fiche/?id=${grosse}`, { waitUntil: 'networkidle' });
    await page.locator('#liste-paiements').waitFor();
  });
  await p.alors('les droits nés sont montrés à part, calculés par le service ; la facture et son attendu ne changent pas', async () => {
    const nes = avecDroit.paiements.flatMap((x) => x.droits);
    exiger((await page.locator('.droit-encaissement').count()) === nes.length, `droits montrés : ${nes.length}`);
    for (const d of nes) exiger((await texte(page, '#liste-paiements')).includes(d.montant.affiche), `montant du droit : ${d.montant.affiche}`);
    exiger(avecDroit.recu.unites_mineures === avecDroit.paiements.reduce((t, x) => t + x.somme.unites_mineures, 0), 'le reçu compte un droit');
    const f = await lire(`/api/v1/factures/${grosse}`);
    exiger(f.etat === 'emise', 'la facture a changé');
    exiger(JSON.stringify(f.montants) === montantsAvant, 'un droit est entré dans les montants de la facture');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
