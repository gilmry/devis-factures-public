// Le client ouvre son devis par un lien (story 5.5), puis y répond avec un code (story 5.6) : FC-7. Le professionnel obtient
// le lien d'un devis envoyé depuis sa fiche ; le client l'ouvre **sans compte**, dans un contexte de
// navigateur à part (aucune session) : il voit ce devis, tel que l'envoi l'a figé, et rien d'autre ;
// la page se rouvre telle quelle ; un nouveau lien remplace l'ancien ; un devis annulé ne montre
// que son état. Joué sur deux comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh).
// Aucun terme de pays : le parcours lit le premier profil offert. e2e : ouverture sans compte ;
// visuel : goldens de la page du lien (envoyé, annulé, code demandé). Le code part dans la file des
// courriels (aucun envoi réel) : un guetteur de parcours-suite.sh le lit pour l'adresse du client
// (DF_PARCOURS_ADRESSE_E) et le dépose dans sortie/code-reponse.txt.
import { rmSync } from 'node:fs';
import { resolve } from 'node:path';
import { BASE, OPTIONS, SORTIE, parcours, exiger, texte, csrf, lienDuGuetteur } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
// L'adresse électronique du client des devis : celle où part le code (le guetteur la lit).
const CLIENT = process.env.DF_PARCOURS_ADRESSE_E || 'awa.essai@parcours.invalid';
const CODE = resolve(SORTIE, 'code-reponse.txt');

