// Deux appareils, je choisis ma version (story S1, décision N2, FR-007) : nouveau parcours de la doc
// vivante, hors des cinq flux du PRD. Deux onglets du même compte ouverts sur la même donnée, une
// fiche client puis un brouillon de devis, puis l'identité de l'entreprise : le second enregistrement
// montre les deux versions entières, et je garde l'une ou l'autre. Joué sur deux comptes neufs du jeu
// d'essai (passés en C et D). Mêmes trois angles que le banc : e2e, visuel (l'écran des deux
// versions), film.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const PIEGE = '<img src=x onerror=alert(1)>';

const p = parcours('deux-appareils', 'Deux appareils, je choisis ma version (N2) : les deux versions entières, je garde la mienne ou celle en ligne (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir();
const autre = await p.pageEnPlus(principal);
const ctxB = await navigateur.newContext(OPTIONS);
let alertes = 0;
page.on('dialog', async (d) => { alertes++; await d.dismiss(); });
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const api = async (methode, chemin, data) => {
  const r = await principal.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(principal) }, data });
  return r;
};
const ouvrirFormulaire = async (pg, url, pret) => {
  await pg.goto(url, { waitUntil: 'networkidle' });
  await pret(pg);
};
const clientPret = (pg) => attendre(async () => (await pg.locator('#formulaire-client').getAttribute('data-etat')) === 'saisie' && (await pg.locator('#nom').inputValue()) !== '', 'fiche non chargée');
const devisPret = (pg) => pg.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
let clientId = '';
let devisId = '';
try {
  await p.etantDonne('mon compte, une fiche client et un brouillon, ouverts sur deux appareils', async () => {
    await connecter(page, A);
    clientId = crypto.randomUUID();
    exiger((await api('POST', '/api/v1/clients', { id: clientId, nom: 'Atelier du Fleuve', type: 'entreprise', telephone: '00 11 22 33' })).status() === 201, 'client');
    devisId = crypto.randomUUID();
    exiger((await api('POST', '/api/v1/devis', { id: devisId, client_id: clientId, lignes: [{ designation: 'Pose', quantite: '1' }, { designation: 'Fourniture', quantite: '2' }] })).status() === 201, 'brouillon');
  });
  // --- Fiche client -----------------------------------------------------------------------------
  const urlClient = `${BASE}/app/clients/modifier/?id=${clientId}`;
  await p.quand('la fiche est modifiée sur l\'autre appareil pendant que je la modifie sur celui-ci', async () => {
    await ouvrirFormulaire(page, urlClient, clientPret);
    await ouvrirFormulaire(autre, urlClient, clientPret);
    await autre.fill('#telephone', '88 88 88 88');
    await Promise.all([autre.waitForURL('**/app/clients/fiche/?id=*'), autre.click('#enregistrer')]);
    await page.fill('#telephone', '99 99 99 99');
    await page.fill('#notes', 'Ma saisie : livrer le matin');
    await page.click('#enregistrer');
    await page.locator('#deux-versions').waitFor();
  });
  await p.alors('l\'écran me montre les deux versions entières, la mienne et celle en ligne', async () => {
    exiger((await texte(page, '#ma-version')).includes('99 99 99 99') && (await texte(page, '#ma-version')).includes('Ma saisie : livrer le matin'), 'ma version');
    exiger((await texte(page, '#version-en-ligne')).includes('88 88 88 88'), 'la version en ligne');
    exiger((await page.locator('#deux-versions dd.differe').count()) >= 2, 'ce qui diffère n\'est pas marqué');
  });
  await p.golden(page, 'deux-versions');
  if (MODE === 'e2e') {
    await p.quand('je reviens à ma saisie sans choisir', async () => {
      await page.click('#revenir-a-ma-saisie');
      await attendre(async () => (await page.locator('#deux-versions').count()) === 0, 'le choix reste ouvert');
    });
    await p.alors('rien n\'est enregistré, et ma saisie reste', async () => {
      exiger((await page.locator('#telephone').inputValue()) === '99 99 99 99', 'saisie perdue');
      const r = await (await principal.request.get(`${BASE}/api/v1/clients/${clientId}`)).json();
      exiger(r.telephone === '88 88 88 88' && r.version === 2, `en ligne : ${JSON.stringify(r)}`);
    });
    await p.quand('j\'enregistre de nouveau, et la fiche change une troisième fois pendant que je choisis', async () => {
      await page.click('#enregistrer');
      await page.locator('#deux-versions').waitFor();
      exiger((await api('PUT', `/api/v1/clients/${clientId}`, { version: 2, nom: 'Atelier du Fleuve', type: 'entreprise', telephone: '77 77 77 77' })).status() === 200, 'troisième version');
      await page.click('#garder-la-mienne');
      await attendre(async () => (await texte(page, '#version-en-ligne')).includes('77 77 77 77'), 'le choix n\'est pas proposé de nouveau');
    });
    await p.alors('le choix m\'est proposé à nouveau, avec la nouvelle version en ligne', async () => {});
  }
  await p.quand('je garde ma version', async () => {
    await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.click('#garder-la-mienne')]);
    await page.locator('#nom-du-client').waitFor();
  });
  await p.alors('elle est enregistrée à partir de la version en ligne, et devient la version en ligne', async () => {
    exiger((await texte(page, '#fiche-telephone')) === '99 99 99 99', 'ma version n\'est pas en ligne');
    exiger((await texte(page, '#fiche-notes')) === 'Ma saisie : livrer le matin', 'notes');
  });
  if (MODE === 'e2e') {
    await p.quand('une autre fois, je garde celle en ligne', async () => {
      await ouvrirFormulaire(page, urlClient, clientPret);
      await ouvrirFormulaire(autre, urlClient, clientPret);
      await autre.fill('#notes', PIEGE);
      await Promise.all([autre.waitForURL('**/app/clients/fiche/?id=*'), autre.click('#enregistrer')]);
      await page.fill('#telephone', '55 55 55 55');
      await page.click('#enregistrer');
      await page.locator('#deux-versions').waitFor();
      exiger(alertes === 0 && (await page.locator('#deux-versions img').count()) === 0, 'le texte piégé a eu un effet');
      await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.click('#garder-en-ligne')]);
      await page.locator('#nom-du-client').waitFor();
    });
    await p.alors('ma saisie est abandonnée, et rien ne change en ligne', async () => {
      exiger((await texte(page, '#fiche-telephone')) === '99 99 99 99' && (await texte(page, '#fiche-notes')) === PIEGE, 'la version en ligne a changé');
    });
    await p.quand('les deux versions sont identiques', async () => {
      await ouvrirFormulaire(page, urlClient, clientPret);
      await ouvrirFormulaire(autre, urlClient, clientPret);
      await Promise.all([autre.waitForURL('**/app/clients/fiche/?id=*'), autre.click('#enregistrer')]);
      await page.click('#enregistrer');
      await page.locator('#deux-versions').waitFor();
    });
    await p.alors('l\'écran le dit', async () => {
      exiger((await page.locator('#versions-identiques').count()) === 1, 'identiques non dit');
      await page.click('#revenir-a-ma-saisie');
    });
  }
  // --- Brouillon de devis : seules les lignes diffèrent -------------------------------------------
  const urlDevis = `${BASE}/app/devis/modifier/?id=${devisId}`;
  await p.quand('un brouillon est modifié ailleurs, seules ses lignes diffèrent', async () => {
    await ouvrirFormulaire(page, urlDevis, devisPret);
    await ouvrirFormulaire(autre, urlDevis, devisPret);
    await autre.locator('.ligne-devis').nth(1).locator('.monter').click();
    await Promise.all([autre.waitForURL('**/app/devis/fiche/?id=*'), autre.click('#enregistrer')]);
    await page.click('#ajouter-ligne');
    await page.locator('.ligne-devis').nth(2).locator('.designation').fill('Transport');
    await page.click('#enregistrer');
    await page.locator('#deux-versions').waitFor();
  });
  await p.alors('je vois les deux versions, la différence des lignes marquée', async () => {
    exiger((await texte(page, '#ma-version')).includes('Transport'), 'ma version');
    exiger((await page.locator('#deux-versions dd.differe').count()) === 2, 'seules les lignes diffèrent');
  });
  await p.quand('je garde ma version', async () => {
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#garder-la-mienne')]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.alors('le brouillon en ligne est le mien', async () => {
    const l = await page.locator('#devis-lignes .designation-lue').allInnerTexts();
    exiger(JSON.stringify(l) === JSON.stringify(['Pose', 'Fourniture', 'Transport']), `lignes : ${l.join(' | ')}`);
  });
  if (MODE === 'e2e') {
    // S1, complétée au Sprint 4 (S4V1-E2) : garder celle en ligne, sur le brouillon.
    await p.quand('le brouillon est modifié ailleurs, et je garde celle en ligne', async () => {
      await ouvrirFormulaire(page, urlDevis, devisPret);
      await ouvrirFormulaire(autre, urlDevis, devisPret);
      await autre.fill('#notes', 'Notes de l\'autre appareil');
      await Promise.all([autre.waitForURL('**/app/devis/fiche/?id=*'), autre.click('#enregistrer')]);
      await page.fill('#notes', 'Ma saisie, abandonnée');
      await page.click('#enregistrer');
      await page.locator('#deux-versions').waitFor();
      exiger((await texte(page, '#version-en-ligne')).includes('Notes de l\'autre appareil'), 'version en ligne du brouillon');
      await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#garder-en-ligne')]);
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    });
    await p.alors('ma saisie est abandonnée, et rien ne change en ligne', async () => {
      exiger((await texte(page, '#devis-notes')) === 'Notes de l\'autre appareil', 'la fiche ne montre pas la version en ligne');
      const r = await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json();
      exiger(r.notes === 'Notes de l\'autre appareil' && r.version === 4, `en ligne : ${JSON.stringify({ notes: r.notes, version: r.version })}`);
    });
    await p.quand('le brouillon est supprimé ailleurs pendant ma saisie', async () => {
      await ouvrirFormulaire(page, urlDevis, devisPret);
      const v = (await (await principal.request.get(`${BASE}/api/v1/devis/${devisId}`)).json()).version;
      exiger((await api('DELETE', `/api/v1/devis/${devisId}`, { version: v })).status() === 204, 'suppression ailleurs');
      await page.fill('#notes', 'Saisie à garder');
      await page.click('#enregistrer');
      await page.locator('#supprime-ailleurs').waitFor();
    });
    await p.alors('je le vois, et je choisis de le recréer', async () => {
      await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.click('#recreer')]);
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
      exiger((await texte(page, '#devis-notes')) === 'Saisie à garder', 'recréé sans ma saisie');
    });
    // --- L'identité de l'entreprise ---------------------------------------------------------------
    await p.quand('l\'identité de mon entreprise est modifiée sur les deux appareils', async () => {
      exiger((await api('PUT', '/api/v1/entreprise', { nom: 'Atelier' })).status() === 200, 'entreprise');
      await page.goto(`${BASE}/app/entreprise/`, { waitUntil: 'networkidle' });
      await autre.goto(`${BASE}/app/entreprise/`, { waitUntil: 'networkidle' });
      await page.locator('#entreprise[data-pret]').waitFor();
      await autre.locator('#entreprise[data-pret]').waitFor();
      await autre.fill('#ville', 'Ville de l\'autre appareil');
      await autre.click('#enregistrer');
      await autre.locator('#information').waitFor();
      await page.fill('#ville', 'Ma ville');
      await page.click('#enregistrer');
      await page.locator('#deux-versions').waitFor();
    });
    await p.alors('je vois les deux versions ; je garde celle en ligne, et rien ne change en ligne', async () => {
      exiger((await texte(page, '#version-en-ligne')).includes('Ville de l\'autre appareil'), 'version en ligne');
      await page.click('#garder-en-ligne');
      await attendre(async () => (await page.locator('#ville').inputValue()) === 'Ville de l\'autre appareil', 'la saisie n\'est pas remplacée par la version en ligne');
      const r = await (await principal.request.get(`${BASE}/api/v1/entreprise`)).json();
      exiger(r.identite.ville === 'Ville de l\'autre appareil' && r.version === 2, `en ligne : ${JSON.stringify(r)}`);
    });
    // S1, complétée au Sprint 4 (S4V1-E2) : garder ma version, sur l'identité de l'entreprise.
    await p.quand('l\'identité change encore ailleurs, et cette fois je garde ma version', async () => {
      await autre.fill('#ville', 'Troisième ville');
      await autre.click('#enregistrer');
      await attendre(async () => (await autre.locator('#entreprise').getAttribute('data-version')) === '3', 'l\'autre appareil n\'a pas enregistré');
      await page.fill('#ville', 'Ma ville, gardée');
      await page.click('#enregistrer');
      await page.locator('#deux-versions').waitFor();
      exiger((await texte(page, '#version-en-ligne')).includes('Troisième ville'), 'version en ligne');
      await page.click('#garder-la-mienne');
      await attendre(async () => (await page.locator('#deux-versions').count()) === 0 && (await page.locator('#entreprise').getAttribute('data-version')) === '4', 'ma version n\'est pas enregistrée');
    });
    await p.alors('elle est enregistrée à partir de la version en ligne, et devient la version en ligne', async () => {
      exiger((await page.locator('#ville').inputValue()) === 'Ma ville, gardée', 'ma saisie a été remplacée');
      const r = await (await principal.request.get(`${BASE}/api/v1/entreprise`)).json();
      exiger(r.identite.ville === 'Ma ville, gardée' && r.version === 4, `en ligne : ${JSON.stringify(r)}`);
    });
    await p.quand('un autre compte tente d\'écrire ma fiche depuis une version', async () => {
      await connecter(await ctxB.newPage(), B);
      const r = await ctxB.request.put(`${BASE}/api/v1/clients/${clientId}`, { headers: { 'X-DF-CSRF': await csrf(ctxB) }, data: { version: 1, nom: 'x', type: 'particulier' } });
      const corps = await r.text();
      exiger(r.status() === 404 && !corps.includes('en_ligne'), `réponse : ${r.status()} ${corps}`);
    });
    await p.alors('il ne reçoit jamais ma version en ligne', async () => {});
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
