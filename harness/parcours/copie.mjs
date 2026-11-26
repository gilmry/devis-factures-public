// Récupérer une copie structurée de ses données (story 1.5, FR-005, voie 2 de S11) : depuis « Mon
// compte », la copie de toutes mes données, une archive ZIP que le programme de test hors du service
// (`harness/relire-copie.py`) dit complète et relisible, et qui porte ce que j'ai saisi (client,
// brouillon, facture émise avec son fichier). Celle d'un autre compte n'en porte rien ; sans session,
// rien n'est rendu ; un téléchargement coupé est dit « pas complet », jamais « prêt ». Aucun pays,
// aucune monnaie, aucun régime n'est écrit ici : le parcours lit le premier profil offert. Visuel :
// golden de la section « Mes données », copie prête.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { BASE, OPTIONS, SORTIE, parcours, exiger, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const RELIRE = new URL('../relire-copie.py', import.meta.url).pathname;

const p = parcours('copie', 'Récupérer une copie structurée de ses données, complète et relisible hors du service (FR-005) (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR', acceptDownloads: true });
const ctxB = await navigateur.newContext(OPTIONS);
const ctxSans = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ecrire = async (ctx, methode, chemin, data) => (await ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data })).status();
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
/** Relit une archive avec le programme de test, hors du service : son résumé (ou une erreur nommée). */
const relire = (chemin) => {
  try {
    return JSON.parse(execFileSync('python3', ['-I', RELIRE, chemin, '--resume'], { encoding: 'utf-8' }));
  } catch (e) {
    throw new Error(`relire-copie : ${(e.stdout ?? e.message).toString().trim()}`);
  }
};
const client = crypto.randomUUID();
const facture = crypto.randomUUID();
const devis = crypto.randomUUID();
let resumeA = null;
try {
  await p.etantDonne('mon entreprise décrite, mon pays et un régime choisis, un client, une facture émise et un brouillon de devis à rattacher', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier de la copie', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    const ligne = { designation: 'Pose de carrelage', quantite: '2,5', unite: 'm²', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement: regle.impose ? null : regle.traitements[0].id };
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: facture, client_id: client, echeance: '2099-12-31', lignes: [ligne] })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: devis, lignes: [{ designation: 'Étude', quantite: '1' }] })) === 201, 'brouillon de devis');
  });
  await p.quand('je récupère une copie de mes données depuis « Mon compte »', async () => {
    await page.goto(`${BASE}/app/compte/`, { waitUntil: 'networkidle' });
    await page.locator('#mes-donnees').scrollIntoViewIfNeeded();
    const [telechargement] = await Promise.all([page.waitForEvent('download'), page.click('#recuperer-copie')]);
    await page.locator('#copie-prete').waitFor();
    exiger(/^copie-donnees-\d{4}-\d{2}-\d{2}\.zip$/.test(telechargement.suggestedFilename()), `nom : ${telechargement.suggestedFilename()}`);
    const chemin = resolve(SORTIE, 'copie-a.zip');
    await telechargement.saveAs(chemin);
    resumeA = relire(chemin);
  });
  await p.alors('l\'archive est complète et relisible hors du service, et porte ce que j\'ai saisi', async () => {
    exiger(resumeA && resumeA.format === 'devis-factures.copie' && resumeA.version_format === 1, `format : ${JSON.stringify(resumeA)}`);
    exiger(resumeA.entreprise === 'Atelier de la copie', 'entreprise absente');
    exiger(resumeA.clients.includes(client), 'client absent');
    exiger(resumeA.brouillons.includes(devis) && !resumeA.brouillons.includes(facture), 'brouillons');
    exiger(resumeA.documents_emis.length === 1 && resumeA.fichiers.length === 1 && resumeA.fichiers[0].startsWith('documents/facture-'), `documents : ${JSON.stringify(resumeA)}`);
    exiger((await page.locator('#copie-interrompue').count()) === 0, 'interruption affichée');
  });
  await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
  // Le message porte la date du jour (nom de l'archive) : masqué, sa présence est vérifiée plus haut.
  await p.golden(page, 'copie-prete', [page.locator('#copie-prete')]);
  await p.alors('la copie d\'un autre compte ne porte rien du mien', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    const r = await ctxB.request.get(`${BASE}/api/v1/compte/copie`);
    exiger(r.status() === 200 && r.headers()['content-type'] === 'application/zip' && (r.headers()['cache-control'] ?? '').includes('no-store'), `copie de B : ${r.status()}`);
    const chemin = resolve(SORTIE, 'copie-b.zip');
    writeFileSync(chemin, Buffer.from(await r.body()));
    const resumeB = relire(chemin);
    const de = (x) => [...x.clients, ...x.brouillons, ...x.documents_emis, ...x.paiements, ...x.prestations];
    const communs = de(resumeB).filter((id) => de(resumeA).includes(id));
    exiger(communs.length === 0, `la copie de B porte ${communs.join(', ')}`);
  });
  await p.alors('sans session, aucune copie n\'est rendue', async () => {
    exiger((await ctxSans.request.get(`${BASE}/api/v1/compte/copie`)).status() === 401, 'copie sans session');
  });
  await p.quand('le réseau coupe pendant le téléchargement', async () => {
    await page.reload({ waitUntil: 'networkidle' });
    await page.route('**/api/v1/compte/copie', (route) => route.abort('connectionreset'));
    await page.locator('#mes-donnees').scrollIntoViewIfNeeded();
    await page.click('#recuperer-copie');
    await page.locator('#copie-interrompue').waitFor();
  });
  await p.alors('la copie est dite « pas complète », jamais « prête »', async () => {
    exiger((await page.locator('#copie-prete').count()) === 0, 'copie dite prête');
    await page.unroute('**/api/v1/compte/copie');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await ctxSans.close();
  await navigateur.close();
}
process.exit(p.finir());
