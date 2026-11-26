// La facture présentable et ses voies de remise (story 6.11, voie 1 de S10) : depuis la fiche d'une
// facture émise, l'obtenir (PDF, sous son nom, le même que celui du service au bit près), l'imprimer,
// l'envoyer au client par courriel depuis le service (le message part dans la file, le fichier en
// pièce jointe : aucun envoi réel dans le harnais). Un brouillon de facture n'a pas de document à
// remettre ; un autre compte ne l'obtient ni ne l'envoie (introuvable). Aucun pays, aucune monnaie,
// aucun régime n'est écrit ici : le parcours lit le premier profil offert. Visuel : golden de la
// section du document sur la fiche de la facture.
import { readFileSync } from 'node:fs';
import { BASE, OPTIONS, parcours, exiger, texte, csrf, attendre } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('facture-document', 'Le document d\'une facture émise : l\'obtenir, l\'imprimer, l\'envoyer par courriel, par les voies du devis (FR-040 à FR-043, défaut N10) (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR', acceptDownloads: true });
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ecrire = async (ctx, methode, chemin, data) => (await ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data })).status();
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
const ouvrirFacture = async (id) => {
  await page.goto(`${BASE}/app/factures/fiche/?id=${id}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
};
const client = crypto.randomUUID();
const facture = crypto.randomUUID();
const brouillon = crypto.randomUUID();
let fichierDuService = null;
try {
  await p.etantDonne('mon entreprise décrite, mon pays et un régime choisis, une facture émise à un client qui a une adresse, un brouillon de facture', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier de la facture', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: client, nom: 'Awa Essai', type: 'entreprise', adresse_electronique: 'awa@client.invalid' })) === 201, 'client');
    const ligne = { designation: 'Pose de carrelage', quantite: '2,5', unite: 'm²', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement: regle.impose ? null : regle.traitements[0].id };
    for (const id of [facture, brouillon]) exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id, client_id: client, echeance: '2099-12-31', lignes: [ligne] })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
  });
  await p.quand('j\'ouvre le brouillon de facture', async () => {
    await ouvrirFacture(brouillon);
  });
  await p.alors('il n\'a pas de document à remettre : ni à l\'écran, ni par le service', async () => {
    exiger((await page.locator('#obtenir-document').count()) === 0 && (await page.locator('#envoyer-courriel').count()) === 0, 'gestes du document sur un brouillon');
    exiger((await principal.request.get(`${BASE}/api/v1/factures/${brouillon}/fichier`)).status() === 409, 'fichier d\'un brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${brouillon}/remise`)) === 409, 'remise d\'un brouillon');
  });
  await p.quand('j\'obtiens le document de la facture émise', async () => {
    await ouvrirFacture(facture);
    await page.locator('#document-devis').waitFor();
    const [telechargement] = await Promise.all([page.waitForEvent('download'), page.click('#obtenir-document')]);
    await page.locator('#document-pret').waitFor();
    const lu = await lire(`/api/v1/factures/${facture}`);
    exiger(telechargement.suggestedFilename() === `facture-${lu.emission.reference}.pdf`, `nom : ${telechargement.suggestedFilename()}`);
    fichierDuService = readFileSync(await telechargement.path());
  });
  await p.alors('c\'est un PDF, nommé d\'après sa référence, le même que celui du service, au bit près', async () => {
    exiger(fichierDuService && fichierDuService.subarray(0, 5).toString() === '%PDF-', 'pas un PDF');
    const r = await principal.request.get(`${BASE}/api/v1/factures/${facture}/fichier`);
    exiger(r.headers()['content-type'] === 'application/pdf' && (r.headers()['cache-control'] ?? '').includes('no-store'), 'en-têtes');
    exiger(Buffer.compare(Buffer.from(await r.body()), fichierDuService) === 0, 'deux demandes, deux fichiers différents');
  });
  await page.evaluate(() => document.querySelector('#document-devis')?.scrollIntoView());
  await p.golden(page, 'facture-document');
  await p.quand('j\'imprime la facture', async () => {
    const [onglet] = await Promise.all([principal.waitForEvent('page'), page.click('#imprimer-document')]);
    let recu = null;
    onglet.on('download', (d) => { recu = d; });
    await attendre(async () => onglet.url().startsWith('blob:') || recu !== null, `onglet du document : ${onglet.url()}`);
    if (recu) exiger(Buffer.compare(readFileSync(await recu.path()), fichierDuService) === 0, 'fichier de l\'onglet différent');
    if (!onglet.isClosed()) await onglet.close();
  });
  await p.alors('elle s\'ouvre seule dans un nouvel onglet ; la fiche reste où elle était', async () => {
    exiger(page.url().includes(`/app/factures/fiche/?id=${facture}`), 'la fiche a changé');
    exiger((await page.locator('#erreur-document').count()) === 0, 'erreur affichée');
  });
  await p.quand('j\'envoie la facture au client par courriel', async () => {
    await page.click('#envoyer-courriel');
    await page.locator('#remise-demandee').waitFor();
  });
  await p.alors('l\'envoi est demandé et se lit, à l\'adresse de la fiche du client', async () => {
    const l = (await lire(`/api/v1/factures/${facture}/remises`)).remises;
    exiger(l.length === 1 && l[0].envoye_a === 'awa@client.invalid', `remises : ${JSON.stringify(l)}`);
    await page.locator('#remises .remise').first().waitFor();
    exiger((await texte(page, '#remises')).includes('awa@client.invalid'), 'remise affichée');
  });
  await p.alors('un autre compte n\'obtient, n\'envoie ni ne lit les envois de ma facture (introuvable)', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${facture}/fichier`)).status() === 404, 'fichier croisé');
    exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${facture}/remises`)).status() === 404, 'remises croisées');
    exiger((await ecrire(ctxB, 'POST', `/api/v1/factures/${facture}/remise`)) === 404, 'remise croisée');
    exiger((await lire(`/api/v1/factures/${facture}/remises`)).remises.length === 1, 'un envoi de plus');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