const p = parcours('lien', 'Le client ouvre son devis par un lien, sans compte, et y répond avec un code (FC-7, 360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR' });
const ctxClient = await navigateur.newContext(OPTIONS);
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
const clientId = crypto.randomUUID();
const devisId = crypto.randomUUID();
const devisAnnule = crypto.randomUUID();
const devisRefuse = crypto.randomUUID();
let lien = '';
let ancien = '';
const pageClient = await ctxClient.newPage();
// Chaque ouverture part d'une page vide : un lien ouvert après un autre est un vrai chargement.
const ouvrirLien = async (adresse, etat) => {
  await pageClient.goto('about:blank');
  await pageClient.goto(adresse, { waitUntil: 'networkidle' });
  await pageClient.locator(`#devis-par-lien[data-etat="${etat}"]`).waitFor();
};
try {
  await p.etantDonne('mon entreprise décrite, mon pays et un régime choisis, un client, trois devis envoyés', async () => {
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
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: clientId, nom: 'Awa Essai', type: 'entreprise', adresse_electronique: CLIENT })) === 201, 'client');
    const ligne = { designation: 'Pose de carrelage', quantite: '2,5', unite: 'm²', prix_unitaire: { montant: '1500', monnaie: regle.monnaie.code }, traitement: regle.impose ? null : regle.traitements[0].id };
    for (const id of [devisId, devisAnnule, devisRefuse]) {
      exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id, client_id: clientId, validite: '2099-12-31', notes: 'Accès par la cour.', lignes: [ligne] })) === 201, 'brouillon');
      exiger((await ecrire(principal, 'POST', `/api/v1/devis/${id}/envoi`, { version: 1 })) === 200, 'envoi');
    }
  });
  await p.quand('je demande le lien du devis depuis sa fiche', async () => {
    await ouvrirFiche(devisId);
    await page.click('#obtenir-lien');
    await page.locator('#lien-client').waitFor();
    lien = await page.locator('#lien-client').inputValue();
  });
  await p.alors('j\'obtiens une adresse propre à ce devis, le jeton après le #', async () => {
    exiger(lien.startsWith(`${BASE}/app/lien/#`) && /#[0-9a-f]{64}$/.test(lien), `lien : ${lien}`);
    exiger(!lien.includes(devisId) && !lien.includes(clientId), 'le lien ne porte aucun identifiant');
    exiger((await page.locator('#lien-sans-adresse').count()) === 0, 'client avec adresse : pas d\'avertissement');
  });
  await p.quand('mon client ouvre le lien sur son téléphone, sans compte', async () => {
    await ouvrirLien(lien, 'envoye');
  });
  await p.alors('il voit ce devis, tel que l\'envoi l\'a figé, et rien d\'autre', async () => {
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger((await texte(pageClient, '#lien-reference')) === lu.envoi.reference, 'référence');
    exiger((await texte(pageClient, '#lien-client')) === 'Awa Essai', 'client');
    exiger((await pageClient.locator('#lien-lignes li').count()) === 1, 'une ligne');
    exiger((await texte(pageClient, '#lien-total-hors-taxe')) === lu.montants.total_hors_taxe.affiche, 'total hors taxe');
    exiger((await pageClient.locator('.barre-basse:visible').count()) === 0, 'aucune navigation d\'un compte');
    exiger((await ctxClient.cookies()).every((c) => c.name !== 'df_session'), 'aucune session');
  });
  await pageClient.evaluate(() => window.scrollTo(0, 0));
  await p.golden(pageClient, 'lien-envoye', [pageClient.locator('#lien-emis-le'), pageClient.locator('#lien-reference')]);
  await p.alors('la page se rouvre telle quelle', async () => {
    await pageClient.reload({ waitUntil: 'networkidle' });
    await pageClient.locator('#devis-par-lien[data-etat="envoye"]').waitFor();
  });
  await p.quand('je redemande le lien', async () => {
    ancien = lien;
    await page.click('#obtenir-lien');
    // La page interdit l'évaluation de chaînes (CSP) : on relit le champ depuis le banc.
    for (let i = 0; i < 100 && (await page.locator('#lien-client').inputValue()) === ancien; i++) await page.waitForTimeout(100);
    lien = await page.locator('#lien-client').inputValue();
  });
  await p.alors('un nouveau lien ; l\'ancien ne s\'ouvre plus, le nouveau si', async () => {
    exiger(lien !== ancien, 'nouveau lien');
    await ouvrirLien(ancien, 'introuvable');
    await ouvrirLien(lien, 'envoye');
    // Un autre lien collé dans le même onglet (seul le # change) : l'ancien devis ne reste pas affiché.
    await pageClient.goto(`${BASE}/app/lien/#${'0'.repeat(64)}`);
    await pageClient.locator('#devis-par-lien[data-etat="introuvable"]').waitFor();
    exiger((await pageClient.locator('#lien-lignes').count()) === 0, 'rien de l\'ancien devis');
    await ouvrirLien(`${BASE}/app/lien/#${'0'.repeat(64)}`, 'introuvable');
    await ouvrirLien(`${BASE}/app/lien/`, 'sans_lien');
  });
  await p.quand('le lien d\'un devis que j\'annule ensuite est ouvert', async () => {
    await ouvrirFiche(devisAnnule);
    await page.click('#obtenir-lien');
    await page.locator('#lien-client').waitFor();
    const l = await page.locator('#lien-client').inputValue();
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisAnnule}/annulation`, { version: 2, confirmation: true })) === 200, 'annulation');
    await ouvrirLien(l, 'annule');
  });
  await p.alors('le client voit l\'état seul, le contenu n\'est plus montré', async () => {
    exiger((await pageClient.locator('#lien-etat').count()) === 1 && (await pageClient.locator('#lien-lignes').count()) === 0, 'état seul');
    exiger((await ecrire(principal, 'POST', `/api/v1/devis/${devisAnnule}/lien`)) === 409, 'aucun lien neuf d\'un devis annulé');
  });
  await pageClient.evaluate(() => window.scrollTo(0, 0));
  await p.golden(pageClient, 'lien-annule', [pageClient.locator('#lien-emis-le'), pageClient.locator('#lien-reference')]);
  // --- Story 5.6 : répondre avec le code reçu par courriel ------------------------------------
  const demanderCode = async () => {
    rmSync(CODE, { force: true });
    await pageClient.click('#demander-code');
    await pageClient.locator('#code-envoye').waitFor();
    return lienDuGuetteur('code-reponse.txt');
  };
  let code = '';
  await p.quand('mon client demande un code depuis la page du lien', async () => {
    await ouvrirLien(lien, 'envoye');
    code = await demanderCode();
  });
  await p.alors('le code lui parvient, à l\'adresse que porte le devis', async () => {
    exiger(/^[0-9]{6}$/.test(code), `code : ${code}`);
  });
  await pageClient.locator('#repondre-par-lien').scrollIntoViewIfNeeded();
  await p.golden(pageClient, 'lien-code', []);
  await p.quand('il saisit un code faux', async () => {
    await pageClient.fill('#code', code === '000000' ? '111111' : '000000');
    await pageClient.click('#accepter-devis');
    await pageClient.locator('#refus-reponse').waitFor();
  });
  await p.alors('le service le refuse et dit combien d\'essais restent ; rien ne change', async () => {
    exiger((await texte(pageClient, '#refus-reponse')).includes('4 essais'), 'essais restants');
    exiger((await lire(`/api/v1/devis/${devisId}`)).etat === 'envoye', 'devis inchangé');
  });
  await p.quand('il saisit le bon code et accepte', async () => {
    await pageClient.fill('#code', code);
    await pageClient.click('#accepter-devis');
    await pageClient.locator('#devis-par-lien[data-etat="accepte"]').waitFor();
  });
  await p.alors('le devis est accepté, une seule fois ; je vois « accepté par le lien »', async () => {
    exiger((await pageClient.locator('#reponse-merci').count()) === 1 && (await pageClient.locator('#repondre-par-lien').count()) === 0, 'merci, plus de réponse');
    const lu = await lire(`/api/v1/devis/${devisId}`);
    exiger(lu.etat === 'accepte' && lu.envoi.reponse.par_le_lien === true, `devis : ${JSON.stringify(lu.envoi)}`);
    await ouvrirFiche(devisId);
    await page.locator('#reponse-par-le-lien').waitFor();
    await ouvrirLien(lien, 'accepte');
    exiger((await pageClient.locator('#repondre-par-lien').count()) === 0, 'plus de réponse possible');
  });
  await p.quand('le client d\'un autre devis le refuse avec son code', async () => {
    const r = await principal.request.fetch(`${BASE}/api/v1/devis/${devisRefuse}/lien`, { method: 'POST', headers: { 'X-DF-CSRF': await csrf(principal) } });
    exiger(r.status() === 200, 'lien du devis à refuser');
    await ouvrirLien(new URL((await r.json()).lien, BASE).href, 'envoye');
    const c = await demanderCode();
    await pageClient.fill('#code', c);
    await pageClient.click('#refuser-devis');
    await pageClient.locator('#devis-par-lien[data-etat="refuse"]').waitFor();
  });
  await p.alors('le devis est refusé', async () => {
    exiger((await lire(`/api/v1/devis/${devisRefuse}`)).etat === 'refuse', 'refusé');
  });
  await p.quand('un autre compte tente d\'obtenir le lien de mon devis', async () => {
    await connecter(await ctxB.newPage(), B);
  });
  await p.alors('il reçoit la réponse d\'un devis absent', async () => {
    exiger((await ecrire(ctxB, 'POST', `/api/v1/devis/${devisId}/lien`)) === 404, 'lien croisé');
  });
} finally {
  await principal.close();
  await ctxClient.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
