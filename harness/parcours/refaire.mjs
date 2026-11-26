// Refaire un devis à partir d'un ancien (story 4.12, FC-2, étape « refaire un devis »). Depuis la
// fiche d'un devis envoyé, le professionnel en refait un : un nouveau brouillon s'ouvre, avec les
// mêmes lignes, sans client ni validité, ses montants calculés avec les règles du jour ; le devis
// d'origine ne change pas. Il rattache un client au nouveau brouillon. Après un changement de régime
// qui retire le traitement de la ligne, le brouillon refait le dit (golden). Rejouée, la demande ne
// crée rien de plus ; hors réseau, refaire n'est pas proposé ; un autre compte ne refait pas mon
// devis. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucun
// terme de pays : les régimes sont lus du service.
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('refaire', 'Refaire un devis à partir d\'un ancien (FC-2, 360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR' });
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ecrire = async (ctx, methode, chemin, data) => ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data });
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
const ouvrirFiche = async (id) => {
  await page.goto(`${BASE}/app/devis/fiche/?id=${id}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
};
// Refaire depuis la fiche ouverte : le nouveau brouillon s'ouvre ; rend son identifiant.
const refaireDepuisLaFiche = async () => {
  await Promise.all([page.waitForURL((u) => u.pathname === '/app/devis/fiche/' && u.searchParams.get('id') !== origine), page.click('#refaire')]);
  await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  return new URL(page.url()).searchParams.get('id');
};
const clientId = crypto.randomUUID();
const origine = crypto.randomUUID();
let ligne = null;
let profil = null;
let regimes = [];
const choisir = async (regime) => {
  const reglage = await lire('/api/v1/entreprise/pays-et-regime');
  exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: reglage.version, pays: profil.code, regime, declarations: [] })).status() === 200, `régime ${regime}`);
  return lire('/api/v1/entreprise/regle-des-lignes');
};
let offrant = null;
let sans = null;
let refait = '';
try {
  await p.etantDonne('mon entreprise décrite, un régime qui offre un traitement, un client, un devis envoyé', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier du modèle', ville: 'Ville d\'essai' })).status() === 200, 'entreprise');
    profil = (await lire('/api/v1/profils')).profils[0];
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: [] })).status() === 200, 'réglage');
    for (const r of profil.regimes) regimes.push({ id: r.id, regle: await choisir(r.id) });
    offrant = regimes.find((x) => !x.regle.impose && x.regle.traitements.length);
    sans = offrant && regimes.find((x) => x.regle.impose || !x.regle.traitements.some((t) => t.id === offrant.regle.traitements[0].id));
    exiger(offrant && sans, 'le profil n\'a pas deux régimes dont l\'un retire un traitement de l\'autre');
    await choisir(offrant.id);
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise' })).status() === 201, 'client');
    ligne = { designation: 'Pose de carrelage', quantite: '2,5', unite: 'm²', prix_unitaire: { montant: '1500', monnaie: offrant.regle.monnaie.code }, traitement: offrant.regle.traitements[0].id };
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: origine, client_id: clientId, validite: '2099-12-31', notes: 'Accès par la cour.', lignes: [ligne] })).status() === 201, 'brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${origine}/envoi`, { version: 1 })).status() === 200, 'envoi');
  });
  const avant = await lire(`/api/v1/devis/${origine}`);
  await p.quand('je refais ce devis depuis sa fiche', async () => {
    await ouvrirFiche(origine);
    refait = await refaireDepuisLaFiche();
  });
  await p.alors('un nouveau brouillon s\'ouvre : mêmes lignes et notes, sans client ni validité, sans référence ; ses montants sont ceux du jour', async () => {
    const lu = await lire(`/api/v1/devis/${refait}`);
    exiger(lu.etat === 'brouillon' && lu.a_rattacher && !lu.client && !lu.validite && !lu.envoi, `brouillon : ${JSON.stringify(lu)}`);
    exiger(lu.lignes.length === 1 && lu.lignes[0].designation === 'Pose de carrelage' && lu.notes === 'Accès par la cour.', 'lignes et notes reprises');
    exiger(lu.indicatif === true, 'montants calculés, indicatifs');
    exiger((await texte(page, '#devis-etat')).length > 0 && (await page.locator('#avertissements-refait').count()) === 0, 'rien à signaler');
  });
  await p.alors('le devis d\'origine ne change pas', async () => {
    const apres = await lire(`/api/v1/devis/${origine}`);
    exiger(JSON.stringify(apres) === JSON.stringify(avant), 'origine inchangée');
  });
  await p.quand('je rattache un client au nouveau brouillon', async () => {
    const lu = await lire(`/api/v1/devis/${refait}`);
    exiger((await ecrire(principal, 'PUT', `/api/v1/devis/${refait}`, { version: lu.version, client_id: clientId, notes: lu.notes, lignes: [ligne] })).status() === 200, 'rattacher');
    await ouvrirFiche(refait);
  });
  await p.alors('il a son client et ses montants, calculés selon la règle du jour', async () => {
    exiger((await texte(page, '#devis-client')) === 'Awa Essai', 'client rattaché');
    const lu = await lire(`/api/v1/devis/${refait}`);
    exiger((await texte(page, '#total-hors-taxe')) === lu.montants.total_hors_taxe.affiche, 'total hors taxe du jour');
  });
  await p.quand('je passe à un régime qui n\'offre plus le traitement de la ligne, et je refais le devis envoyé', async () => {
    await choisir(sans.id);
    await ouvrirFiche(origine);
    refait = await refaireDepuisLaFiche();
    await page.locator('#avertissements-refait').waitFor();
  });
  await p.alors('le nouveau brouillon dit ce qui n\'a pas été repris ; la ligne n\'a plus ce traitement', async () => {
    exiger((await page.locator('.avertissement-refait').count()) === 1, 'un avertissement');
    const lu = await lire(`/api/v1/devis/${refait}`);
    exiger(lu.lignes[0].traitement?.id !== offrant.regle.traitements[0].id, `traitement repris : ${JSON.stringify(lu.lignes[0].traitement)}`);
  });
  await page.evaluate(() => window.scrollTo(0, 0));
  await p.golden(page, 'refaire-avertissement', []);
  await p.alors('rouvert, le brouillon ne répète pas l\'avertissement', async () => {
    await page.reload({ waitUntil: 'networkidle' });
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    exiger((await page.locator('#avertissements-refait').count()) === 0, 'avertissement montré une fois');
  });
  await p.quand('la même demande arrive deux fois (double appui, réponse perdue)', async () => {
    const id = crypto.randomUUID();
    const n = (await lire('/api/v1/devis')).devis.length;
    const r1 = await ecrire(principal, 'POST', `/api/v1/devis/${origine}/refaire`, { id });
    const r2 = await ecrire(principal, 'POST', `/api/v1/devis/${origine}/refaire`, { id });
    exiger(r1.status() === 201 && r2.status() === 201, `statuts ${r1.status()} ${r2.status()}`);
    const liste = await lire('/api/v1/devis');
    const m = liste.devis.length;
    exiger(m === n + 1, `brouillons : ${n} puis ${m}`);
  });
  await p.alors('un seul brouillon de plus', async () => {});
  await p.quand('un autre compte demande à refaire mon devis', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    const r = await ecrire(ctxB, 'POST', `/api/v1/devis/${origine}/refaire`, { id: crypto.randomUUID() });
    exiger(r.status() === 404, `autre compte : ${r.status()}`);
  });
  await p.alors('le service répond qu\'il n\'existe pas, et rien n\'est écrit chez lui', async () => {
    const liste = await (await ctxB.request.get(`${BASE}/api/v1/devis`)).json();
    exiger(liste.devis.length === 0, 'aucun brouillon chez l\'autre compte');
  });
  await p.quand('je n\'ai plus de réseau, sur la fiche d\'un devis', async () => {
    await ouvrirFiche(origine);
    await principal.setOffline(true);
  });
  await p.alors('refaire un devis n\'est pas proposé : il se fait en ligne', async () => {
    await page.locator('#refaire-en-ligne-seulement').waitFor();
    exiger((await page.locator('#refaire').count()) === 0, 'refaire proposé sans réseau');
    await principal.setOffline(false);
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
