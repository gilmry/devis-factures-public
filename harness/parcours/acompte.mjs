// La facture d'acompte (story 6.9, FR-057) : sur un devis accepté, un geste montré seulement si le
// pays de l'entreprise propose ce type ; le brouillon naît sans ligne (le professionnel écrit ce
// qu'il demande : rien n'est calculé), se prépare et s'émet comme une facture ; il se paie, se
// corrige et s'annule par un avoir ; la facture du devis, ensuite, garde ses lignes entières (rien
// n'est déduit) et prévient. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par
// parcours-suite.sh ; le second reste sans pays : rien ne lui est proposé). Aucune monnaie, aucun
// régime ni aucun pays n'est écrit ici : le parcours lit le premier profil offert et ce que le
// service en dit.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { BASE, OPTIONS, SORTIE, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const RELIRE = new URL('../relire-copie.py', import.meta.url).pathname;

const p = parcours('acompte', 'Demander un acompte sur un devis accepté (FR-057) : proposé si le pays l\'offre, préparé et émis comme une facture, rien n\'est déduit de la facture du devis (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR', acceptDownloads: true });
const ctxB = await navigateur.newContext(OPTIONS);
const ctxClient = await navigateur.newContext({ ...OPTIONS, acceptDownloads: true });
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const envoyer = async (ctx, methode, chemin, data) => ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data });
const ecrire = async (ctx, methode, chemin, data) => (await envoyer(ctx, methode, chemin, data)).status();
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
const clientId = crypto.randomUUID();
const devis = crypto.randomUUID();
const second = crypto.randomUUID();
const sansDevis = crypto.randomUUID();
let acompte = '';
let finale = '';
let regle = null;
let reference = '';
const ouvrirDevis = async () => {
  await page.goto(`${BASE}/app/devis/fiche/?id=${devis}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
};
const ouvrirFacture = async (id) => {
  await page.goto(`${BASE}/app/factures/fiche/?id=${id}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
};
const ligneDe = (designation, quantite, prix) => ({ designation, quantite, prix_unitaire: { montant: prix, monnaie: regle.monnaie.code }, traitement: regle.impose ? null : regle.traitements[0].id });
try {
  await p.etantDonne('un devis envoyé à « Awa Essai », accepté, dans un pays qui propose la facture d\'acompte', async () => {
    await connecter(page, A);
    exiger((await lire('/api/v1/acomptes/offre')).offert === false, 'type proposé avant le choix du pays');
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier des acomptes', ville: 'Ville d\'essai' })) === 200, 'entreprise');
    const profil = (await lire('/api/v1/profils')).profils[0];
    let version = 1;
    for (const r of profil.regimes) {
      exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version, pays: profil.code, regime: r.id, declarations: [] })) === 200, 'réglage');
      version += 1;
      regle = await lire('/api/v1/entreprise/regle-des-lignes');
      if (regle.impose || regle.traitements.length) break;
    }
    exiger(regle.impose || regle.traitements.length, 'aucun régime du profil ne porte de traitement');
    exiger((await lire('/api/v1/acomptes/offre')).offert === true, 'le profil offert ne propose pas la facture d\'acompte');
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise' })) === 201, 'client');
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: devis, client_id: clientId, validite: '2099-12-31', lignes: [ligneDe('Pose de carrelage', '2', '1500')] })) === 201, 'brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis}/envoi`, { version: 1 })) === 200, 'envoi');
    exiger((await ecrire(principal, 'POST', '/api/v1/acomptes', { id: crypto.randomUUID(), devis_id: devis })) === 422, 'acompte sur un devis non accepté');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis}/reponse`, { version: 2, sens: 'accepte' })) === 200, 'acceptation');
  });
  await p.quand('j\'ouvre la fiche du devis accepté', async () => {
    await ouvrirDevis();
    await page.locator('#demander-acompte').waitFor();
  });
  await p.alors('on me propose, à côté de la transformation, de demander un acompte', async () => {
    exiger((await page.locator('#transformer').count()) === 1 && (await page.locator('#acompte').count()) === 1, 'gestes du devis accepté');
    exiger((await texte(page, '#acompte')) === 'Demander un acompte', `libellé : ${await texte(page, '#acompte')}`);
  });
  await p.quand('je demande un acompte', async () => {
    await Promise.all([page.waitForURL('**/app/factures/modifier/?id=*'), page.click('#acompte')]);
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    acompte = new URL(page.url()).searchParams.get('id');
  });
  await p.alors('un brouillon de facture d\'acompte s\'ouvre : le client du devis, aucune ligne calculée, le devis reste accepté', async () => {
    const f = await lire(`/api/v1/factures/${acompte}`);
    exiger(f.type_document === 'facture_acompte' && f.devis_origine === devis && f.etat === 'brouillon' && f.client.id === clientId && f.lignes.length === 0, `brouillon : ${JSON.stringify(f)}`);
    exiger((await lire(`/api/v1/devis/${devis}`)).etat === 'accepte', 'le devis a changé d\'état');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${acompte}/avertissement`)) !== 200 || (await ecrire(principal, 'POST', `/api/v1/factures/${acompte}/emission`, { version: f.version })) === 422, 'un brouillon sans ligne s\'émet');
    exiger((await lire(`/api/v1/factures/${acompte}`)).etat === 'brouillon', 'brouillon incomplet émis');
  });
  await p.quand('j\'écris ce que je demande et j\'enregistre', async () => {
    await page.click('#ajouter-ligne');
    await page.locator('.designation').first().fill('Acompte à la commande');
    await page.locator('.quantite').first().fill('1');
    await page.locator('.prix').first().fill('1000');
    if (!regle.impose && regle.traitements.length) await page.locator('.traitement').first().selectOption(regle.traitements[0].id);
    await Promise.all([page.waitForURL('**/app/factures/fiche/**'), page.click('#enregistrer')]);
    await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
  });
  await p.alors('la fiche dit « Facture d\'acompte » et garde la trace du devis', async () => {
    exiger((await texte(page, '#facture-type')) === 'Facture d\'acompte', 'type');
    exiger((await page.locator('#acompte-devis a').getAttribute('href')).includes(devis), 'trace du devis');
    exiger((await texte(page, '#facture-lignes')).includes('Acompte à la commande'), 'ligne saisie');
  });
  await p.quand('je demande à l\'émettre', async () => {
    await page.click('#emettre');
    await page.locator('#confirmer-emission').waitFor();
  });
  await p.alors('le service me montre d\'abord l\'avertissement que mon pays exige, sans rien émettre', async () => {
    const d = await lire('/api/v1/entreprise/dispositif');
    if (d.avertissement) exiger((await texte(page, '#avertissement-emission')) === d.avertissement, `avertissement : ${await texte(page, '#avertissement-emission')}`);
    else exiger((await page.locator('#avertissement-emission').count()) === 0, 'avertissement sans objet montré');
    exiger((await lire(`/api/v1/factures/${acompte}`)).etat === 'brouillon', 'émise avant la confirmation');
  });
  await p.quand('je confirme l\'émission', async () => {
    await page.click('#confirmer-emission');
    await page.locator('#facture-reference').waitFor();
  });
  await p.alors('la facture d\'acompte est émise, figée, listée au suivi sous son type, et son fichier se fabrique', async () => {
    const f = await lire(`/api/v1/factures/${acompte}`);
    exiger(f.etat === 'emise' && f.type_document === 'facture_acompte' && f.emission?.reference, `facture : ${JSON.stringify(f)}`);
    reference = f.emission.reference;
    const suivi = (await lire('/api/v1/documents?type=facture_acompte')).documents;
    exiger(suivi.length === 1 && suivi[0].type === 'facture_acompte' && suivi[0].reference === reference, `suivi : ${JSON.stringify(suivi)}`);
    exiger((await lire('/api/v1/documents?type=facture')).documents.every((d) => d.reference !== reference), 'l\'acompte est listé comme une facture');
    const r = await principal.request.get(`${BASE}/api/v1/factures/${acompte}/fichier`);
    exiger(r.status() === 200 && (await r.body()).subarray(0, 5).toString() === '%PDF-', `fichier : ${r.status()}`);
    exiger((await ecrire(principal, 'PUT', `/api/v1/factures/${acompte}`, { version: f.version })) === 409, 'modification d\'un acompte émis');
  });
  await page.evaluate(() => window.scrollTo(0, 0));
  await p.golden(page, 'acompte-emis', [page.locator('#facture-reference'), page.locator('#facture-emise-le')]);
  await p.quand('j\'obtiens le document de la facture d\'acompte', async () => {
    await page.locator('#document-devis').waitFor();
    const [telechargement] = await Promise.all([page.waitForEvent('download'), page.click('#obtenir-document')]);
    await page.locator('#document-pret').waitFor();
    exiger(telechargement.suggestedFilename() === `facture-acompte-${reference}.pdf`, `nom : ${telechargement.suggestedFilename()}`);
    const recu = readFileSync(await telechargement.path());
    const r = await principal.request.get(`${BASE}/api/v1/factures/${acompte}/fichier`);
    exiger(recu.subarray(0, 5).toString() === '%PDF-' && Buffer.compare(Buffer.from(await r.body()), recu) === 0, 'le fichier obtenu n\'est pas celui du service');
  });
  await page.evaluate(() => document.querySelector('#document-devis')?.scrollIntoView());
  await p.golden(page, 'acompte-document');
  await p.quand('je note le paiement reçu, puis je demande un second acompte sur le même devis', async () => {
    const paiements = await lire(`/api/v1/factures/${acompte}/paiements`);
    exiger(paiements.etat_paiement === 'non_payee', `état avant paiement : ${paiements.etat_paiement}`);
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${acompte}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: paiements.attendu.saisie, moyen: paiements.moyens[0].cle })) === 201, 'paiement de l\'acompte');
    exiger((await ecrire(principal, 'POST', '/api/v1/acomptes', { id: second, devis_id: devis })) === 201, 'second acompte');
    exiger((await ecrire(principal, 'POST', '/api/v1/acomptes', { id: second, devis_id: devis })) === 201, 'demande rejouée');
  });
  await p.alors('l\'acompte est payé ; le devis porte deux acomptes distincts, et la demande rejouée n\'en a pas créé un troisième', async () => {
    const l = await lire(`/api/v1/factures/${acompte}/paiements`);
    exiger(l.etat_paiement === 'payee' && l.recu.unites_mineures === l.attendu.unites_mineures && l.reste.unites_mineures === 0, `paiement : ${JSON.stringify(l)}`);
    const f = await lire(`/api/v1/factures/${acompte}`);
    exiger(f.acomptes.length === 1 && f.acomptes[0].id === second && f.finale === null, `liens : ${JSON.stringify(f.acomptes)}`);
    const tous = (await lire('/api/v1/factures')).factures.filter((x) => x.type_document === 'facture_acompte');
    exiger(tous.length === 2, `acomptes : ${tous.length}`);
    exiger((await ecrire(principal, 'PUT', `/api/v1/factures/${second}`, { version: 1, client_id: clientId, lignes: [ligneDe('Acompte à mi-chantier', '2', '250')] })) === 200, 'saisie du second acompte');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${second}/avertissement`)) === 200, 'avertissement du second acompte');
    const e = await envoyer(principal, 'POST', `/api/v1/factures/${second}/emission`, { version: (await lire(`/api/v1/factures/${second}`)).version });
    exiger(e.status() === 200, `émission du second acompte : ${e.status()} ${await e.text()}`);
  });
  await p.quand('je transforme ensuite le devis en facture', async () => {
    await ouvrirDevis();
    await page.locator('#transformer').waitFor();
    await Promise.all([page.waitForURL('**/app/factures/fiche/?id=*'), page.click('#transformer')]);
    await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
    finale = new URL(page.url()).searchParams.get('id');
  });
  await p.alors('la facture du devis garde ses lignes entières : rien n\'est déduit ; les acomptes sont nommés et le service prévient', async () => {
    const f = await lire(`/api/v1/factures/${finale}`);
    const d = await lire(`/api/v1/devis/${devis}`);
    exiger(f.type_document === 'facture' && f.lignes.length === 1 && f.lignes[0].designation === 'Pose de carrelage' && f.lignes[0].quantite === d.lignes[0].quantite, `lignes : ${JSON.stringify(f.lignes)}`);
    exiger(JSON.stringify(f.lignes[0].prix_unitaire) === JSON.stringify(d.lignes[0].prix_unitaire), 'prix repris du devis');
    exiger(f.acomptes.length === 2 && f.acomptes.every((a) => a.etat === 'emise' && a.reference), `acomptes : ${JSON.stringify(f.acomptes)}`);
    exiger(typeof f.avertissement_acomptes === 'string' && f.avertissement_acomptes.length > 0, 'aucun avertissement');
    exiger((await texte(page, '#avertissement-acomptes')) === f.avertissement_acomptes, 'avertissement affiché');
    exiger((await page.locator('#factures-du-devis .acompte-lie').count()) === 2, 'acomptes nommés sur la fiche');
    exiger(!JSON.stringify(f.lignes).includes('Acompte'), 'une ligne d\'acompte a été reprise');
  });
  await page.evaluate(() => document.querySelector('#factures-du-devis')?.scrollIntoView());
  await p.golden(page, 'acompte-finale', [page.locator('#factures-du-devis .detail-fiche')]);
  await p.alors('le devis transformé ne reçoit plus d\'acompte, et l\'acompte nomme la facture du devis', async () => {
    const r = await envoyer(principal, 'POST', '/api/v1/acomptes', { id: crypto.randomUUID(), devis_id: devis });
    exiger(r.status() === 422 && (await r.json()).code === 'acompte_refuse', `acompte après transformation : ${r.status()}`);
    await ouvrirDevis();
    exiger((await page.locator('#demander-acompte').count()) === 0, 'geste encore proposé');
    const f = await lire(`/api/v1/factures/${acompte}`);
    exiger(f.finale && f.finale.id === finale && f.avertissement_acomptes === null, `finale : ${JSON.stringify(f.finale)}`);
  });
  await p.quand('je corrige le second acompte par un avoir, puis je l\'annule par un avoir total', async () => {
    const partiel = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${second}/avoirs/avertissement`, { avoir: partiel })) === 200, 'avertissement de l\'avoir');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${second}/avoirs`, { id: partiel, motif: 'Acompte ramené', lignes: [{ ligne: 0, quantite: '1' }] })) === 201, 'avoir sur l\'acompte');
    const total = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${second}/avoirs/avertissement`, { avoir: total })) === 200, 'avertissement de l\'annulation');
    const r = await envoyer(principal, 'POST', `/api/v1/factures/${second}/annulation`, { id: total, motif: 'Chantier reporté' });
    exiger(r.status() === 201, `annulation de l'acompte : ${r.status()} ${await r.text()}`);
  });
  await p.alors('l\'acompte annulé reste lisible, son avoir est au suivi, et il ne reçoit plus de paiement', async () => {
    const avoirs = (await lire('/api/v1/documents?type=avoir')).documents;
    exiger(avoirs.length === 2, `avoirs au suivi : ${avoirs.length}`);
    const f = await lire(`/api/v1/factures/${second}`);
    exiger(f.type_document === 'facture_acompte' && f.emission?.reference, 'acompte annulé illisible');
    const paiements = await lire(`/api/v1/factures/${second}/paiements`);
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${second}/paiements`, { id: crypto.randomUUID(), date: paiements.aujourd_hui, somme: '1', moyen: paiements.moyens[0].cle })) === 422, 'paiement sur un acompte annulé');
    // L'annulation ne retire rien de l'avertissement : le service ne calcule pas ce qui reste d'un acompte.
    const fin = await lire(`/api/v1/factures/${finale}`);
    exiger(fin.acomptes.length === 2 && typeof fin.avertissement_acomptes === 'string' && fin.avertissement_acomptes.length > 0, `facture du devis après l'annulation : ${JSON.stringify(fin.acomptes)}`);
  });
  await p.quand('je demande le lien de consultation de l\'acompte, mon client l\'ouvre et télécharge le fichier', async () => {
    const r = await envoyer(principal, 'POST', `/api/v1/factures/${acompte}/lien`, {});
    exiger(r.status() === 201 || r.status() === 200, `lien : ${r.status()}`);
    const pageClient = await ctxClient.newPage();
    await pageClient.goto(`${BASE}${(await r.json()).lien}`, { waitUntil: 'networkidle' });
    await pageClient.locator('#document-par-lien[data-etat="document"]').waitFor();
    const d = await lire('/api/v1/entreprise/dispositif');
    const mention = await pageClient.locator('#document-mention-dispositif').count();
    exiger((await texte(pageClient, '#document-reference')) === reference, 'référence du document consulté');
    exiger((await texte(pageClient, '#document-lignes')).includes('Acompte à la commande'), 'lignes du document consulté');
    const [telechargement] = await Promise.all([pageClient.waitForEvent('download'), pageClient.click('#telecharger-document')]);
    exiger(telechargement.suggestedFilename() === `facture-acompte-${reference}.pdf`, `nom du fichier : ${telechargement.suggestedFilename()}`);
    const recu = resolve(SORTIE, 'acompte-par-lien.pdf');
    await telechargement.saveAs(recu);
    exiger(readFileSync(recu).subarray(0, 5).toString() === '%PDF-', 'le fichier téléchargé n\'est pas un PDF');
    // La mention de non-certification suit le dispositif du pays : là où une facture la porte,
    // l'acompte la porte aussi (aucun moyen de la retirer : elle vient du service, pas de l'écran).
    const temoin = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: temoin, client_id: clientId, lignes: [ligneDe('Témoin', '1', '10')] })) === 201, 'facture témoin');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${temoin}/avertissement`)) === 200 && (await ecrire(principal, 'POST', `/api/v1/factures/${temoin}/emission`, { version: 1 })) === 200, 'émission du témoin');
    const rt = await envoyer(principal, 'POST', `/api/v1/factures/${temoin}/lien`, {});
    const pageTemoin = await ctxClient.newPage();
    await pageTemoin.goto(`${BASE}${(await rt.json()).lien}`, { waitUntil: 'networkidle' });
    await pageTemoin.locator('#document-par-lien[data-etat="document"]').waitFor();
    const mentionTemoin = await pageTemoin.locator('#document-mention-dispositif').count();
    exiger(mention === mentionTemoin, `mention de non-certification : acompte ${mention}, facture ${mentionTemoin}`);
    if (mention) exiger((await texte(pageClient, '#document-mention-dispositif')) === (await texte(pageTemoin, '#document-mention-dispositif')), 'mention différente de celle d\'une facture');
    exiger(!d.avertissement || mention === 1, 'pays à dispositif : mention absente du document consulté');
    await pageTemoin.close();
    await pageClient.close();
  });
  await p.alors('l\'export pour le comptable porte l\'acompte sous son type, avec son fichier', async () => {
    const jour = (await lire(`/api/v1/factures/${acompte}/paiements`)).aujourd_hui;
    const r = await principal.request.get(`${BASE}/api/v1/export-comptable?du=${jour}&au=${jour}`);
    exiger(r.status() === 200, `export : ${r.status()}`);
    const chemin = resolve(SORTIE, 'export-acompte.zip');
    writeFileSync(chemin, await r.body());
    let resume;
    try { resume = JSON.parse(execFileSync('python3', ['-I', RELIRE, chemin, '--resume'], { encoding: 'utf-8' })); } catch (e) { throw new Error(`relire-copie : ${(e.stdout ?? e.message).toString().trim()}`); }
    const lignes = resume.lignes.filter((l) => l.type === 'facture-acompte');
    exiger(lignes.length === 2, `lignes d'acompte : ${JSON.stringify(resume.lignes.map((l) => l.type))}`);
    exiger(lignes.every((l) => l.fichier.includes('facture-acompte') && resume.fichiers.includes(l.fichier) && l.motif_absence_fichier === ''), `fichiers : ${JSON.stringify(lignes.map((l) => l.fichier))}`);
  });
  await p.quand('je prépare une facture d\'acompte sans devis, depuis la page d\'une nouvelle facture', async () => {
    await page.goto(`${BASE}/app/factures/nouvelle/`, { waitUntil: 'networkidle' });
    await page.locator('#demander-acompte[data-devis="non"]').waitFor();
    await Promise.all([page.waitForURL('**/app/factures/modifier/?id=*'), page.click('#acompte')]);
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
  });
  await p.alors('un brouillon de facture d\'acompte s\'ouvre, sans devis, à rattacher à un client', async () => {
    const id = new URL(page.url()).searchParams.get('id');
    const f = await lire(`/api/v1/factures/${id}`);
    exiger(f.type_document === 'facture_acompte' && !f.devis_origine && f.etat === 'brouillon' && f.lignes.length === 0 && f.acomptes.length === 0 && f.finale === null, `brouillon : ${JSON.stringify(f)}`);
  });
  await p.quand('j\'ouvre la liste de mes factures', async () => {
    await page.goto(`${BASE}/app/factures/`, { waitUntil: 'networkidle' });
    await page.locator('#factures[data-etat="liste"]').waitFor();
  });
  await p.alors('les factures d\'acompte y sont nommées comme telles', async () => {
    const n = await page.locator('#factures .type-acompte').count();
    const attendu = (await lire('/api/v1/factures')).factures.filter((x) => x.type_document === 'facture_acompte').length;
    exiger(n === attendu && n >= 3, `acomptes nommés : ${n} sur ${attendu}`);
  });
  await p.alors('l\'écran ne décide ni du type ni d\'une déduction : le service refuse ce qu\'il n\'attend pas', async () => {
    exiger((await ecrire(principal, 'POST', '/api/v1/acomptes', { id: sansDevis, type_document: 'facture' })) === 400, 'type envoyé par l\'écran');
    exiger((await ecrire(principal, 'POST', '/api/v1/acomptes', { id: sansDevis, deduction: '1000' })) === 400, 'déduction envoyée par l\'écran');
    const f = await lire(`/api/v1/factures/${finale}`);
    exiger((await ecrire(principal, 'PUT', `/api/v1/factures/${finale}`, { version: f.version, type_document: 'facture_acompte' })) === 400, 'type changé par l\'écran');
    exiger((await ecrire(principal, 'PUT', `/api/v1/factures/${finale}`, { version: f.version, acomptes: [] })) === 400, 'liens écrits par l\'écran');
    exiger((await ecrire(principal, 'PUT', `/api/v1/factures/${finale}`, { version: f.version, avertissement_acomptes: null })) === 400, 'avertissement retiré par l\'écran');
    exiger((await lire(`/api/v1/factures/${finale}`)).type_document === 'facture', 'type changé');
  });
  await p.alors('un autre compte, sans pays choisi, ne se voit rien proposer et n\'atteint ni le devis ni les acomptes', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    exiger((await (await ctxB.request.get(`${BASE}/api/v1/acomptes/offre`)).json()).offert === false, 'type proposé sans pays');
    await pageB.goto(`${BASE}/app/factures/nouvelle/`, { waitUntil: 'networkidle' });
    await pageB.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    exiger((await pageB.locator('#demander-acompte').count()) === 0, 'geste montré sans pays');
    const r = await envoyer(ctxB, 'POST', '/api/v1/acomptes', { id: crypto.randomUUID() });
    exiger(r.status() === 422 && (await r.json()).code === 'acompte_non_offert', `acompte sans pays : ${r.status()}`);
    exiger((await ecrire(ctxB, 'POST', '/api/v1/acomptes', { id: crypto.randomUUID(), devis_id: devis })) !== 201, 'acompte sur le devis d\'un autre');
    exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${acompte}`)).status() === 404, 'lecture croisée');
    exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${acompte}/fichier`)).status() === 404, 'fichier croisé');
    exiger((await (await ctxB.request.get(`${BASE}/api/v1/factures`)).json()).factures.length === 0, 'la liste de B porte une facture');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await ctxClient.close();
  await navigateur.close();
}
process.exit(p.finir());
