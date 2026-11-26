// Transformer un devis accepté en facture (story 6.1) : depuis la fiche du devis accepté, un geste ;
// la facture s'ouvre, avec le même client et les mêmes lignes ; le devis est « transformé » et ne se
// transforme plus. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par
// parcours-suite.sh). Aucune monnaie, aucun régime ni aucun pays n'est écrit ici : le parcours lit le
// premier profil offert. e2e seulement : aucun golden neuf (la fiche du devis porte des dates).
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('transformer', 'Transformer un devis accepté en facture (FR-050) : même client, mêmes lignes, devis transformé une fois (360 px)');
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
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
const clientId = crypto.randomUUID();
const devis = crypto.randomUUID();
let facture = '';
const ouvrirDevis = async () => {
  await page.goto(`${BASE}/app/devis/fiche/?id=${devis}`, { waitUntil: 'networkidle' });
  await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
};
try {
  await p.etantDonne('un devis envoyé à « Awa Essai », accepté', async () => {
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
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise' })) === 201, 'client');
    const traitement = regle.impose ? null : regle.traitements[0].id;
    const ligne = { designation: 'Pose de carrelage', quantite: '2', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement };
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: devis, client_id: clientId, validite: '2099-12-31', lignes: [ligne] })) === 201, 'brouillon');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis}/envoi`, { version: 1 })) === 200, 'envoi');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis}/reponse`, { version: 2, sens: 'accepte' })) === 200, 'acceptation');
  });
  await p.quand('j\'ouvre la fiche du devis accepté et je le transforme en facture', async () => {
    await ouvrirDevis();
    await page.locator('#transformer').waitFor();
    await Promise.all([page.waitForURL('**/app/factures/fiche/?id=*'), page.click('#transformer')]);
    await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
  });
  await p.alors('la facture s\'ouvre : même client, mêmes lignes, brouillon', async () => {
    exiger((await texte(page, '#facture-client')).includes('Awa Essai'), `client : ${await texte(page, '#facture-client')}`);
    exiger((await texte(page, '#facture-lignes')).includes('Pose de carrelage'), 'lignes');
    const id = new URL(page.url()).searchParams.get('id');
    facture = id;
    const f = await lire(`/api/v1/factures/${id}`);
    exiger(f.devis_origine === devis && f.etat === 'brouillon' && f.client.id === clientId && f.lignes.length === 1, `facture : ${JSON.stringify(f)}`);
  });
  await p.alors('le devis est « transformé en facture » et ne se transforme plus', async () => {
    await ouvrirDevis();
    await page.locator('#devis-converti').waitFor();
    exiger((await page.locator('#transformer').count()) === 0, 'bouton encore là');
    const d = await lire(`/api/v1/devis/${devis}`);
    exiger(d.etat === 'converti', `état : ${d.etat}`);
    const s = await ecrire(principal, 'POST', `/api/v1/devis/${devis}/facture`, { facture_id: crypto.randomUUID() });
    exiger(s === 422, `seconde transformation : ${s}`);
  });
  await p.alors('un autre compte ne transforme pas ce devis (introuvable)', async () => {
    const pageB = await ctxB.newPage();
    await connecter(pageB, B);
    const s = await ecrire(ctxB, 'POST', `/api/v1/devis/${devis}/facture`, { facture_id: crypto.randomUUID() });
    exiger(s === 404, `accès croisé : ${s}`);
  });

  // --- Story 6.3 : émettre la facture, puis la marquer envoyée ---------------------------------
  const ouvrirFacture = async () => {
    await page.goto(`${BASE}/app/factures/fiche/?id=${facture}`, { waitUntil: 'networkidle' });
    await page.locator('#fiche-facture[data-etat="fiche"]').waitFor();
  };
  await p.quand('j\'ouvre la facture et je demande à l\'émettre', async () => {
    await ouvrirFacture();
    await page.click('#emettre');
    await page.locator('#confirmer-emission').waitFor();
  });
  await p.alors('le service me montre d\'abord l\'avertissement que mon pays exige, sans rien émettre', async () => {
    const d = await lire('/api/v1/entreprise/dispositif');
    if (d.avertissement) exiger((await texte(page, '#avertissement-emission')) === d.avertissement, `avertissement : ${await texte(page, '#avertissement-emission')}`);
    else exiger((await page.locator('#avertissement-emission').count()) === 0, 'avertissement sans objet montré');
    exiger((await lire(`/api/v1/factures/${facture}`)).etat === 'brouillon', 'émise avant la confirmation');
  });
  await p.golden(page, 'facture-avertissement');
  await p.quand('je confirme l\'émission', async () => {
    await page.click('#confirmer-emission');
    await page.locator('#facture-reference').waitFor();
  });
  await p.alors('la facture est émise : sa référence, sa date, son contenu figé ; elle ne se modifie plus', async () => {
    const f = await lire(`/api/v1/factures/${facture}`);
    exiger(f.etat === 'emise' && f.emission && f.emission.reference && f.indicatif === false, `facture : ${JSON.stringify(f)}`);
    exiger((await texte(page, '#facture-reference')) === f.emission.reference, 'référence affichée');
    exiger((await page.locator('#modifier').count()) === 0 && (await page.locator('#supprimer').count()) === 0, 'gestes du brouillon encore là');
    const s = await ecrire(principal, 'PUT', `/api/v1/factures/${facture}`, { version: f.version });
    exiger(s === 409, `modification d'une facture émise : ${s}`);
    const r = await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: f.version });
    exiger(r === 409, `seconde émission : ${r}`);
  });
  await p.golden(page, 'facture-emise', [page.locator('#facture-reference'), page.locator('#facture-emise-le')]);
  await p.quand('je la marque envoyée', async () => {
    await page.click('#marquer-envoyee');
    await page.locator('#facture-envoyee').waitFor();
  });
  await p.alors('elle est « envoyée », et un autre compte ne l\'émet ni ne la marque (introuvable)', async () => {
    exiger((await lire(`/api/v1/factures/${facture}`)).etat === 'envoyee', 'état');
    for (const action of ['avertissement', 'emission', 'envoi']) {
      const s = await ecrire(ctxB, 'POST', `/api/v1/factures/${facture}/${action}`, { version: 3 });
      exiger(s === 404, `accès croisé ${action} : ${s}`);
    }
  });

  // --- Fusion de V8 (rendu, lien, refaire) et de V9 (factures) : le devis transformé et la facture ---
  await p.quand('je rouvre le devis transformé', async () => {
    await ouvrirDevis();
    await page.locator('#devis-converti').waitFor();
  });
  await p.alors('son document se fabrique toujours ; son lien ne se demande plus, comme celui d\'un devis accepté ; je peux le refaire', async () => {
    const f = await principal.request.get(`${BASE}/api/v1/devis/${devis}/fichier`);
    exiger(f.status() === 200 && (await f.body()).subarray(0, 5).toString() === '%PDF-', `fichier du devis transformé : ${f.status()}`);
    const l = await principal.request.fetch(`${BASE}/api/v1/devis/${devis}/lien`, { method: 'POST', headers: { 'X-DF-CSRF': await csrf(principal) } });
    exiger(l.status() === 409 && (await l.json()).message.includes('n\'attend plus de réponse'), `lien du devis transformé : ${l.status()}`);
    const refait = crypto.randomUUID();
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devis}/refaire`, { id: refait })) === 201, 'refaire le devis transformé');
    const r = await lire(`/api/v1/devis/${refait}`);
    exiger(r.etat === 'brouillon' && !r.client && r.lignes.length === 1, `brouillon refait : ${JSON.stringify(r)}`);
    exiger((await lire(`/api/v1/devis/${devis}`)).etat === 'converti', 'le devis transformé a changé');
  });
  await p.alors('la facture émise n\'est ni rendue, ni envoyée, ni refaite par les adresses d\'un devis (introuvable)', async () => {
    exiger((await principal.request.get(`${BASE}/api/v1/devis/${facture}/fichier`)).status() === 404, 'fichier de la facture');
    exiger((await principal.request.get(`${BASE}/api/v1/devis/${facture}/remises`)).status() === 404, 'remises de la facture');
    for (const [chemin, data] of [['remise', undefined], ['lien', undefined], ['refaire', { id: crypto.randomUUID() }]]) {
      const s = await ecrire(principal, 'POST', `/api/v1/devis/${facture}/${chemin}`, data);
      exiger(s === 404, `${chemin} de la facture : ${s}`);
    }
  });
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
