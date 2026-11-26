// Chiffrer un devis (stories 4.4, 4.5, 4.6, 4.11) : FC-6, étape « chiffrer » ; FC-11, première
// moitié (un régime à interdictions : aucune taxe proposée ni calculée), quand le profil en a un. Joué sur deux comptes neufs
// du jeu d'essai (passés en C et D par parcours-suite.sh). Aucune monnaie, aucun taux, aucun
// traitement ni aucun prélèvement d'un pays n'est écrit ici : le parcours choisit le premier profil
// offert et lit ce que le service propose ; il compare l'écran à ce que le service rend. Mêmes trois
// angles que le banc : e2e, visuel (goldens du brouillon chiffré et de sa fiche), film.
import { BASE, MODE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('chiffrer', 'Chiffrer un devis (FC-6, FC-11) : prix, remises et traitements selon la règle de mon pays ; montants indicatifs calculés par le service (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR' });
const ctxB = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ecrire = async (ctx, methode, chemin, data) => (await ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data })).status();
const ligne = (n) => page.locator('.ligne-devis').nth(n - 1);
let regle = null;
let devisId = '';
try {
  await p.etantDonne('mon entreprise décrite, mon pays et mon régime choisis', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier du chiffrage' })) === 200, 'entreprise');
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    // 4.11 : les déclarations du profil, faites (elles déclenchent ses prélèvements ajoutés au dû).
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: profil.declarations.map((d) => d.id) })) === 200, 'réglage');
    regle = await (await principal.request.get(`${BASE}/api/v1/entreprise/regle-des-lignes`)).json();
    exiger(regle.pays_choisi && regle.monnaie, 'aucune monnaie');
  });
  await p.quand('je prépare un devis de deux lignes, l\'une avec un prix et une remise, l\'autre sans prix', async () => {
    await page.goto(`${BASE}/app/devis/nouveau/`, { waitUntil: 'networkidle' });
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    await page.click('#ajouter-ligne');
    await ligne(1).locator('.designation').fill('Pose de carrelage');
    await ligne(1).locator('.quantite').fill('2,5');
    await ligne(1).locator('.prix').fill('1500');
    await ligne(1).locator('.remise').fill('250');
    if (regle.traitements.length) await ligne(1).locator('.traitement').selectOption(regle.traitements[0].id);
    if (regle.natures.length) await ligne(1).locator('.nature').selectOption(regle.natures[0]);
    await page.click('#ajouter-ligne');
    await ligne(2).locator('.designation').fill('Conseil');
  });
  await p.alors('les traitements de taxe offerts à mon régime me sont proposés, sous leurs libellés', async () => {
    const offerts = regle.traitements.length ? (await ligne(1).locator('.traitement option').allInnerTexts()).slice(1) : [];
    exiger(JSON.stringify(offerts) === JSON.stringify(regle.traitements.map((t) => t.libelle)), `traitements : ${offerts.join(' | ')}`);
  });
  await p.alors('les prix se saisissent dans la monnaie de mon pays', async () => {
    exiger((await ligne(1).locator('.monnaie-ligne').innerText()).includes(regle.monnaie.code), 'monnaie non dite');
  });
  await p.quand('je déclare, s\'il y en a, une exclusion que la règle de mon pays permet, avec son motif', async () => {
    if (regle.exclusions.length) {
      await page.locator('#exclusions input.exclusion').first().check();
      await page.locator('#exclusions .motif-exclusion').first().fill('Attestation présentée par l\'acheteur');
    }
  });
  await page.locator('.ligne-devis').first().scrollIntoViewIfNeeded();
  await p.golden(page, 'chiffrer-saisie');
  await p.quand('j\'enregistre', async () => {
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#enregistrer')]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    devisId = new URL(page.url()).searchParams.get('id');
  });
  await p.alors('le prix et la remise sont écrits par le service selon la règle de mon pays ; la ligne sans prix est « non renseignée »', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    exiger(lu.lignes[0].prix_unitaire.unites_mineures === 1500 * 10 ** regle.monnaie.decimales, `prix : ${JSON.stringify(lu.lignes[0].prix_unitaire)}`);
    exiger((await texte(page, '.prix-lu')).endsWith(lu.lignes[0].prix_unitaire.affiche), 'prix affiché');
    exiger((await texte(page, '.remise-lue')).endsWith(lu.lignes[0].remise.affiche), 'remise affichée');
    exiger((await texte(page, '.prix-non-renseigne')) === 'Prix non renseigné', 'non renseigné');
    exiger(lu.lignes[1].prix_unitaire == null, 'la ligne sans prix porte un prix');
    exiger(lu.exclusions.length === (regle.exclusions.length ? 1 : 0), `exclusions : ${JSON.stringify(lu.exclusions)}`);
    if (regle.exclusions.length) exiger((await texte(page, '.exclusion-lue')).includes('Attestation présentée par l\'acheteur'), 'exclusion non montrée');
  });
  await p.alors('les montants ne sont pas calculés : l\'écran dit ce qui manque', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    exiger(lu.montants == null && lu.manquants.length > 0, `montants : ${JSON.stringify(lu.manquants)}`);
    exiger((await page.locator('#devis-manquants li').count()) === lu.manquants.length, 'ce qui manque n\'est pas dit');
  });
  await p.quand('je complète la seconde ligne et j\'enregistre', async () => {
    await page.goto(`${BASE}/app/devis/modifier/?id=${devisId}`, { waitUntil: 'networkidle' });
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    await ligne(2).locator('.prix').fill('300');
    if (regle.traitements.length) await ligne(2).locator('.traitement').selectOption(regle.traitements[regle.traitements.length - 1].id);
    if (regle.natures.length) await ligne(2).locator('.nature').selectOption(regle.natures[0]);
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#enregistrer')]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.alors('le service rend les montants, l\'écran les affiche tels quels, dits indicatifs', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    exiger(lu.montants && lu.indicatif, `montants : ${JSON.stringify(lu.manquants)}`);
    exiger((await texte(page, '#total-hors-taxe')) === lu.montants.total_hors_taxe.affiche, 'total hors taxe');
    exiger((await page.locator('.net-ligne').allInnerTexts()).join('|') === lu.montants.lignes.map((m) => m.affiche).join('|'), 'nets des lignes');
    exiger((await page.locator('.montant-taxe').count()) === lu.montants.taxes.length, 'taxes');
    if (lu.montants.total_toutes_taxes && lu.montants.taxes.length) exiger((await texte(page, '#total-toutes-taxes')) === lu.montants.total_toutes_taxes.affiche, 'total toutes taxes');
    exiger((await page.locator('#net-a-payer').count()) === (lu.montants.net_a_payer ? 1 : 0), 'net à payer');
  });
  await p.alors('les prélèvements calculés paraissent chacun sur sa ligne, sous le libellé du profil ; celui que vise mon exclusion n\'est pas calculé', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    // S4V1-E22 : l'exclusion déclarée retire du calcul le prélèvement qu'elle vise.
    const calcules = [...lu.montants.ajoutes_au_du, ...lu.montants.retenues].map((x) => x.id);
    for (const e of lu.exclusions) exiger(!calcules.includes(e.prelevement), `prélèvement exclu calculé : ${e.prelevement}`);
    const vus = await page.locator('.montant-prelevement').allInnerTexts();
    exiger(vus.join('|') === lu.montants.ajoutes_au_du.map((x) => x.montant.affiche).join('|'), `prélèvements : ${vus.join(' | ')}`);
    exiger((await page.locator('.libelle-prelevement').allInnerTexts()).join('|') === lu.montants.ajoutes_au_du.map((x) => x.libelle).join('|'), 'libellés des prélèvements');
    if (lu.montants.ajoutes_au_du.length) exiger((await texte(page, '#total-du')) === lu.montants.total_du.affiche, 'total dû');
  });
  await page.locator('#devis-montants').scrollIntoViewIfNeeded();
  await page.evaluate(() => document.querySelector('#devis-montants')?.scrollIntoView({ block: 'start' }));
  await p.golden(page, 'chiffrer-fiche');
  // 4.11 : un client dont la qualité déclenche une retenue (s'il y en a une au profil) : le net à
  // payer attendu paraît, distinct du total dû.
  const clientId = crypto.randomUUID();
  exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Office public', type: 'entreprise' })) === 201, 'client');
  const offre = await (await principal.request.get(`${BASE}/api/v1/clients/${clientId}/identifiants`)).json();
  if (offre.qualites_offertes.length) {
    await p.quand('je retire mon exclusion et je rattache un client dont la règle de mon pays prévoit une retenue', async () => {
      const ids = offre.types.length ? [{ type: offre.types[0].id, valeur: 'A1' }] : [];
      exiger((await ecrire(principal, 'PUT', `/api/v1/clients/${clientId}/identifiants`, { version: 1, identifiants: ids, qualites: offre.qualites_offertes.map((q) => q.id) })) === 200, 'qualités');
      const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
      const corps = { version: lu.version, client_id: clientId, lignes: lu.lignes.map((l) => ({ designation: l.designation, quantite: l.quantite, prix_unitaire: l.prix_unitaire ? { montant: l.prix_unitaire.saisie, monnaie: l.prix_unitaire.monnaie } : null, remise: l.remise ? { montant: l.remise.saisie, monnaie: l.remise.monnaie } : null, traitement: l.traitement?.id ?? null, operation: l.operation ?? null })), exclusions: [] };
      exiger((await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, corps)) === 200, 'rattacher');
      await page.reload({ waitUntil: 'networkidle' });
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    });
    await p.alors('le prélèvement que l\'exclusion retirait est de nouveau calculé et paraît sur sa ligne, puis le total dû ; le net à payer attendu paraît s\'il y a une retenue, distinct du total dû', async () => {
      const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
      exiger(lu.exclusions.length === 0, 'exclusion gardée');
      for (const e of regle.exclusions.slice(0, 1)) exiger(lu.montants?.ajoutes_au_du.some((x) => x.id === e.prelevement) || lu.montants?.retenues.some((x) => x.id === e.prelevement), `prélèvement non calculé : ${e.prelevement}`);
      // 4.11 à l'écran : chaque prélèvement ajouté au dû sur sa ligne, sous le libellé du profil, puis le total dû.
      if (regle.exclusions.length) exiger(lu.montants.ajoutes_au_du.length > 0, 'aucun prélèvement ajouté au dû');
      const vus = await page.locator('.montant-prelevement').allInnerTexts();
      exiger(vus.join('|') === lu.montants.ajoutes_au_du.map((x) => x.montant.affiche).join('|'), `prélèvements : ${vus.join(' | ')}`);
      exiger((await page.locator('.libelle-prelevement').allInnerTexts()).join('|') === lu.montants.ajoutes_au_du.map((x) => x.libelle).join('|'), 'libellés des prélèvements');
      if (lu.montants.ajoutes_au_du.length) exiger((await texte(page, '#total-du')) === lu.montants.total_du.affiche, 'total dû');
      exiger((await page.locator('#net-a-payer').count()) === (lu.montants?.net_a_payer ? 1 : 0), 'net à payer');
      if (lu.montants?.net_a_payer) exiger((await texte(page, '#net-a-payer')) === lu.montants.net_a_payer.affiche, 'net à payer affiché');
    });
    await page.evaluate(() => (document.querySelector('#net-a-payer') ?? document.querySelector('#devis-montants'))?.scrollIntoView({ block: 'center' }));
    await p.golden(page, 'chiffrer-net-a-payer');
  }
  if (MODE === 'e2e') {
    let versionAvant = 0;
    await p.quand('je saisis un prix plus fin que la monnaie, une remise au-delà du brut, ou en pourcentage', async () => {
      versionAvant = (await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json()).version;
      await page.goto(`${BASE}/app/devis/modifier/?id=${devisId}`, { waitUntil: 'networkidle' });
      await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      exiger((await ligne(1).locator('.prix').inputValue()) === '1500', 'prix non repris');
      await ligne(1).locator('.prix').fill(`1,${'0'.repeat(regle.monnaie.decimales)}1`);
      await page.click('#enregistrer');
      await page.locator('#brouillon-devis form [role="alert"]').waitFor();
      exiger((await texte(page, '#brouillon-devis form [role="alert"]')).includes('jamais arrondi'), 'trop fin');
      await ligne(1).locator('.prix').fill('100');
      await ligne(1).locator('.remise').fill('251');
      await page.click('#enregistrer');
      await page.locator('#brouillon-devis form [role="alert"]').filter({ hasText: 'brut' }).waitFor();
    });
    await p.alors('le service refuse, jamais n\'arrondit, et rien ne change en ligne', async () => {
      const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
      exiger(lu.version === versionAvant && lu.lignes[0].prix_unitaire.unites_mineures === 1500 * 10 ** regle.monnaie.decimales, 'changé');
      const total = await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: lu.version, total_hors_taxe: 1, lignes: [] });
      exiger(total === 400, `total envoyé par l'écran : ${total}`);
      const horsListe = await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: lu.version, lignes: [{ designation: 'x', quantite: '1', traitement: 'traitement_hors_du_profil' }] });
      exiger(horsListe === 400, `traitement hors de la liste : ${horsListe}`);
      const pourcentage = await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: lu.version, lignes: [{ designation: 'x', quantite: '1', prix_unitaire: { montant: '10', monnaie: regle.monnaie.code }, remise: { montant: '10 %', monnaie: regle.monnaie.code } }] });
      exiger(pourcentage === 400, `pourcentage : ${pourcentage}`);
      const flottant = await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: lu.version, lignes: [{ designation: 'x', quantite: '1', prix_unitaire: { montant: 12.5, monnaie: regle.monnaie.code } }] });
      exiger(flottant === 400, `nombre JSON : ${flottant}`);
    });
    // FC-11, première moitié : un régime à traitement imposé (sans taxe), s'il y en a un au profil.
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    for (const r of profil.regimes) {
      const v = (await (await principal.request.get(`${BASE}/api/v1/entreprise/pays-et-regime`)).json()).version;
      exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: v, pays: profil.code, regime: r.id, declarations: [] })) === 200, 'régime');
      const rg = await (await principal.request.get(`${BASE}/api/v1/entreprise/regle-des-lignes`)).json();
      if (!rg.impose || rg.facture_taxe) continue;
      await p.quand('je passe à un régime qui ne facture pas la taxe, et je relis mon devis', async () => {
        await page.goto(`${BASE}/app/devis/modifier/?id=${devisId}`, { waitUntil: 'networkidle' });
        await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
        exiger((await page.locator('.traitement').count()) === 0, 'un choix de taxe pour un régime à traitement imposé');
        if (rg.interdictions) exiger((await page.locator('#texte-libre-non-controle').count()) === 1, 'avertissement du texte libre absent');
        await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#enregistrer')]);
        await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
      });
      await p.alors('aucune ligne, aucun taux ni aucun montant de taxe ; un traitement envoyé est refusé', async () => {
        const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
        exiger(lu.montants && lu.montants.taxes.length === 0 && (await page.locator('.montant-taxe, #total-toutes-taxes').count()) === 0, `taxes : ${JSON.stringify(lu.montants)}`);
        const envoye = await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: lu.version, lignes: [{ designation: 'x', quantite: '1', traitement: regle.traitements[0]?.id ?? 'x' }] });
        exiger(envoye === 400, `traitement envoyé à un régime imposé : ${envoye}`);
      });
      break;
    }
    await p.quand('un autre compte lit mon devis chiffré', async () => {
      await connecter(await ctxB.newPage(), B);
      const r = await ctxB.request.get(`${BASE}/api/v1/devis/${devisId}`);
      exiger(r.status() === 404, `devis d'un autre : ${r.status()}`);
    });
    await p.alors('il reçoit la réponse d\'un devis absent', async () => {});
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
