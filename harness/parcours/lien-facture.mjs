// Le lien de consultation d'une facture émise et de ses avoirs (story 5.7, ADR-019, voie 1 de V12) :
// le professionnel obtient le lien sur la fiche de la facture ; son client l'ouvre **sans compte**,
// dans une session isolée, voit la facture telle qu'elle a été émise et en télécharge le fichier (le
// même que la version à remettre, au bit près). Une facture corrigée depuis : la page dit combien
// d'avoirs existent, sans les montrer ; l'avoir a son propre lien. Un lien redemandé remplace
// l'ancien ; un lien retiré ne mène plus à rien. Le jeton ne quitte jamais le `#` de l'adresse ni le
// corps des demandes. Aucun pays, aucune monnaie, aucun régime n'est écrit ici : le parcours lit le
// premier profil offert. Visuel : goldens de la page du lien d'une facture (valable, avec avoir,
// retiré) et du bloc du lien sur la fiche.
import { readFileSync } from 'node:fs';
import { BASE, MODE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('lien-facture', 'Le client consulte et télécharge sa facture par un lien, sans compte (FR-045, FC-6) (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR' });
// Le client : une session isolée, sans compte ni cookie du professionnel.
const ctxClient = await navigateur.newContext({ ...OPTIONS, locale: 'fr-FR', acceptDownloads: true });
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
const ouvrirFacture = async () => {
  await page.goto(`${BASE}/app/factures/fiche/?id=${facture}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
  await page.locator('#liens-consultation').waitFor();
};
const UUID = /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/i;
const client = crypto.randomUUID();
const facture = crypto.randomUUID();
const brouillon = crypto.randomUUID();
const avoir = crypto.randomUUID();
const pageClient = await ctxClient.newPage();
// Tout ce que la page du client demande : adresses et réponses de consultation.
const adresses = [];
const consultations = [];
pageClient.on('request', (r) => adresses.push(r.url()));
pageClient.on('response', async (r) => {
  if (r.url().endsWith('/api/v1/public/document/consulter')) consultations.push({ statut: r.status(), entetes: r.headers(), corps: await r.text().catch(() => '') });
});
const ouvrirLien = async (lien, etat) => {
  await pageClient.goto('about:blank');
  await pageClient.goto(lien, { waitUntil: 'networkidle' });
  await pageClient.locator(`#document-par-lien[data-etat="${etat}"]`).waitFor();
};
const masques = () => [pageClient.locator('#document-reference'), pageClient.locator('#document-emis-le'), pageClient.locator('#document-valable'), pageClient.locator('#document-origine')];
/** Demande le lien de la ligne dite (0 : la facture ; 1 : son premier avoir) par l'écran ; rend l'adresse montrée. */
const obtenirParLEcran = async (rang) => {
  const ligne = page.locator('#liens-consultation .lien-consultation').nth(rang);
  await ligne.locator('.obtenir-lien-document').click();
  await ligne.locator('.lien-document').waitFor();
  return ligne.locator('.lien-document').inputValue();
};
let lienFacture = '';
let ancienLien = '';
let lienAvoir = '';
let reference = '';
try {
  await p.etantDonne('mon entreprise décrite, mon pays et un régime choisis, une facture émise à « Awa Essai », un brouillon de facture', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier du lien', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: client, nom: 'Awa Essai', type: 'entreprise' })) === 201, 'client');
    const traitement = regle.impose ? null : regle.traitements[0].id;
    const prix = { montant: '1500', monnaie: regle.monnaie.code };
    const lignes = [{ designation: 'Pose de carrelage', quantite: '4', unite: 'm²', prix_unitaire: prix, traitement }, { designation: 'Déplacement', quantite: '1', prix_unitaire: prix, traitement }];
    for (const id of [facture, brouillon]) exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id, client_id: client, echeance: '2099-12-31', lignes })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
    reference = (await lire(`/api/v1/factures/${facture}`)).emission.reference;
  });
  await p.alors('un brouillon de facture n\'a pas de lien : ni à l\'écran, ni par le service', async () => {
    await page.goto(`${BASE}/app/factures/fiche/?id=${brouillon}`, { waitUntil: 'networkidle' });
    await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
    exiger((await page.locator('#lien-facture').count()) === 0, 'bloc du lien sur un brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${brouillon}/lien`, {})) === 409, 'lien d\'un brouillon');
    exiger((await lire(`/api/v1/factures/${brouillon}/liens`)).liens.length === 0, 'liens d\'un brouillon');
  });
  await p.quand('j\'ouvre la facture émise et je demande son lien de consultation', async () => {
    await ouvrirFacture();
    exiger((await texte(page, '#liens-consultation')).includes('Aucun lien en cours'), 'un lien annoncé avant toute demande');
    lienFacture = await obtenirParLEcran(0);
  });
  await p.alors('j\'obtiens une adresse propre à cette facture, à transmettre, valable trente jours ; la remise est notée', async () => {
    exiger(new RegExp(`^${BASE}/app/lien/#document-[0-9a-f]{64}$`).test(lienFacture), `lien : ${lienFacture}`);
    const l = (await lire(`/api/v1/factures/${facture}/liens`)).liens;
    exiger(l.length === 1 && l[0].avoir === null && !l[0].perime, `liens : ${JSON.stringify(l)}`);
    const jours = Math.round((Date.parse(l[0].valable_jusqu_au) - Date.parse(l[0].cree_le.slice(0, 10))) / 86_400_000);
    exiger(jours >= 29 && jours <= 31, `durée du lien : ${jours} jours`);
    exiger(!JSON.stringify(l).includes(lienFacture.split('document-')[1]), 'la liste des liens rend le jeton');
    exiger((await texte(page, '#liens-consultation')).includes('Un lien est en cours'), 'lien en cours non annoncé');
  });
  await page.evaluate(() => document.querySelector('#lien-facture')?.scrollIntoView());
  await p.golden(page, 'lien-facture-fiche', [page.locator('.lien-document'), page.locator('.etat-lien'), page.locator('#lien-facture .note').last()]);
  await p.quand('mon client ouvre ce lien sur son téléphone, sans compte', async () => {
    await ouvrirLien(lienFacture, 'document');
  });
  await p.alors('il voit cette facture telle qu\'elle a été émise, et rien d\'autre : aucun identifiant, rien en cache', async () => {
    exiger((await texte(pageClient, '#document-reference')) === reference, 'référence');
    const lignes = await texte(pageClient, '#document-lignes');
    exiger(lignes.includes('Pose de carrelage') && lignes.includes('Déplacement'), `lignes : ${lignes}`);
    exiger((await texte(pageClient, '#document-client')) === 'Awa Essai' && (await texte(pageClient, '#document-entreprise')).includes('Atelier du lien'), 'parties');
    exiger((await pageClient.locator('#document-avoirs').count()) === 0, 'avoirs annoncés sur une facture sans avoir');
    exiger((await pageClient.locator('nav.barre-basse').isHidden()), 'barre de navigation montrée au client');
    const c = consultations.at(-1);
    exiger(c && c.statut === 200 && (c.entetes['cache-control'] ?? '').includes('no-store') && (c.entetes['x-robots-tag'] ?? '').includes('noindex'), 'en-têtes de la consultation');
    exiger(!UUID.test(c.corps) && !c.corps.includes(facture) && !c.corps.includes(client), 'la réponse porte un identifiant');
    exiger((await pageClient.locator('meta[name="robots"]').getAttribute('content')).includes('noindex'), 'page indexable');
  });
  await p.golden(pageClient, 'lien-facture-valable', masques());
  let recu = null;
  await p.quand('il télécharge le fichier de la facture', async () => {
    const [telechargement] = await Promise.all([pageClient.waitForEvent('download'), pageClient.click('#telecharger-document')]);
    await pageClient.locator('#document-pret').waitFor();
    exiger(telechargement.suggestedFilename() === `facture-${reference}.pdf`, `nom : ${telechargement.suggestedFilename()}`);
    recu = readFileSync(await telechargement.path());
  });
  await p.alors('c\'est le même fichier que ma version à remettre, au bit près', async () => {
    exiger(recu && recu.subarray(0, 5).toString() === '%PDF-', 'pas un PDF');
    const r = await principal.request.get(`${BASE}/api/v1/factures/${facture}/fichier`);
    exiger(Buffer.compare(Buffer.from(await r.body()), recu) === 0, 'le fichier du lien diffère de la version à remettre');
  });
  await p.alors('le jeton n\'est passé par aucune adresse : il reste après le « # » et dans le corps des demandes', async () => {
    const jeton = lienFacture.split('document-')[1];
    const fautives = adresses.filter((u) => u.split('#')[0].includes(jeton));
    exiger(fautives.length === 0, `jeton dans une adresse : ${fautives[0]}`);
    exiger((await ctxClient.cookies()).length === 0, 'un cookie posé chez le client');
  });
  await p.quand('je corrige la facture par un avoir, et mon client rouvre le même lien', async () => {
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs/avertissement`, { avoir })) === 200, 'avertissement de l\'avoir');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: avoir, motif: 'Erreur de quantité', lignes: [{ ligne: 0, quantite: '1' }] })) === 201, 'avoir');
    await ouvrirLien(lienFacture, 'document');
  });
  await p.alors('la facture est montrée inchangée, et la page dit qu\'un avoir existe, sans le montrer', async () => {
    exiger((await texte(pageClient, '#document-reference')) === reference, 'référence');
    exiger((await texte(pageClient, '#document-avoirs')).includes('Un avoir a été émis'), 'avoir non annoncé');
    exiger(!(await texte(pageClient, '#document-par-lien')).includes('Erreur de quantité'), 'le contenu de l\'avoir est montré');
  });
  await p.golden(pageClient, 'lien-facture-avec-avoir', masques());
  await p.quand('je demande le lien de l\'avoir, et mon client l\'ouvre', async () => {
    await ouvrirFacture();
    exiger((await page.locator('#liens-consultation .lien-consultation').count()) === 2, 'la facture et son avoir attendus');
    lienAvoir = await obtenirParLEcran(1);
    await ouvrirLien(lienAvoir, 'document');
  });
  await p.alors('il voit l\'avoir : la facture qu\'il corrige, son motif ; et peut en télécharger le fichier', async () => {
    exiger((await pageClient.locator('#document-par-lien').getAttribute('data-type')) === 'avoir', 'type du document');
    exiger((await texte(pageClient, '#document-origine')).includes(reference) && (await texte(pageClient, '#document-motif')) === 'Erreur de quantité', 'origine et motif');
    const [telechargement] = await Promise.all([pageClient.waitForEvent('download'), pageClient.click('#telecharger-document')]);
    const octets = readFileSync(await telechargement.path());
    const r = await principal.request.get(`${BASE}/api/v1/factures/${facture}/avoirs/fichier?avoir=${avoir}`);
    exiger(telechargement.suggestedFilename().startsWith('avoir-') && Buffer.compare(Buffer.from(await r.body()), octets) === 0, 'fichier de l\'avoir');
  });
  await p.quand('je redemande le lien de la facture', async () => {
    ancienLien = lienFacture;
    lienFacture = await obtenirParLEcran(0);
  });
  await p.alors('le nouveau lien ouvre la facture ; l\'ancien ne mène plus à rien', async () => {
    exiger(lienFacture !== ancienLien, 'le même lien a été rendu');
    await ouvrirLien(lienFacture, 'document');
    await ouvrirLien(ancienLien, 'introuvable');
    exiger(consultations.at(-1).statut === 404, 'ancien lien : statut');
  });
  await p.quand('je retire le lien de la facture', async () => {
    const ligne = page.locator('#liens-consultation .lien-consultation').first();
    await ligne.locator('.retirer-lien-document').click();
    await ligne.locator('.lien-retire').waitFor();
  });
  await p.alors('mon client ne voit plus rien de la facture, avec la même réponse qu\'un lien inconnu ; le lien de l\'avoir vaut toujours', async () => {
    await ouvrirLien(lienFacture, 'introuvable');
    const retire = consultations.at(-1);
    exiger((await pageClient.locator('#telecharger-document').count()) === 0 && !(await texte(pageClient, '#document-par-lien')).includes('Pose de carrelage'), 'la facture est encore montrée');
    await ouvrirLien(`${BASE}/app/lien/#document-${'0'.repeat(64)}`, 'introuvable');
    const inconnu = consultations.at(-1);
    exiger(retire.statut === 404 && inconnu.statut === 404 && retire.corps === inconnu.corps, 'un lien retiré répond autrement qu\'un inconnu');
    const f = await ctxClient.request.post(`${BASE}/api/v1/public/document/fichier`, { data: { jeton: lienFacture.split('document-')[1] } });
    exiger(f.status() === 404, `fichier d'un lien retiré : ${f.status()}`);
    await ouvrirLien(lienAvoir, 'document');
    await ouvrirLien(lienFacture, 'introuvable');
  });
  await p.golden(pageClient, 'lien-facture-retire', []);
  await p.alors('le lien d\'un devis s\'ouvre toujours sur la même page ; un lien de facture n\'y ouvre aucun devis', async () => {
    await pageClient.goto('about:blank');
    await pageClient.goto(`${BASE}/app/lien/#${'0'.repeat(64)}`, { waitUntil: 'networkidle' });
    await pageClient.locator('#devis-par-lien[data-etat="introuvable"]').waitFor();
    exiger((await texte(pageClient, 'h1')) === 'Votre devis', 'titre de la page du lien d\'un devis');
    const r = await ctxClient.request.post(`${BASE}/api/v1/public/devis/consulter`, { data: { jeton: lienAvoir.split('document-')[1] } });
    exiger(r.status() === 404, 'un jeton de consultation ouvre la route du devis');
  });
  await p.alors('un autre compte n\'obtient, ne retire ni ne voit les liens de ma facture (introuvable)', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    exiger((await ecrire(ctxB, 'POST', `/api/v1/factures/${facture}/lien`, {})) === 404, 'lien croisé');
    exiger((await ecrire(ctxB, 'DELETE', `/api/v1/factures/${facture}/lien?avoir=${avoir}`)) === 404, 'retrait croisé');
    exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${facture}/liens`)).status() === 404, 'liens croisés');
    const l = (await lire(`/api/v1/factures/${facture}/liens`)).liens;
    exiger(l.length === 1 && l[0].avoir === avoir, `mes liens ont changé : ${JSON.stringify(l)}`);
  });
  // Texte piégé (ADR-019, point 4) : hors du film, où il n'a rien à montrer.
  if (MODE !== 'film') {
    const piege = 'Remise <img src=x onerror="document.title=\'piege\'"> <b>convenue</b>';
    const second = crypto.randomUUID();
    await p.quand('un avoir porte un motif écrit comme du code, et mon client ouvre son lien', async () => {
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs/avertissement`, { avoir: second })) === 200, 'avertissement du second avoir');
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: second, motif: piege, lignes: [{ ligne: 1, quantite: '1' }] })) === 201, 'second avoir');
      await ouvrirFacture();
      await ouvrirLien(await obtenirParLEcran(2), 'document');
    });
    await p.alors('le motif est montré tel qu\'il a été écrit : un texte, rien qui s\'exécute', async () => {
      exiger((await texte(pageClient, '#document-motif')) === piege, `motif montré : ${await texte(pageClient, '#document-motif')}`);
      exiger((await pageClient.locator('#document-par-lien img, #document-par-lien b').count()) === 0, 'le motif a été lu comme du code');
      exiger(!(await pageClient.title()).includes('piege'), 'le motif s\'est exécuté');
    });
  }
} finally {
  await principal.close();
  await ctxClient.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
