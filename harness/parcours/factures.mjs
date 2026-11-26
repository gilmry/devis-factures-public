// Les factures (stories 6.2, 6.1, 6.3) : FC-6, étapes « préparer » et « émettre ». Joué sur deux comptes
// neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucune monnaie, aucun taux ni aucun
// traitement d'un pays n'est écrit ici : le parcours choisit le premier profil offert et lit ce que le
// service propose (FIS1). Mêmes trois angles que le banc : e2e, visuel, film.
import { BASE, MODE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('factures', 'Mes factures (FC-6) : préparer une facture sans devis, l\'échéance au lieu de la validité (360 px)');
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
const hydrate = (composant) => page.locator(`astro-island[component-url*="${composant}"]:not([ssr])`).waitFor({ state: 'attached' });
// Une échéance passée, fixe : passée pour l'écran comme pour le service, et les goldens restent stables.
const hier = '2020-01-31';
let regle = null;
let clientId = '';
let factureId = '';
try {
  await p.etantDonne('mon entreprise décrite, mon pays et mon régime choisis, un client', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier des factures' })).status() === 200, 'entreprise');
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: [] })).status() === 200, 'réglage');
    regle = await (await principal.request.get(`${BASE}/api/v1/entreprise/regle-des-lignes`)).json();
    clientId = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Diallo', type: 'particulier' })).status() === 201, 'client');
  });
  await p.quand('j\'ouvre « Mes factures »', async () => {
    await page.goto(`${BASE}/app/factures/`, { waitUntil: 'networkidle' });
    await hydrate('ListeFactures');
    await page.locator('#factures[data-etat="vide"]').waitFor();
  });
  await p.alors('la liste m\'invite à préparer ma première facture', async () => {
    exiger((await texte(page, '#aucune-facture')).startsWith('Vous n\'avez encore aucune facture'), 'invitation absente');
  });
  await p.quand('je prépare une facture : mon client, une ligne à 1500, une échéance passée', async () => {
    await Promise.all([page.waitForURL('**/app/factures/nouvelle/'), page.click('#nouvelle-facture')]);
    await hydrate('BrouillonDevis');
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    await page.locator(`#client option[value="${clientId}"]`).waitFor({ state: 'attached' });
    await page.selectOption('#client', clientId);
    await page.click('#ajouter-ligne');
    await page.locator('.designation').first().fill('Pose de carrelage');
    await page.locator('.quantite').first().fill('2');
    await page.locator('.prix').first().fill('1500');
    if (!regle.impose && regle.traitements.length) await page.locator('.traitement').first().selectOption(regle.traitements[0].id);
    await page.fill('#validite', hier);
  });
  await p.alors('l\'écran m\'avertit que l\'échéance est passée, sans refuser', async () => {
    exiger((await texte(page, '#validite-passee')).startsWith('Cette date d\'échéance est déjà passée'), 'avertissement de l\'échéance');
    exiger((await texte(page, 'label[for="validite"]')).startsWith('À payer au plus tard le'), 'libellé de l\'échéance');
  });
  await p.golden(page, 'facture-nouvelle');
  await p.quand('j\'enregistre le brouillon', async () => {
    await Promise.all([page.waitForURL('**/app/factures/fiche/**'), page.click('#enregistrer')]);
    factureId = new URL(page.url()).searchParams.get('id') ?? '';
    await hydrate('FicheFacture');
    await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
  });
  await p.alors('le brouillon de facture est en ligne, sans référence ; ses montants, indicatifs, sont ceux du service', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/factures/${factureId}`)).json();
    exiger(lu.etat === 'brouillon' && lu.indicatif && lu.echeance === hier && lu.echeance_passee && lu.client.id === clientId, `facture : ${JSON.stringify(lu)}`);
    exiger(!('reference' in lu), 'un brouillon n\'a pas de référence');
    if (lu.montants) exiger((await texte(page, '#total-hors-taxe')) === lu.montants.total_hors_taxe.affiche, 'total hors taxe');
    else exiger((await page.locator('#facture-manquants').count()) === 1, 'ni montants ni manquants');
    await page.locator('#echeance-passee').waitFor();
    exiger((await (await principal.request.get(`${BASE}/api/v1/devis`)).json()).devis.length === 0, 'la facture est parmi les devis');
  });
  await p.golden(page, 'facture-fiche');

  if (MODE === 'e2e') {
    await p.quand('je la modifie : une échéance à venir', async () => {
      await Promise.all([page.waitForURL('**/app/factures/modifier/**'), page.click('#modifier')]);
      await hydrate('BrouillonDevis');
      await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      await page.fill('#validite', '2099-12-31');
      await Promise.all([page.waitForURL('**/app/factures/fiche/**'), page.click('#enregistrer')]);
      await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
    });
    await p.alors('la version suivante est en ligne, sans avertissement', async () => {
      const lu = await (await principal.request.get(`${BASE}/api/v1/factures/${factureId}`)).json();
      exiger(lu.version === 2 && lu.echeance === '2099-12-31' && !lu.echeance_passee, `facture : ${JSON.stringify(lu)}`);
      exiger((await page.locator('#echeance-passee').count()) === 0, 'avertissement resté');
    });
    await p.quand('j\'envoie une échéance impossible au service', async () => {});
    await p.alors('elle est refusée, avec le mot « échéance »', async () => {
      const r = await ecrire(principal, 'PUT', `/api/v1/factures/${factureId}`, { version: 2, echeance: '2026-02-30' });
      exiger(r.status() === 400 && JSON.stringify(await r.json()).includes('échéance'), `échéance : ${r.status()}`);
    });
    await p.quand('un autre compte tente de lire, modifier ou supprimer ma facture', async () => {
      await connecter(await ctxB.newPage(), B);
    });
    await p.alors('il reçoit la réponse d\'une facture absente, et sa liste est vide', async () => {
      exiger((await ctxB.request.get(`${BASE}/api/v1/factures/${factureId}`)).status() === 404, 'lecture croisée');
      exiger((await ecrire(ctxB, 'PUT', `/api/v1/factures/${factureId}`, { version: 2 })).status() === 404, 'modification croisée');
      exiger((await ecrire(ctxB, 'DELETE', `/api/v1/factures/${factureId}`, { version: 2 })).status() === 404, 'suppression croisée');
      exiger((await (await ctxB.request.get(`${BASE}/api/v1/factures`)).json()).factures.length === 0, 'liste croisée');
    });
  }
} finally {
  await ctxB.close();
  await principal.close();
  await navigateur.close();
}
process.exit(p.finir());
