// Retirer un client (story 3.7) : le service choisit — un client qui figure sur un devis est archivé
// (hors de la liste courante, dans « Clients archivés », fiche en lecture seule, plus proposé pour un
// nouveau devis), un client que rien ne cite est supprimé ; un archivé se rétablit. Joué sur deux
// comptes neufs du jeu d'essai (passés en C et D par parcours-suite.sh). e2e : les deux issues, le
// refus de rattacher un archivé, le rétablissement, l'accès croisé ; visuel : goldens de la liste des
// archivés et de la fiche archivée (écrans neufs ; la date d'archivage est masquée, elle change chaque
// jour).
import { BASE, MODE, OPTIONS, parcours, exiger, texte, csrf } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';

const p = parcours('retirer', 'Retirer un client (FR-027) : archivé s\'il figure sur un devis, supprimé sinon ; un archivé se rétablit (360 px)');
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
const ouvrirFiche = async (id, etat) => {
  await page.goto(`${BASE}/app/clients/fiche/?id=${id}`, { waitUntil: 'networkidle' });
  await page.locator(`#fiche-client[data-etat="${etat}"]`).waitFor();
};
const retirer = async () => {
  await page.click('#retirer');
  await page.locator('#confirmation-retrait').waitFor();
  await page.click('#confirmer-retrait');
  await page.locator('#message-retrait').waitFor();
};
const cite = crypto.randomUUID();
const libre = crypto.randomUUID();
try {
  await p.etantDonne('deux clients : l\'un figure sur un devis, l\'autre sur aucun document', async () => {
    await connecter(page, A);
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: cite, nom: 'Awa Diallo', type: 'particulier', telephone: '00 11 22 33' })) === 201, 'client cité');
    exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: libre, nom: 'Moussa Sow', type: 'particulier' })) === 201, 'client libre');
    exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: crypto.randomUUID(), client_id: cite, lignes: [{ designation: 'Pose', quantite: '1' }] })) === 201, 'devis');
  });
  await p.quand('je retire le client qui figure sur un devis, et je confirme', async () => {
    await ouvrirFiche(cite, 'fiche');
    await page.click('#retirer');
    await page.locator('#confirmation-retrait').waitFor();
    exiger((await texte(page, '#question-retrait')).includes('Awa Diallo'), 'la question nomme le client');
    await page.click('#garder');
    exiger((await page.locator('#confirmation-retrait').count()) === 0 && !(await lire(`/api/v1/clients/${cite}`)).archive_le, 'garder : rien ne change');
    await retirer();
  });
  await p.alors('il est archivé : l\'écran le dit, sa fiche est en lecture seule', async () => {
    exiger((await texte(page, '#message-retrait')).includes('archivé'), 'issue dite');
    exiger((await page.locator('#fiche-client[data-etat="archive"]').count()) === 1, 'fiche archivée');
    exiger((await page.locator('#modifier').count()) === 0 && (await page.locator('#retablir').count()) === 1, 'lecture seule, rétablir proposé');
    exiger((await lire(`/api/v1/clients/${cite}`)).archive_le, 'archivé par le service');
  });
  await p.alors('il n\'est plus dans mes clients, il est dans « Clients archivés »', async () => {
    await page.goto(`${BASE}/app/clients/`, { waitUntil: 'networkidle' });
    await page.locator('#clients[data-etat="liste"]').waitFor();
    await page.locator('#vers-archives').waitFor();
    const noms = await page.locator('#clients .nom-fiche').allInnerTexts();
    exiger(!noms.includes('Awa Diallo') && noms.includes('Moussa Sow'), `liste courante : ${noms.join(', ')}`);
    await Promise.all([page.waitForURL('**/app/clients/archives/'), page.click('#vers-archives')]);
    await page.locator('#clients[data-etat="liste"]').waitFor();
    exiger((await page.locator('#clients .nom-fiche').allInnerTexts()).join() === 'Awa Diallo', 'liste des archivés');
  });
  await p.golden(page, 'clients-archives', [page.locator('#clients .detail-fiche')]);
  await p.quand('j\'ouvre sa fiche depuis les archivés', async () => {
    await Promise.all([page.waitForURL('**/app/clients/fiche/?id=*'), page.locator('#clients .ligne-fiche').first().click()]);
    await page.locator('#fiche-client[data-etat="archive"]').waitFor();
  });
  await p.golden(page, 'fiche-archivee', [page.locator('#archive')]);
  if (MODE !== 'visuel') {
    await p.alors('un nouveau devis ne peut pas le prendre ; ni sa fiche, ni ses identifiants ne se modifient', async () => {
      exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: crypto.randomUUID(), client_id: cite })) === 422, 'rattacher un archivé');
      exiger((await ecrire(principal, 'PUT', `/api/v1/clients/${cite}`, { version: 2, nom: 'Awa D', type: 'particulier' })) === 422, 'modifier un archivé');
      exiger((await ecrire(principal, 'PUT', `/api/v1/clients/${cite}/identifiants`, { version: 1 })) === 422, 'identifiants d\'un archivé');
      const choix = (await lire('/api/v1/clients')).clients.map((c) => c.id);
      exiger(!choix.includes(cite), 'proposé au choix du client');
    });
    await p.quand('je retire le client que rien ne cite', async () => {
      await ouvrirFiche(libre, 'fiche');
      await retirer();
    });
    await p.alors('il est supprimé : l\'écran le dit, sa fiche n\'existe plus', async () => {
      exiger((await page.locator('#fiche-client[data-etat="supprime"]').count()) === 1, 'issue « supprimé »');
      exiger((await texte(page, '#message-retrait')).includes('supprimé'), 'issue dite');
      exiger((await principal.request.get(`${BASE}/api/v1/clients/${libre}`)).status() === 404, 'fiche effacée');
    });
    await p.quand('un autre compte tente de retirer ou de rétablir mon client', async () => {
      await connecter(await ctxB.newPage(), B);
    });
    await p.alors('il reçoit la réponse d\'un client absent, et rien ne change', async () => {
      exiger((await ecrire(ctxB, 'POST', `/api/v1/clients/${cite}/retablissement`, { version: 2 })) === 404, 'rétablissement croisé');
      exiger((await ecrire(ctxB, 'POST', `/api/v1/clients/${cite}/retrait`, { version: 2, confirmation: true })) === 404, 'retrait croisé');
      exiger((await ctxB.request.get(`${BASE}/api/v1/clients?archives=true`)).ok() && (await (await ctxB.request.get(`${BASE}/api/v1/clients?archives=true`)).json()).clients.length === 0, 'archivés croisés');
      exiger((await lire(`/api/v1/clients/${cite}`)).archive_le, 'toujours archivé');
    });
    await p.quand('je rétablis le client archivé', async () => {
      await ouvrirFiche(cite, 'archive');
      await page.click('#retablir');
      await page.locator('#fiche-client[data-etat="fiche"]').waitFor();
    });
    await p.alors('il redevient un client courant, modifiable et rattachable', async () => {
      exiger((await page.locator('#modifier').count()) === 1, 'modifier de nouveau proposé');
      exiger((await lire('/api/v1/clients')).clients.some((c) => c.id === cite), 'dans la liste courante');
      exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: crypto.randomUUID(), client_id: cite })) === 201, 'rattachable');
    });
    // Fusion S7 (3.7 et 4.3) : un brouillon gardé sur ce téléphone quand le réseau est tombé pendant
    // l'envoi garde son client ; archivé entre-temps, le service refuse le rejeu (422). L'élément est
    // refusé avec le motif dit par le service, au lieu d'être réessayé sans fin.
    const archiveEntreTemps = crypto.randomUUID();
    const garde = crypto.randomUUID();
    await p.etantDonne('un brouillon gardé sur ce téléphone pour un client archivé depuis', async () => {
      exiger((await ecrire(principal, 'POST', '/api/v1/clients', { id: archiveEntreTemps, nom: 'Ibrahim Kane', type: 'particulier' })) === 201, 'client');
      exiger((await ecrire(principal, 'POST', '/api/v1/devis', { id: crypto.randomUUID(), client_id: archiveEntreTemps })) === 201, 'devis qui le cite');
      exiger((await ecrire(principal, 'POST', `/api/v1/clients/${archiveEntreTemps}/retrait`, { version: 1, confirmation: true })) === 200, 'archivé');
      await page.goto(`${BASE}/app/clients/`, { waitUntil: 'networkidle' });
      await page.evaluate(([id, client]) => new Promise((ok, ko) => {
        const r = indexedDB.open('df-attente', 1);
        r.onupgradeneeded = () => r.result.createObjectStore('elements', { keyPath: 'id' });
        r.onerror = () => ko(r.error);
        r.onsuccess = () => {
          const tx = r.result.transaction('elements', 'readwrite');
          tx.objectStore('elements').put({ id, compte: localStorage.getItem('df-compte'), sorte: 'devis', corps: { client_id: client, lignes: [{ designation: 'Pose', quantite: '1', unite: null, prix_unitaire: null, remise: null }] }, resume: 'Pose', etat: 'attente' });
          tx.oncomplete = () => { r.result.close(); ok(); };
          tx.onerror = () => ko(tx.error);
        };
      }), [garde, archiveEntreTemps]);
    });
    await p.quand('le service est de nouveau joignable', async () => {
      await page.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
    });
    await p.alors('le brouillon est refusé, avec le motif dit par le service, et n\'est plus renvoyé', async () => {
      const etat = () => page.evaluate((id) => new Promise((ok) => {
        const r = indexedDB.open('df-attente', 1);
        r.onsuccess = () => {
          const t = r.result.transaction('elements', 'readonly').objectStore('elements').get(id);
          t.onsuccess = () => { r.result.close(); ok(t.result ?? null); };
        };
      }), garde);
      let e = null;
      for (let i = 0; i < 40 && !(e && e.etat === 'refuse'); i++) { await page.waitForTimeout(250); e = await etat(); }
      exiger(e && e.etat === 'refuse' && /archivé/.test(e.motif ?? ''), `élément au rejeu : ${JSON.stringify(e && { etat: e.etat, motif: e.motif })}`);
      exiger((await principal.request.get(`${BASE}/api/v1/devis/${garde}`)).status() === 404, 'rien de créé par le rejeu');
      exiger((await texte(page, '#en-attente .motif-refus')).includes('archivé'), 'le motif est montré');
    });
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
