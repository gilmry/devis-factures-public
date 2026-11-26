// Le document présentable d'un devis envoyé (stories 5.1 à 5.4, voie B de S8) : l'obtenir (PDF, sous
// son nom), l'imprimer (ouvert seul dans un nouvel onglet), le partager (un navigateur qui ne sait pas
// partager un fichier l'enregistre et le dit), l'envoyer au client par courriel depuis le service (le
// message part dans la file, le fichier en pièce jointe : aucun envoi réel dans le harnais, la file le
// garde « en attente »). Joué sur deux comptes neufs du jeu d'essai (passés en C et D par
// parcours-suite.sh). Aucune monnaie, aucun régime, aucun traitement ni aucune mention d'un pays n'est
// écrit ici : le parcours lit le premier profil offert. Visuel : golden de la section du document.
import { readFileSync } from 'node:fs';
import { BASE, OPTIONS, parcours, exiger, texte, csrf, attendre } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('documents', 'Le document d\'un devis envoyé : l\'obtenir, l\'imprimer, le partager, l\'envoyer par courriel (360 px)');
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
const ouvrirFiche = async (id) => {
  await page.goto(`${BASE}/app/devis/fiche/?id=${id}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
};
const avecAdresse = crypto.randomUUID();
const sansAdresse = crypto.randomUUID();
const devisId = crypto.randomUUID();
const devisSansAdresse = crypto.randomUUID();
const brouillonId = crypto.randomUUID();
let fichierDuService = null;
try {
  await p.etantDonne('mon entreprise décrite, mon pays et un régime choisis, deux clients (l\'un avec une adresse, l\'autre sans), trois devis', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier du document', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: avecAdresse, nom: 'Awa Essai', type: 'entreprise', adresse_electronique: 'awa@client.invalid' })) === 201, 'client avec adresse');
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: sansAdresse, nom: 'Moussa Essai', type: 'particulier' })) === 201, 'client sans adresse');
    const ligne = { designation: 'Pose de carrelage', quantite: '2,5', unite: 'm²', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement: regle.impose ? null : regle.traitements[0].id };
    for (const [id, client] of [[devisId, avecAdresse], [devisSansAdresse, sansAdresse], [brouillonId, avecAdresse]]) {
      exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id, client_id: client, validite: '2099-12-31', lignes: [ligne] })) === 201, 'brouillon');
    }
    for (const id of [devisId, devisSansAdresse]) exiger((await ecrire(principal, 'POST', `/api/v1/devis/${id}/envoi`, { version: 1 })) === 200, 'envoi');
  });
  await p.quand('j\'ouvre un brouillon', async () => {
    await ouvrirFiche(brouillonId);
  });
  await p.alors('il n\'a pas de document à remettre : ni à l\'écran, ni par le service', async () => {
    exiger((await page.locator('#obtenir-document').count()) === 0, 'geste du document sur un brouillon');
    exiger((await principal.request.get(`${BASE}/api/v1/devis/${brouillonId}/fichier`)).status() === 409, 'fichier d\'un brouillon');
  });
  await p.quand('j\'obtiens le document du devis envoyé', async () => {
    await ouvrirFiche(devisId);
    const [telechargement] = await Promise.all([page.waitForEvent('download'), page.click('#obtenir-document')]);
    await page.locator('#document-pret').waitFor();
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger(telechargement.suggestedFilename() === `devis-${lu.envoi.reference}.pdf`, `nom : ${telechargement.suggestedFilename()}`);
    fichierDuService = readFileSync(await telechargement.path());
  });
  await p.alors('c\'est un PDF, nommé d\'après sa référence, le même que celui du service, au bit près', async () => {
    exiger(fichierDuService && fichierDuService.subarray(0, 5).toString() === '%PDF-', 'pas un PDF');
    const r = await principal.request.get(`${BASE}/api/v1/devis/${devisId}/fichier`);
    exiger(r.headers()['content-type'] === 'application/pdf' && (r.headers()['cache-control'] ?? '').includes('no-store'), 'en-têtes');
    exiger(Buffer.compare(Buffer.from(await r.body()), fichierDuService) === 0, 'deux demandes, deux fichiers différents');
  });
  await page.evaluate(() => document.querySelector('#document-devis')?.scrollIntoView());
  await p.golden(page, 'devis-document');
  await p.quand('j\'imprime le document', async () => {
    const [onglet] = await Promise.all([principal.waitForEvent('page'), page.click('#imprimer-document')]);
    // Un navigateur sans lecteur de PDF (Chromium sans écran) enregistre le fichier de l'onglet au
    // lieu de l'afficher : l'onglet a bien reçu le document, seul.
    let recu = null;
    onglet.on('download', (d) => { recu = d; });
    await attendre(async () => onglet.url().startsWith('blob:') || recu !== null, `onglet du document : ${onglet.url()}`);
    if (recu) exiger(Buffer.compare(readFileSync(await recu.path()), fichierDuService) === 0, 'fichier de l\'onglet différent');
    if (!onglet.isClosed()) await onglet.close();
  });
  await p.alors('il s\'ouvre seul dans un nouvel onglet ; la fiche reste où elle était', async () => {
    exiger(page.url().includes(`/app/devis/fiche/?id=${devisId}`), 'la fiche a changé');
    exiger((await page.locator('#erreur-document').count()) === 0, 'erreur affichée');
  });
  // 5.2 @negative : le navigateur bloque l'ouverture de l'onglet.
  await p.quand('j\'imprime alors que le navigateur bloque les nouveaux onglets', async () => {
    await page.evaluate(() => { window.open = () => null; });
    await page.click('#imprimer-document');
    await page.locator('#erreur-document').waitFor();
  });
  await p.alors('l\'écran le dit, et propose d\'obtenir le fichier', async () => {
    exiger((await texte(page, '#erreur-document')).includes('bloqué'), 'message de blocage');
  });
  // 5.3 @happy et @security : le partage du téléphone reçoit UN fichier PDF, sous son nom, et aucun
  // lien ni texte (le partage est simulé : Chromium sans écran ne partage pas).
  await p.quand('je partage le fichier depuis un téléphone qui sait partager un fichier', async () => {
    await page.evaluate(() => {
      Object.defineProperty(navigator, 'canShare', { value: (d) => Array.isArray(d?.files), configurable: true });
      Object.defineProperty(navigator, 'share', {
        value: async (d) => { window.__partage = { cles: Object.keys(d).sort(), fichiers: d.files.map((f) => ({ nom: f.name, type: f.type, taille: f.size })) }; },
        configurable: true,
      });
    });
    await page.click('#partager-document');
    await page.locator('#document-partage').waitFor();
  });
  await p.alors('le partage reçoit le fichier du devis, seul, sans lien', async () => {
    const recu = await page.evaluate(() => window.__partage);
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger(JSON.stringify(recu.cles) === JSON.stringify(['files', 'title']), `clés du partage : ${recu.cles}`);
    exiger(recu.fichiers.length === 1 && recu.fichiers[0].nom === `devis-${lu.envoi.reference}.pdf` && recu.fichiers[0].type === 'application/pdf', `fichiers : ${JSON.stringify(recu.fichiers)}`);
    exiger(recu.fichiers[0].taille === fichierDuService.length, 'taille du fichier partagé');
  });
  // 5.3 @negative : le partage refermé sans rien choisir : rien n'est dit en erreur, rien n'est enregistré.
  await p.quand('je referme le partage sans rien choisir', async () => {
    await page.evaluate(() => {
      Object.defineProperty(navigator, 'share', { value: async () => { throw new DOMException('refermé', 'AbortError'); }, configurable: true });
    });
    let telecharge = false;
    const guetter = () => { telecharge = true; };
    page.on('download', guetter);
    await page.click('#partager-document');
    await page.locator('#partager-document:not([disabled])').waitFor();
    await page.waitForTimeout(1000);
    page.off('download', guetter);
    exiger(!telecharge, 'un fichier a été enregistré');
  });
  await p.alors('aucune erreur, aucun « transmis »', async () => {
    exiger((await page.locator('#erreur-document').count()) === 0 && (await page.locator('#document-partage').count()) === 0, 'message après un partage refermé');
  });
  // 5.3 @edge : un navigateur qui ne sait pas partager un fichier.
  await p.quand('je partage le fichier depuis un navigateur qui ne sait pas partager un fichier', async () => {
    await page.evaluate(() => { Object.defineProperty(navigator, 'canShare', { value: undefined, configurable: true }); });
    const [telechargement] = await Promise.all([page.waitForEvent('download'), page.click('#partager-document')]);
    exiger(Buffer.compare(readFileSync(await telechargement.path()), fichierDuService) === 0, 'fichier partagé différent');
  });
  await p.alors('le fichier est enregistré, et l\'écran le dit', async () => {
    await page.locator('#document-enregistre').waitFor();
    exiger((await texte(page, '#document-enregistre')).includes('.pdf'), 'nom du fichier');
  });
  await p.quand('j\'envoie le devis au client par courriel', async () => {
    await page.click('#envoyer-courriel');
    await page.locator('#remise-demandee').waitFor();
  });
  await p.alors('l\'envoi est demandé, à l\'adresse de la fiche ; il se voit, avec son état', async () => {
    const l = (await lire(`/api/v1/devis/${devisId}/remises`)).remises;
    exiger(l.length === 1 && l[0].envoye_a === 'awa@client.invalid', `remises : ${JSON.stringify(l)}`);
    await page.locator('#remises .remise').first().waitFor();
    exiger((await texte(page, '#remises')).includes('awa@client.invalid'), 'remise affichée');
  });
  // 5.4 @edge : le moment de l'envoi est un horodatage du service, en temps universel ; l'écran n'en
  // dit que le jour, comme le reste du service (`jourDe`), jamais une heure universelle prise pour
  // l'heure locale. Le harnais n'envoie aucun courriel : la remise « faite », tard le soir en temps
  // universel, est servie à l'écran par le banc, le temps de ce pas.
  await p.quand('un envoi est parti tard le soir, et je relis les envois', async () => {
    await page.route('**/api/v1/devis/*/remises', (route) => route.fulfill({ json: { remises: [
      { envoye_a: 'awa@client.invalid', demandee_le: '2026-11-20T23:29:00Z', etat: 'faite', faite_le: '2026-11-20T23:30:00Z' },
    ] } }));
    await page.click('#relire-remises');
    await page.locator('#remises .remise[data-etat="faite"] .remise-faite-le').waitFor();
  });
  await p.alors('l\'écran dit le jour de l\'envoi, sans heure', async () => {
    const dit = await texte(page, '#remises .remise-faite-le');
    await page.unroute('**/api/v1/devis/*/remises');
    await page.click('#relire-remises');
    await page.locator('#remises .remise[data-etat="en_attente"]').waitFor();
    exiger(dit === 'le 20 novembre 2026', `moment de l'envoi : ${dit}`);
    exiger(!/\d{1,2}[:h]\d{2}/.test(dit), `une heure est dite : ${dit}`);
  });
  // 5.4 @edge : en ligne seulement (T3) — sans réseau, rien n'est gardé pour plus tard.
  await p.quand('j\'envoie par courriel sans réseau', async () => {
    await principal.setOffline(true);
    await page.click('#envoyer-courriel');
    await page.locator('#erreur-remise').waitFor();
  });
  await p.alors('l\'écran dit que rien n\'est parti ; le réseau revenu, rien n\'est envoyé de plus', async () => {
    const dit = await texte(page, '#erreur-remise').catch(() => '');
    await principal.setOffline(false);
    exiger(dit.includes('Pas de réseau'), `message sans réseau : ${dit}`);
    await page.waitForTimeout(1500);
    exiger((await lire(`/api/v1/devis/${devisId}/remises`)).remises.length === 1, 'un envoi gardé puis rejoué');
  });
  await p.quand('j\'envoie par courriel un devis dont le client n\'a pas d\'adresse', async () => {
    await ouvrirFiche(devisSansAdresse);
    await page.click('#envoyer-courriel');
    await page.locator('#erreur-remise').waitFor();
  });
  await p.alors('rien ne part ; l\'écran m\'invite à renseigner l\'adresse sur la fiche du client', async () => {
    await page.locator('#renseigner-adresse').waitFor();
    exiger((await page.locator('#renseigner-adresse').getAttribute('href')).includes(sansAdresse), 'lien vers la fiche');
    exiger((await lire(`/api/v1/devis/${devisSansAdresse}/remises`)).remises.length === 0, 'une remise est partie');
  });
  await p.quand('un autre compte demande le document, ou l\'envoi, de mon devis', async () => {
    await connecter(await ctxB.newPage(), B);
  });
  await p.alors('il reçoit la réponse d\'un devis absent', async () => {
    exiger((await ctxB.request.get(`${BASE}/api/v1/devis/${devisId}/fichier`)).status() === 404, 'fichier croisé');
    exiger((await ecrire(ctxB, 'POST', `/api/v1/devis/${devisId}/remise`)) === 404, 'envoi croisé');
    exiger((await ctxB.request.get(`${BASE}/api/v1/devis/${devisId}/remises`)).status() === 404, 'remises croisées');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
