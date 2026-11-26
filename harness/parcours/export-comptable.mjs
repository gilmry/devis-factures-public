// Exporter les factures d'une période pour son comptable (story 7.5, FR-063, ADR-020 ; parcours de
// référence FC-12, voie 2 de V12) : depuis « Mes factures », la page « Export pour le comptable » ;
// je choisis la période, je reçois l'archive, et le programme de test hors du service
// (`harness/relire-copie.py`) la dit complète et relisible : une ligne par facture et par avoir émis
// dans la période, leurs fichiers PDF, l'état de paiement déduit au jour de l'export, un nom de client
// qui commence par un signe de formule précédé d'une apostrophe ; ni devis ni brouillon. Une période
// de plus de 366 jours est refusée, la cause nommée ; l'export d'un autre compte ne porte rien du
// mien ; sans session, rien n'est rendu ; un téléchargement coupé est dit « pas complet », jamais
// « prêt ». Joué sur deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh).
// Aucun pays, aucune monnaie, aucun régime n'est écrit ici : tout est lu du service. Visuel : golden
// de la page, export prêt.
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { BASE, OPTIONS, SORTIE, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const RELIRE = new URL('../relire-copie.py', import.meta.url).pathname;

const p = parcours('export-comptable', 'Exporter les factures d\'une période pour son comptable (FR-063) : période, archive relue hors du service, refus nommé, rien d\'un autre compte (360 px)');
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
const NOM_CLIENT = '=Awa ; "Essai"';
const client = crypto.randomUUID();
const payee = crypto.randomUUID();
const corrigee = crypto.randomUUID();
const devis = crypto.randomUUID();
let jour = '';
let monnaie = '';
let resume = null;
try {
  await p.etantDonne('deux factures émises aujourd\'hui (l\'une payée en partie, l\'autre corrigée par un avoir), et un brouillon de devis', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier de l\'export', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    monnaie = regle.monnaie.code;
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: client, nom: NOM_CLIENT, type: 'entreprise' })) === 201, 'client');
    const traitement = regle.impose ? null : regle.traitements[0].id;
    const prix = { montant: '1500', monnaie };
    const lignes = [{ designation: 'Pose de carrelage', quantite: '4', prix_unitaire: prix, traitement }, { designation: 'Déplacement', quantite: '1', prix_unitaire: prix, traitement }];
    for (const f of [payee, corrigee]) {
      exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: f, client_id: client, lignes })) === 201, 'brouillon de facture');
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${f}/avertissement`)) === 200, 'avertissement');
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${f}/emission`, { version: 1 })) === 200, 'émission');
    }
    const paiements = await lire(`/api/v1/factures/${payee}/paiements`);
    exiger(paiements.emise && paiements.moyens.length > 0, `paiements : ${JSON.stringify(paiements)}`);
    jour = paiements.aujourd_hui;
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${payee}/paiements`, { id: crypto.randomUUID(), date: jour, somme: '1000', moyen: paiements.moyens[0].cle })) === 201, 'paiement');
    const avoir = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${corrigee}/avoirs/avertissement`, { avoir })) === 200, 'avertissement de l\'avoir');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${corrigee}/avoirs`, { id: avoir, motif: 'Déplacement offert', lignes: [{ ligne: 1, quantite: '1' }] })) === 201, 'avoir');
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: devis, lignes: [{ designation: 'Étude', quantite: '1' }] })) === 201, 'brouillon de devis');
  });
  await p.quand('depuis « Mes factures », j\'ouvre « Export pour le comptable »', async () => {
    await page.goto(`${BASE}/app/factures/`, { waitUntil: 'networkidle' });
    await Promise.all([page.waitForURL('**/app/factures/export-comptable/'), page.click('#vers-export-comptable')]);
    await page.locator('#export-comptable[data-etat="repos"]').waitFor();
  });
  await p.alors('la page propose une période (le mois précédent, entier) et dit la règle des montants', async () => {
    const [du, au] = [await page.inputValue('#export-du'), await page.inputValue('#export-au')];
    exiger(/^\d{4}-\d{2}-01$/.test(du) && /^\d{4}-\d{2}-\d{2}$/.test(au) && du < au && au < jour.slice(0, 8) + '01', `période proposée : ${du} ${au}`);
    exiger((await texte(page, '#export-comptable')).includes('366'), 'la borne de la période n\'est pas dite');
  });
  await p.quand('je choisis la journée d\'aujourd\'hui et je demande l\'export', async () => {
    await page.fill('#export-du', jour);
    await page.fill('#export-au', jour);
    const [telechargement] = await Promise.all([page.waitForEvent('download'), page.click('#exporter-periode')]);
    await page.locator('#export-pret').waitFor();
    exiger(telechargement.suggestedFilename() === `export-comptable-${jour}-${jour}.zip`, `nom : ${telechargement.suggestedFilename()}`);
    exiger((await texte(page, '#export-pret')).includes(`export-comptable-${jour}-${jour}.zip`), 'le nom du fichier n\'est pas dit');
    const chemin = resolve(SORTIE, 'export-a.zip');
    await telechargement.saveAs(chemin);
    resume = relire(chemin);
  });
  await p.alors('l\'archive est complète et relisible hors du service : une ligne par facture et par avoir, chacune avec son fichier', async () => {
    exiger(resume && resume.format === 'devis-factures.export-comptable' && resume.version_format === 1, `format : ${JSON.stringify(resume)}`);
    exiger(resume.periode.du === jour && resume.periode.au === jour && resume.etat_paiement_au === jour, `période : ${JSON.stringify(resume.periode)} ${resume.etat_paiement_au}`);
    const types = resume.lignes.map((l) => l.type).sort();
    exiger(JSON.stringify(types) === JSON.stringify(['avoir', 'facture', 'facture']), `types : ${types}`);
    exiger(resume.fichiers.length === 3 && resume.lignes.every((l) => resume.fichiers.includes(l.fichier) && l.motif_absence_fichier === ''), `fichiers : ${JSON.stringify(resume.fichiers)}`);
    exiger(resume.lignes.every((l) => l.date_emission === jour && l.monnaie === monnaie && /^\d+$/.test(l.decimales) && /^\d+$/.test(l.total_du) && /^\d+$/.test(l.total_hors_taxe)), 'montants : entiers, avec leur monnaie et leurs décimales');
    exiger(resume.lisezmoi.includes(jour), 'le texte d\'accompagnement ne dit pas la date de l\'état de paiement');
  });
  await p.alors('l\'état de paiement est celui d\'aujourd\'hui ; l\'avoir nomme sa facture ; le nom du client est neutralisé', async () => {
    const factures = resume.lignes.filter((l) => l.type === 'facture');
    const avoir = resume.lignes.find((l) => l.type === 'avoir');
    exiger(JSON.stringify(factures.map((l) => l.etat_paiement).sort()) === JSON.stringify(['non_payee', 'payee_en_partie']), `états : ${factures.map((l) => l.etat_paiement)}`);
    const corrigeeLigne = factures.find((l) => l.etat_paiement === 'non_payee');
    exiger(avoir.etat_paiement === '' && avoir.document_origine === corrigeeLigne.reference && Number(avoir.total_du) > 0 && Number(avoir.total_du) < Number(corrigeeLigne.total_du), `avoir : ${JSON.stringify(avoir)}`);
    exiger(resume.lignes.every((l) => l.client === `'${NOM_CLIENT}`), `client : ${resume.lignes.map((l) => l.client)}`);
    const tout = JSON.stringify(resume);
    exiger(!tout.includes(A) && !tout.includes(client) && !tout.includes(payee) && !tout.includes(devis), 'l\'export porte un identifiant interne ou l\'adresse du compte');
  });
  // Les deux dates et le nom du fichier portent la date du jour : masqués, vérifiés plus haut.
  await p.golden(page, 'export-comptable', [page.locator('#export-du'), page.locator('#export-au'), page.locator('#export-pret')]);
  await p.quand('je demande une période de 367 jours, puis une période à l\'envers', async () => {
    await page.fill('#export-du', '2027-01-01');
    await page.fill('#export-au', '2028-01-02');
    await page.click('#exporter-periode');
    await page.locator('#export-erreur').waitFor();
  });
  await p.alors('l\'export est refusé, la cause nommée ; 366 jours d\'une année bissextile sont acceptés, et rendent un export vide', async () => {
    exiger((await texte(page, '#export-erreur')).includes('366'), `refus : ${await texte(page, '#export-erreur')}`);
    exiger((await page.locator('#export-pret').count()) === 0, 'export dit prêt');
    exiger((await principal.request.get(`${BASE}/api/v1/export-comptable?du=${jour}&au=2000-01-01`)).status() === 400, 'période à l\'envers');
    exiger((await principal.request.get(`${BASE}/api/v1/export-comptable?du=2026-13-01&au=2026-12-31`)).status() === 400, 'période mal formée');
    exiger((await principal.request.get(`${BASE}/api/v1/export-comptable?du=${jour}`)).status() === 400, 'fin absente');
    const r = await principal.request.get(`${BASE}/api/v1/export-comptable?du=2028-01-01&au=2028-12-31`);
    exiger(r.status() === 200, `366 jours : ${r.status()}`);
    const chemin = resolve(SORTIE, 'export-vide.zip');
    writeFileSync(chemin, Buffer.from(await r.body()));
    const vide = relire(chemin);
    exiger(vide.lignes.length === 0 && vide.fichiers.length === 0, 'export vide');
  });
  await p.alors('l\'export d\'un autre compte, sur la même journée, ne porte rien du mien', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    const r = await ctxB.request.get(`${BASE}/api/v1/export-comptable?du=${jour}&au=${jour}`);
    exiger(r.status() === 200 && r.headers()['content-type'] === 'application/zip' && (r.headers()['cache-control'] ?? '').includes('no-store'), `export de B : ${r.status()}`);
    const chemin = resolve(SORTIE, 'export-b.zip');
    writeFileSync(chemin, Buffer.from(await r.body()));
    const resumeB = relire(chemin);
    exiger(resumeB.lignes.length === 0 && resumeB.fichiers.length === 0, `l'export de B porte ${JSON.stringify(resumeB.lignes)}`);
  });
  await p.alors('sans session, aucun export n\'est rendu ; l\'export ne s\'écrit pas (lecture seule)', async () => {
    exiger((await ctxSans.request.get(`${BASE}/api/v1/export-comptable?du=${jour}&au=${jour}`)).status() === 401, 'export sans session');
    const s = await ecrire(principal, 'POST', `/api/v1/export-comptable?du=${jour}&au=${jour}`);
    exiger(s === 404 || s === 405, `écriture : ${s}`);
  });
  await p.quand('le réseau coupe pendant le téléchargement', async () => {
    await page.reload({ waitUntil: 'networkidle' });
    await page.route('**/api/v1/export-comptable**', (route) => route.abort('connectionreset'));
    await page.fill('#export-du', jour);
    await page.fill('#export-au', jour);
    await page.click('#exporter-periode');
    await page.locator('#export-interrompu').waitFor();
  });
  await p.alors('l\'export est dit « pas complet », jamais « prêt »', async () => {
    exiger((await page.locator('#export-pret').count()) === 0, 'export dit prêt');
    await page.unroute('**/api/v1/export-comptable**');
  });
} finally {
  await principal.close();
  await ctxB.close();
  await ctxSans.close();
  await navigateur.close();
}
process.exit(p.finir());
