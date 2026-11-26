// Prestations habituelles (story 4.13) : FC-2, étape « ajouter une prestation ». Joué sur deux comptes
// neufs du jeu d'essai (passés en C et D par parcours-suite.sh). Aucune monnaie, aucun taux ni aucun
// traitement d'un pays n'est écrit ici : le parcours choisit le premier profil offert et lit ce que le
// service propose (FIS1). Mêmes trois angles que le banc : e2e, visuel (goldens de « Mes prestations »
// vide et fournie, et de la fiche du brouillon après l'ajout), film.
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('prestations', 'Mes prestations habituelles (FC-2) : les enregistrer une fois, les ajouter en un geste à un devis ; la ligne est une copie (360 px)');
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
const mesPrestations = async () => (await (await principal.request.get(`${BASE}/api/v1/prestations`)).json()).prestations;
const hydrate = (composant) => page.locator(`astro-island[component-url*="${composant}"]:not([ssr])`).waitFor({ state: 'attached' });
let regle = null;
let devisId = '';
let pose = null;
try {
  await p.etantDonne('mon entreprise décrite, mon pays et mon régime choisis, et aucune prestation', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier des prestations' })).status() === 200, 'entreprise');
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: 1, pays: profil.code, regime: profil.regimes[0].id, declarations: [] })).status() === 200, 'réglage');
    regle = await (await principal.request.get(`${BASE}/api/v1/entreprise/regle-des-lignes`)).json();
    exiger(regle.pays_choisi && regle.monnaie, 'aucune monnaie');
  });
  await p.quand('j\'ouvre « Mes prestations » depuis Mon compte', async () => {
    await page.goto(`${BASE}/app/compte/`, { waitUntil: 'networkidle' });
    await Promise.all([page.waitForURL('**/app/prestations/'), page.click('#mes-prestations')]);
    await hydrate('MesPrestations');
    await page.locator('#prestations[data-etat="vide"]').waitFor();
  });
  await p.alors('la liste m\'invite à enregistrer mes prestations habituelles', async () => {
    exiger((await texte(page, '#aucune-prestation')).startsWith('Vous n\'avez encore aucune prestation'), 'invitation absente');
  });
  await p.golden(page, 'prestations-vide');

  await p.quand('j\'enregistre une prestation sans désignation', async () => {
    await page.click('#ajouter');
    await page.click('#enregistrer');
  });
  await p.alors('l\'écran me dit que la désignation est obligatoire, et rien n\'est enregistré', async () => {
    exiger((await texte(page, '#refus')) === 'La désignation est obligatoire.', `refus : ${await texte(page, '#refus')}`);
    exiger((await mesPrestations()).length === 0, 'une prestation enregistrée');
  });
  await p.quand('j\'enregistre « Pose de carrelage », au mètre carré, à 1500, avec un traitement de taxe offert à mon régime', async () => {
    await page.fill('#designation', 'Pose de carrelage');
    await page.fill('#unite', 'm²');
    await page.fill('#prix', '1500');
    if (!regle.impose && regle.traitements.length) await page.selectOption('#traitement', regle.traitements[0].id);
    await page.click('#enregistrer');
    await page.locator('#annonce').waitFor();
  });
  await p.alors('elle est gardée, son prix dans la monnaie de mon pays, posée par le service', async () => {
    pose = (await mesPrestations())[0];
    exiger(pose && pose.designation === 'Pose de carrelage', 'prestation absente');
    exiger(pose.prix_unitaire.monnaie === regle.monnaie.code && pose.prix_unitaire.unites_mineures === 1500 * 10 ** regle.monnaie.decimales, `prix : ${JSON.stringify(pose.prix_unitaire)}`);
    exiger((await texte(page, '.prestation .detail-fiche')).startsWith(pose.prix_unitaire.affiche), 'prix non montré tel que le service l\'écrit');
  });
  await p.quand('j\'en enregistre une seconde, sans prix, et un texte piégé dans la désignation', async () => {
    await page.click('#ajouter');
    await page.fill('#designation', 'Plinthes <b>%_</b>');
    await page.click('#enregistrer');
    await page.locator('.prestation').nth(1).waitFor();
  });
  await p.alors('elle montre « Prix non renseigné », et le texte piégé est montré tel quel', async () => {
    const plinthes = page.locator('.prestation', { hasText: 'Plinthes' });
    exiger((await plinthes.locator('.detail-fiche').innerText()).startsWith('Prix non renseigné'), 'sans prix');
    exiger((await plinthes.locator('.nom-fiche').innerText()) === 'Plinthes <b>%_</b>' && (await page.locator('.prestation b').count()) === 0, 'texte piégé interprété');
  });
  await p.quand('je cherche « CARRELAGE »', async () => {
    await page.fill('#recherche', 'CARRELAGE');
    await page.locator('#prestations[data-cherche="CARRELAGE"]').waitFor();
  });
  await p.alors('seule la pose de carrelage est trouvée', async () => {
    exiger((await page.locator('.prestation').count()) === 1, 'recherche');
    await page.fill('#recherche', '');
    await page.locator('#prestations[data-cherche=""][data-etat="liste"]').waitFor();
    await page.locator('.prestation').nth(1).waitFor();
  });
  await p.golden(page, 'prestations-fournie');
  await p.quand('un autre compte cherche à lire ma prestation, ou à la supprimer', async () => {
    await connecter(await ctxB.newPage(), B);
  });
  await p.alors('il reçoit la réponse d\'une prestation absente, et sa liste est vide', async () => {
    exiger((await ctxB.request.get(`${BASE}/api/v1/prestations/${pose.id}`)).status() === 404, 'lecture croisée');
    exiger((await ecrire(ctxB, 'DELETE', `/api/v1/prestations/${pose.id}`, { version: 1 })).status() === 404, 'suppression croisée');
    exiger((await (await ctxB.request.get(`${BASE}/api/v1/prestations`)).json()).prestations.length === 0, 'liste croisée');
    exiger((await mesPrestations()).length === 2, 'mes prestations ont changé');
  });
  let envoi = 0;
  await p.quand('une monnaie est envoyée au service avec une prestation, quel que soit l\'écran', async () => {
    envoi = (await ecrire(principal, 'POST', '/api/v1/prestations', { id: crypto.randomUUID(), designation: 'x', prix_unitaire: '1', monnaie: regle.monnaie.code })).status();
  });
  await p.alors('elle est refusée : aucune monnaie ni aucun taux ne se saisit', async () => {
    exiger(envoi === 400, `monnaie envoyée : ${envoi}`);
  });

  await p.etantDonne('un brouillon de devis en ligne, d\'une ligne', async () => {
    devisId = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: devisId, lignes: [{ designation: 'Déplacement', quantite: '1' }] })).status() === 201, 'brouillon');
    await page.goto(`${BASE}/app/devis/fiche/?id=${devisId}`, { waitUntil: 'networkidle' });
    await hydrate('FicheDevis');
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.quand('j\'ajoute la pose de carrelage, quantité 2,5', async () => {
    await page.click('#ouvrir-ajout');
    await page.locator(`.choix-prestation[data-id="${pose.id}"]`).waitFor();
    await page.locator(`.choix-prestation[data-id="${pose.id}"] input`).check();
    await page.fill('#quantite-prestation', '2,5');
    await page.click('#ajouter-prestation');
    await page.locator('#annonce-ajout').waitFor();
  });
  await p.alors('une ligne est ajoutée en fin de brouillon, avec ses valeurs et ma quantité ; ses montants viennent du service', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    exiger(lu.version === 2 && lu.lignes.length === 2, `lignes : ${lu.lignes.length}, version ${lu.version}`);
    const l = lu.lignes[1];
    exiger(l.designation === 'Pose de carrelage' && l.quantite === '2.5' && l.unite === 'm²' && l.prix_unitaire.unites_mineures === pose.prix_unitaire.unites_mineures, `ligne : ${JSON.stringify(l)}`);
    exiger((await page.locator('#devis-lignes .ligne-lue').count()) === 2, 'ligne non montrée');
    exiger((await page.locator('#devis-lignes .ligne-lue').nth(1).locator('.prix-lu').innerText()).endsWith(l.prix_unitaire.affiche), 'prix de la ligne');
    if (lu.montants) exiger((await texte(page, '#total-hors-taxe')) === lu.montants.total_hors_taxe.affiche, 'total hors taxe');
    else exiger((await page.locator('#devis-manquants').count()) === 1, 'ni montants ni manquants');
  });
  await page.locator('#devis-lignes').scrollIntoViewIfNeeded();
  await p.golden(page, 'prestation-ajoutee');
  let second = 0;
  await p.quand('« ajouter » arrive une seconde fois depuis la même version (double appui)', async () => {
    second = (await ecrire(principal, 'POST', `/api/v1/devis/${devisId}/prestations`, { version: 1, prestation_id: pose.id, quantite: '1' })).status();
  });
  await p.alors('une seule ligne est ajoutée : le second ajout est un conflit', async () => {
    exiger(second === 409, `double appui : ${second}`);
    exiger((await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json()).lignes.length === 2, 'ligne de trop');
  });
  await p.quand('le brouillon change ailleurs pendant que j\'ajoute', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    exiger((await ecrire(principal, 'PUT', `/api/v1/devis/${devisId}`, { version: lu.version, lignes: lu.lignes.map((l) => ({ designation: l.designation, quantite: l.quantite, unite: l.unite })) })).status() === 200, 'modifié ailleurs');
    await page.click('#ouvrir-ajout');
    await page.locator(`.choix-prestation[data-id="${pose.id}"] input`).check();
    await page.click('#ajouter-prestation');
    await page.locator('#annonce-ajout').waitFor();
  });
  await p.alors('rien n\'est ajouté, l\'écran le dit et montre la version en ligne, relue avec ses montants', async () => {
    exiger((await texte(page, '#annonce-ajout')).startsWith('Ce devis a changé ailleurs'), `annonce : ${await texte(page, '#annonce-ajout')}`);
    exiger((await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json()).lignes.length === 2, 'ajout malgré le conflit');
  });
  await p.quand('je modifie puis supprime la prestation, et relis le brouillon', async () => {
    const lue = (await mesPrestations()).find((x) => x.id === pose.id);
    exiger((await ecrire(principal, 'PUT', `/api/v1/prestations/${pose.id}`, { version: lue.version, designation: 'Autre désignation' })).status() === 200, 'modification');
    exiger((await ecrire(principal, 'DELETE', `/api/v1/prestations/${pose.id}`, { version: lue.version + 1 })).status() === 204, 'suppression');
  });
  await p.alors('sa ligne ne change pas : c\'est une copie, pas un renvoi', async () => {
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    exiger(lu.lignes[1].designation === 'Pose de carrelage', `ligne : ${lu.lignes[1].designation}`);
  });
  let regimeChange = null;
  let retire = '';
  await p.quand('je garde une prestation à un traitement de taxe, puis je passe à un régime qui ne l\'offre pas', async () => {
    // Les régimes du profil, essayés tour à tour (lus du service : FIS1) : l'un offre un traitement,
    // un autre ne l'offre pas (régime à traitement imposé, ou liste sans lui).
    const profil = (await (await principal.request.get(`${BASE}/api/v1/profils`)).json()).profils[0];
    const choisir = async (regime) => {
      const reglage = await (await principal.request.get(`${BASE}/api/v1/entreprise/pays-et-regime`)).json();
      exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise/pays-et-regime', { version: reglage.version, pays: profil.code, regime, declarations: [] })).status() === 200, `régime ${regime}`);
      return (await principal.request.get(`${BASE}/api/v1/entreprise/regle-des-lignes`)).json();
    };
    const regles = [];
    for (const r of profil.regimes) regles.push({ id: r.id, regle: await choisir(r.id) });
    const offrant = regles.find((x) => !x.regle.impose && x.regle.traitements.length);
    const sans = offrant && regles.find((x) => x.regle.impose || !x.regle.traitements.some((t) => t.id === offrant.regle.traitements[0].id));
    exiger(offrant && sans, 'le profil n\'a pas deux régimes dont l\'un retire un traitement de l\'autre');
    await choisir(offrant.id);
    retire = offrant.regle.traitements[0].id;
    const x = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', '/api/v1/prestations', { id: x, designation: 'Conseil', traitement: offrant.regle.traitements[0].id })).status() === 201, 'prestation à traitement');
    await choisir(sans.id);
    const lu = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
    regimeChange = await ecrire(principal, 'POST', `/api/v1/devis/${devisId}/prestations`, { version: lu.version, prestation_id: x, quantite: '1' });
  });
  await p.alors('la ligne ajoutée ne reprend pas ce traitement (« non renseigné », ou celui que le régime impose : 4.5), et je suis prévenu', async () => {
    exiger(regimeChange.status() === 200, `ajout : ${regimeChange.status()}`);
    const corps = await regimeChange.json();
    const l = corps.devis.lignes.at(-1);
    exiger(corps.avertissements.length === 1, `avertissements : ${JSON.stringify(corps.avertissements)}`);
    exiger(l.designation === 'Conseil' && l.traitement?.id !== retire, `traitement repris : ${JSON.stringify(l.traitement)}`);
  });
  await p.quand('je n\'ai plus de réseau, sur la fiche du brouillon', async () => {
    await principal.setOffline(true);
  });
  await p.alors('l\'ajout d\'une prestation n\'est pas proposé : il se fait en ligne', async () => {
    await page.locator('#ajout-en-ligne-seulement').waitFor();
    exiger((await page.locator('#ouvrir-ajout').count()) === 0, 'ajout proposé sans réseau');
    await principal.setOffline(false);
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
