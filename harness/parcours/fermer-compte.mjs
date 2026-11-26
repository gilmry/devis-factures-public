// Fermer son compte (story 1.6, FR-009 ; ADR-017, voie 1 de V12) : depuis « Mon compte », le service
// dit d'abord ce qui sera effacé, ce qui sera gardé et combien de temps, et renvoie à la copie des
// données ; un mot de passe faux ne ferme rien ; le bon ferme le compte, en une fois. Ensuite : la
// session est tombée, l'adresse et le mot de passe n'ouvrent plus rien (même réponse qu'une adresse
// inconnue), le lien de consultation remis au client répond comme un lien inconnu, et l'autre compte
// n'a rien perdu. Aucun pays, aucune monnaie, aucun régime n'est écrit ici : le parcours lit le
// premier profil offert. Visuel : goldens de l'annonce, du refus et de la connexion après fermeture.
import { BASE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('fermer-compte', 'Fermer mon compte : ce qui est effacé, ce qui est gardé, et plus rien ne l\'ouvre (FR-009) (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
const { navigateur, principal, page } = await p.ouvrir({ locale: 'fr-FR' });
const ctxClient = await navigateur.newContext({ ...OPTIONS, locale: 'fr-FR' });
const ctxB = await navigateur.newContext(OPTIONS);
const ctxAutre = await navigateur.newContext(OPTIONS);
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const appel = async (ctx, methode, chemin, data) => ctx.request.fetch(`${BASE}${chemin}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctx) }, data });
const ecrire = async (ctx, methode, chemin, data) => (await appel(ctx, methode, chemin, data)).status();
const lire = async (chemin) => (await principal.request.get(`${BASE}${chemin}`)).json();
const client = crypto.randomUUID();
const facture = crypto.randomUUID();
const brouillon = crypto.randomUUID();
const clientB = crypto.randomUUID();
const pageClient = await ctxClient.newPage();
const pageB = await ctxB.newPage();
const pageAutre = await ctxAutre.newPage();
const ouvrirLien = async (lien, etat) => {
  await pageClient.goto('about:blank');
  await pageClient.goto(lien, { waitUntil: 'networkidle' });
  await pageClient.locator(`#document-par-lien[data-etat="${etat}"]`).waitFor();
};
const ouvrirCompte = async () => {
  await page.goto(`${BASE}/app/compte/`, { waitUntil: 'networkidle' });
  await page.locator('#fermer-compte[data-etat="repos"]').waitFor();
};
let lien = '';
let apercu = null;
try {
  await p.etantDonne('mon entreprise décrite, un client, une facture émise dont mon client a le lien, un brouillon de facture ; un autre compte, avec un client', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'PUT', '/api/v1/entreprise', { nom: 'Atelier qui ferme', ville: 'Ville d\'essai' })) === 200, 'entreprise');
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
    const lignes = [{ designation: 'Pose de carrelage', quantite: '4', unite: 'm²', prix_unitaire: prix, traitement }];
    for (const id of [facture, brouillon]) exiger((await ecrire(principal, 'POST', '/api/v1/factures', { id, client_id: client, echeance: '2099-12-31', lignes })) === 201, 'brouillon de facture');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/avertissement`)) === 200, 'avertissement');
    exiger((await ecrire(principal, 'POST', `/api/v1/factures/${facture}/emission`, { version: 1 })) === 200, 'émission');
    const r = await appel(principal, 'POST', `/api/v1/factures/${facture}/lien`, {});
    exiger(r.status() === 200 || r.status() === 201, `lien : ${r.status()}`);
    lien = `${BASE}${(await r.json()).lien}`;
    exiger(lien.includes('#document-'), `lien : ${lien}`);
    await ouvrirLien(lien, 'document');
    await connecter(pageB, B);
    exiger((await ecrire(ctxB, 'POST', '/api/v1/clients', { id: clientB, nom: 'Client du voisin', type: 'entreprise' })) === 201, 'client de l\'autre compte');
  });
  await p.quand('j\'ouvre « Mon compte » et demande à fermer mon compte', async () => {
    await ouvrirCompte();
    await page.locator('#ouvrir-fermeture').scrollIntoViewIfNeeded();
    await page.click('#ouvrir-fermeture');
    await page.locator('#fermer-compte[data-etat="annonce"]').waitFor();
  });
  await p.alors('le service dit ce qui sera effacé, que ma facture émise sera gardée et combien de temps, et me renvoie à la copie de mes données ; rien n\'est encore fermé', async () => {
    apercu = await lire('/api/v1/compte/fermeture');
    exiger(apercu.documents_emis === 1, `documents annoncés : ${apercu.documents_emis}`);
    exiger(Number.isInteger(apercu.conservation_mois) && apercu.conservation_mois > 0, `durée annoncée : ${apercu.conservation_mois}`);
    exiger((await page.locator('#fermeture-garde').getAttribute('data-documents')) === '1', 'nombre de documents à l\'écran');
    const garde = await texte(page, '#fermeture-garde');
    const duree = apercu.conservation_mois % 12 === 0 ? String(apercu.conservation_mois / 12) : String(apercu.conservation_mois);
    exiger(garde.includes('sera gardé') && garde.includes(duree), `annonce : ${garde}`);
    exiger((await texte(page, '#fermeture-efface')).includes('brouillons'), 'ce qui est effacé n\'est pas dit');
    exiger((await texte(page, '#fermeture-definitive')).includes('définitive'), 'le caractère définitif n\'est pas dit');
    exiger((await page.locator('#vers-ma-copie').getAttribute('href')) === '#mes-donnees' && (await page.locator('#mes-donnees').count()) === 1, 'renvoi à la copie des données');
    exiger((await lire('/api/v1/clients')).clients.length === 1, 'la seule annonce a changé quelque chose');
    await page.locator('#fermer-compte').scrollIntoViewIfNeeded();
    await p.golden(page, 'fermer-compte-annonce');
  });
  await p.quand('je confirme sans mot de passe, puis avec un mot de passe faux', async () => {
    await page.click('#confirmer-fermeture');
    await page.locator('#erreur-fermeture').waitFor();
    exiger((await texte(page, '#erreur-fermeture')).includes('mot de passe actuel'), 'refus sans mot de passe');
    await page.fill('#mot-de-passe-fermeture', 'pas le bon mot de passe');
    const [rep] = await Promise.all([page.waitForResponse((r) => r.url().endsWith('/api/v1/compte/fermeture') && r.request().method() === 'POST'), page.click('#confirmer-fermeture')]);
    exiger(rep.status() === 400, `mot de passe faux : ${rep.status()}`);
  });
  await p.alors('le service refuse, le dit, vide le champ, et mon compte est intact', async () => {
    await page.locator('#erreur-fermeture').waitFor();
    exiger((await texte(page, '#erreur-fermeture')).includes('pas le bon'), `message : ${await texte(page, '#erreur-fermeture')}`);
    exiger((await page.inputValue('#mot-de-passe-fermeture')) === '', 'le mot de passe est resté dans le champ');
    exiger((await lire('/api/v1/clients')).clients.length === 1 && (await principal.request.get(`${BASE}/api/v1/factures/${facture}`)).status() === 200, 'le refus a changé quelque chose');
    // Le bas de la page : le champ, les deux gestes et le refus, au-dessus de la barre du bas.
    await page.evaluate(() => window.scrollTo({ top: document.documentElement.scrollHeight, behavior: 'instant' }));
    await p.golden(page, 'fermer-compte-refus');
  });
  await p.quand('je donne mon mot de passe et confirme la fermeture', async () => {
    await page.fill('#mot-de-passe-fermeture', MDP);
    await Promise.all([page.waitForURL(`${BASE}/app/connexion/#compte-ferme`), page.click('#confirmer-fermeture')]);
  });
  await p.alors('je suis rendu à la connexion, qui dit que le compte est fermé et ce qui est gardé ; ma session ne vaut plus', async () => {
    await page.locator('#information').waitFor();
    exiger((await texte(page, '#information')).includes('fermé'), `message : ${await texte(page, '#information')}`);
    exiger((await principal.request.get(`${BASE}/api/v1/session`)).status() === 401, 'la session vaut encore');
    exiger((await principal.request.get(`${BASE}/api/v1/factures/${facture}`)).status() === 401, 'la facture se lit encore');
    await p.golden(page, 'fermer-compte-ferme');
  });
  await p.alors('mon adresse et mon mot de passe n\'ouvrent plus rien, « mot de passe oublié » non plus : les mêmes réponses que pour une adresse inconnue', async () => {
    const refus = async (adresse) => {
      const r = await ctxAutre.request.post(`${BASE}/api/v1/session`, { data: { adresse, mot_de_passe: MDP } });
      return `${r.status()} ${await r.text()}`;
    };
    const [ferme, inconnu] = [await refus(A), await refus(`personne-${crypto.randomUUID()}@parcours.invalid`)];
    exiger(ferme.startsWith('401 ') && ferme === inconnu, `compte fermé : ${ferme} ; inconnu : ${inconnu}`);
    // « Mot de passe oublié » pour cette adresse : la même réponse que pour une adresse inconnue.
    const oubli = async (adresse) => {
      const r = await ctxAutre.request.post(`${BASE}/api/v1/mot-de-passe/oublie`, { data: { adresse } });
      return `${r.status()} ${await r.text()}`;
    };
    const [oubliFerme, oubliInconnu] = [await oubli(A), await oubli(`personne-${crypto.randomUUID()}@parcours.invalid`)];
    exiger(oubliFerme.startsWith('202') && oubliFerme === oubliInconnu, `mot de passe oublié, compte fermé : ${oubliFerme} ; inconnu : ${oubliInconnu}`);
    await pageAutre.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
    await pageAutre.fill('#adresse', A);
    await pageAutre.fill('#mot-de-passe', MDP);
    await pageAutre.click('#se-connecter');
    await pageAutre.locator('#erreur').waitFor();
    exiger(pageAutre.url() === `${BASE}/app/connexion/`, 'la connexion a abouti');
  });
  await p.alors('le lien remis à mon client répond comme un lien inconnu', async () => {
    await ouvrirLien(lien, 'introuvable');
    const jeton = lien.split('#document-')[1];
    const corps = async (j) => {
      const r = await ctxClient.request.post(`${BASE}/api/v1/public/document/consulter`, { data: { jeton: j } });
      return `${r.status()} ${await r.text()}`;
    };
    const [ferme, inconnu] = [await corps(jeton), await corps('0'.repeat(64))];
    exiger(ferme.startsWith('404 ') && ferme === inconnu, `lien du compte fermé : ${ferme} ; inconnu : ${inconnu}`);
  });
  await p.alors('l\'autre compte n\'a rien perdu', async () => {
    const r = await ctxB.request.get(`${BASE}/api/v1/clients`);
    exiger(r.status() === 200 && (await r.json()).clients.some((c) => c.id === clientB), 'le client de l\'autre compte a disparu');
    exiger((await ctxB.request.get(`${BASE}/api/v1/compte/fermeture`)).status() === 200, 'l\'autre compte ne répond plus');
  });
} finally {
  await principal.close();
  await ctxClient.close();
  await ctxB.close();
  await ctxAutre.close();
  await navigateur.close();
}
process.exit(p.finir());
