// Tenir le registre des avoirs (story 6.8) : quand la règle du pays l'exige, la fiche d'une facture
// qui a des avoirs mène au registre ; une ligne par avoir émis, les colonnes de la règle dans son
// ordre, tirées des documents tels qu'ils ont été émis (un client renommé depuis n'y change rien),
// « non collectée » pour ce que le service ne collecte pas ; la période se choisit ; l'export
// structuré et l'export imprimable sont ceux du registre affiché. Un compte dont la règle n'exige pas
// de registre (ici : aucun pays choisi) ne se le voit pas proposer, et n'exporte rien ; un compte ne
// voit jamais les avoirs d'un autre. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par
// parcours-suite.sh). Aucune monnaie, aucun régime, aucun pays ni aucune colonne n'est écrit ici :
// tout est lu du service.
import { readFileSync } from 'node:fs';
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('registre-avoirs', 'Tenir le registre des avoirs (FR-058) : une ligne par avoir, colonnes de la règle du pays, période, exports identiques, non proposé sans exigence (360 px)');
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
const DATE = /\d{4}-\d{2}-\d{2}/;
let registre = null;
let periode = '';
// Le CSV du service : séparateur « ; », guillemets doublés ; relu ici case par case.
const casesDuCsv = (t) => {
  const lignes = [];
  let ligne = [];
  let c = '';
  let cite = false;
  const s = t.replace(/^﻿/, '');
  for (let i = 0; i < s.length; i += 1) {
    const x = s[i];
    if (cite) {
      if (x === '"' && s[i + 1] === '"') { c += '"'; i += 1; } else if (x === '"') cite = false; else c += x;
    } else if (x === '"') cite = true;
    else if (x === ';') { ligne.push(c); c = ''; } else if (x === '\n') { ligne.push(c); lignes.push(ligne); ligne = []; c = ''; } else if (x !== '\r') c += x;
  }
  if (c || ligne.length) { ligne.push(c); lignes.push(ligne); }
  return lignes;
};
try {
  await p.etantDonne('une facture émise à « Awa Essai », corrigée par deux avoirs, puis le client renommé', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier du registre', ville: 'Ville d\'essai' })) === 200, 'entreprise');
    const profil = (await lire('/api/v1/profils')).profils[0];
    let version = 1;
    let regle = null;
    for (const r of profil.regimes) {
      exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version, pays: profil.code, regime: r.id, declarations: [] })) === 200, 'réglage');
      version += 1;
      regle = await lire('/api/v1/entreprise/regle-des-lignes');
      if (regle.impose || regle.traitements.length) break;
    }
    exiger((await lire('/api/v1/avoirs/registre')).exige === true, 'la règle du profil livré n\'exige pas de registre : ce parcours n\'a plus d\'objet');
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise' })) === 201, 'client');
    const traitement = regle.impose ? null : regle.traitements[0].id;
    const prix = { montant: '1500', monnaie: regle.monnaie.code };
    const lignes = [{ designation: 'Pose de carrelage', quantite: '4', prix_unitaire: prix, traitement }, { designation: 'Déplacement', quantite: '1', prix_unitaire: prix, traitement }];
    exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id: facture, client_id: clientId, lignes })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
    for (const [ligne, motif] of [[0, 'Erreur de quantité'], [1, 'Déplacement "offert" ; geste']]) {
      const avoir = crypto.randomUUID();
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs/avertissement`, { avoir })) === 200, 'avertissement de l\'avoir');
      exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avoirs`, { id: avoir, motif, lignes: [{ ligne, quantite: '1' }] })) === 201, 'avoir');
    }
    exiger((await ecrire(principal, 'PUT', `/api/v1/clients/${clientId}`, { version: 1, nom: 'Nom Changé Depuis', type: 'entreprise' })) === 200, 'renommer');
  });
  await p.quand('j\'ouvre la facture, puis le registre des avoirs qu\'elle propose', async () => {
    await page.goto(`${BASE}/app/factures/fiche/?id=${facture}`, { waitUntil: 'networkidle' });
    await page.locator('#liste-avoirs').waitFor();
    await Promise.all([page.waitForURL('**/app/factures/registre-avoirs/'), page.click('#vers-registre-avoirs')]);
    await page.locator('#registre-avoirs[data-etat="fourni"]').waitFor();
    await page.locator('#registre').waitFor();
  });
  await p.alors('une ligne par avoir, les colonnes de la règle de mon pays dans son ordre, telles que le service les rend', async () => {
    periode = `du=${await page.inputValue('#registre-du')}&au=${await page.inputValue('#registre-au')}`;
    registre = await lire(`/api/v1/avoirs/registre?${periode}`);
    exiger(registre.exige && registre.lignes.length === 2 && registre.colonnes.length > 0, `registre : ${JSON.stringify(registre)}`);
    const entetes = (await page.locator('#registre thead th').allInnerTexts()).map((x) => x.trim());
    exiger(JSON.stringify(entetes) === JSON.stringify(registre.colonnes), `colonnes : ${entetes.join(' | ')}`);
    exiger((await page.locator('#registre .ligne-registre').count()) === 2, 'deux lignes');
    const cases = (await page.locator('#registre tbody td').allInnerTexts()).map((x) => x.trim());
    exiger(JSON.stringify(cases) === JSON.stringify(registre.lignes.flat().map((x) => x.trim())), 'les cases montrées ne sont pas celles du service');
  });
  await p.alors('il montre les documents tels qu\'ils ont été émis : le motif, l\'ancien nom du client, « non collectée » pour ce qui ne l\'est pas', async () => {
    const tout = registre.lignes.flat().join(' \n ');
    exiger(tout.includes('Erreur de quantité') && tout.includes('Déplacement "offert" ; geste'), `motifs : ${tout}`);
    exiger(!tout.includes('Nom Changé Depuis'), 'le registre suit la fiche du client, pas l\'instantané');
    exiger(tout.includes('Awa Essai'), `le client de l'instantané manque : ${tout}`);
    exiger(tout.includes('non collectée'), `aucune case « non collectée » : ${tout}`);
    exiger(!tout.includes(A) && !tout.includes(clientId) && !tout.includes(facture), 'le registre porte un identifiant interne ou l\'adresse du compte');
  });
  await p.golden(page, 'registre-avoirs', [page.locator('#registre tbody td').filter({ hasText: DATE }), page.locator('#registre-du'), page.locator('#registre-au')]);
  let csv = '';
  await p.quand('j\'exporte le registre de la période, en fichier structuré puis imprimable', async () => {
    const [dl] = await Promise.all([page.waitForEvent('download'), page.click('#registre-csv')]);
    exiger(dl.suggestedFilename().startsWith('registre-avoirs-') && dl.suggestedFilename().endsWith('.csv'), `nom : ${dl.suggestedFilename()}`);
    csv = readFileSync(await dl.path(), 'utf8');
    const [pdf] = await Promise.all([page.waitForEvent('download'), page.click('#registre-pdf')]);
    exiger(pdf.suggestedFilename().startsWith('registre-avoirs-') && pdf.suggestedFilename().endsWith('.pdf'), `nom : ${pdf.suggestedFilename()}`);
    exiger(readFileSync(await pdf.path()).subarray(0, 5).toString('latin1') === '%PDF-', 'le fichier imprimable n\'est pas un PDF');
    exiger((await page.locator('#registre-erreur').count()) === 0, 'erreur à l\'export');
  });
  await p.alors('le fichier structuré est le registre affiché, case pour case', async () => {
    const cases = casesDuCsv(csv);
    exiger(JSON.stringify(cases[0]) === JSON.stringify(registre.colonnes), `en-tête du fichier : ${JSON.stringify(cases[0])}`);
    exiger(JSON.stringify(cases.slice(1)) === JSON.stringify(registre.lignes), `lignes du fichier : ${JSON.stringify(cases.slice(1))}`);
  });
  await p.quand('je choisis une période sans avoir, puis une période à l\'envers', async () => {
    await page.fill('#registre-du', '2001-01-01');
    await page.fill('#registre-au', '2001-12-31');
    await page.click('#registre-afficher');
    await page.locator('#registre-vide').waitFor();
    await page.fill('#registre-du', '2002-01-01');
    await page.click('#registre-afficher');
    await page.locator('#registre-erreur').waitFor();
  });
  await p.alors('la première le dit vide, la seconde est refusée, la cause nommée ; une période à cheval sur deux années rend les mêmes lignes', async () => {
    exiger((await texte(page, '#registre-erreur')).trim().length > 0, 'refus sans texte');
    exiger((await principal.request.get(`${BASE}/api/v1/avoirs/registre?du=2026-13-01&au=2026-12-31`)).status() === 400, 'période mal formée');
    exiger((await principal.request.get(`${BASE}/api/v1/avoirs/registre/fichier?${periode}&forme=tableur`)).status() === 400, 'forme inconnue');
    const annee = Number(registre.du.slice(0, 4));
    const large = await lire(`/api/v1/avoirs/registre?du=${annee - 1}-07-01&au=${annee + 1}-06-30`);
    exiger(JSON.stringify(large.lignes) === JSON.stringify(registre.lignes), 'période à cheval');
  });
  const pageB = await ctxB.newPage();
  await p.quand('un autre compte, qui n\'a choisi aucun pays, ouvre le registre des avoirs', async () => {
    await connecter(pageB, B);
    await pageB.goto(`${BASE}/app/factures/registre-avoirs/`, { waitUntil: 'networkidle' });
    await pageB.locator('#registre-avoirs[data-etat="non-exige"]').waitFor();
  });
  await p.alors('il ne lui est pas proposé : rien de mes avoirs, aucun export ; sans session, rien du tout', async () => {
    exiger((await pageB.locator('#registre-non-exige').count()) === 1 && (await pageB.locator('#registre').count()) === 0 && (await pageB.locator('#registre-csv').count()) === 0, 'registre proposé sans exigence');
    const r = await (await ctxB.request.get(`${BASE}/api/v1/avoirs/registre`)).json();
    exiger(r.exige === false && r.lignes.length === 0 && r.colonnes.length === 0, `registre de l'autre compte : ${JSON.stringify(r)}`);
    for (const forme of ['csv', 'pdf']) {
      const x = await ctxB.request.get(`${BASE}/api/v1/avoirs/registre/fichier?${periode}&forme=${forme}`);
      exiger(x.status() === 422 && (await x.json()).code === 'registre_non_exige', `export ${forme} sans exigence : ${x.status()}`);
    }
    const anonyme = await navigateur.newContext(OPTIONS);
    exiger((await anonyme.request.get(`${BASE}/api/v1/avoirs/registre`)).status() === 401, 'registre sans session');
    exiger((await anonyme.request.get(`${BASE}/api/v1/avoirs/registre/fichier?${periode}&forme=csv`)).status() === 401, 'export sans session');
    await anonyme.close();
  });
  await p.golden(pageB, 'registre-non-exige');
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
