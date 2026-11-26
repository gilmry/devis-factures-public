// Les brouillons de devis (stories 4.1 et 4.2) : FC-1, dernière étape (« préparer un brouillon »),
// et FC-2 (« reprendre, modifier, supprimer » ; rattacher un client à un brouillon « à rattacher »). Joué sur deux comptes neufs du jeu d'essai (passés en C et D par
// parcours-suite.sh) : le premier prépare ses brouillons, le second tente de les ouvrir. Mêmes trois
// angles que le banc : e2e, visuel (goldens de « nouveau devis » sans client, vide, rempli, de
// « devis », de la liste vide et fournie, et de « modifier un devis »), film.
import { BASE, MODE, OPTIONS, parcours, exiger, attendre, texte, csrf, lireSession } from './banc.mjs';

const A = process.env.DF_PARCOURS_ADRESSE_C ?? '';
const B = process.env.DF_PARCOURS_ADRESSE_D ?? '';
const MDP = process.env.DF_PARCOURS_MDP ?? '';
const INCONNU = '00000000-0000-4000-8000-000000000000';
const PIEGE = '<img src=x onerror=alert(1)>';

const p = parcours('brouillon-devis', 'Mes devis (FC-1, FC-2) : préparer un brouillon pour un client ou « à rattacher », le reprendre, le modifier, lui rattacher un client, le supprimer (360 px)');
exiger(A && B && MDP, 'jeu d\'essai absent (DF_PARCOURS_ADRESSE_C, _D, DF_PARCOURS_MDP)');
// Langue du navigateur : un champ de date s'écrit jour, mois, année, comme sur le téléphone visé.
const LANGUE = { locale: 'fr-FR' };
const { navigateur, principal, page } = await p.ouvrir(LANGUE);
const ctxB = await navigateur.newContext({ ...OPTIONS, ...LANGUE });
let alertes = 0;
page.on('dialog', async (d) => { alertes++; await d.dismiss(); });
const connecter = async (pg, adresse) => {
  await pg.goto(`${BASE}/app/connexion/`, { waitUntil: 'networkidle' });
  await pg.fill('#adresse', adresse);
  await pg.fill('#mot-de-passe', MDP);
  await Promise.all([pg.waitForURL(`${BASE}/app/`), pg.click('#se-connecter')]);
};
const ouvrirNouveau = async () => {
  await page.goto(`${BASE}/app/devis/nouveau/`, { waitUntil: 'networkidle' });
  await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
};
// Remplit la ligne de rang `n` (1, 2…), ajoutée au préalable.
const remplirLigne = async (n, designation, quantite, unite = '') => {
  const l = page.locator('.ligne-devis').nth(n - 1);
  await l.locator('.designation').fill(designation);
  await l.locator('.quantite').fill(quantite);
  await l.locator('.unite').fill(unite);
};
const ajouterLigne = async (designation, quantite, unite = '') => {
  await page.click('#ajouter-ligne');
  await remplirLigne(await page.locator('.ligne-devis').count(), designation, quantite, unite);
};
const enregistrerVersFiche = async (double = false) => {
  await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), double ? page.dblclick('#enregistrer') : page.click('#enregistrer')]);
  await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
};
let clientId = '';
let devisClient = '';
try {
  await p.etantDonne('que je suis connecté, sans aucun client ni aucun devis', async () => {
    await connecter(page, A);
    await page.locator('#accueil[data-etat="neuf"]').waitFor();
  });
  await p.alors('l\'accueil me propose d\'abord « nouveau devis », et me guide : décrire mon entreprise, ajouter un client', async () => {
    exiger((await page.locator('#accueil a').first().getAttribute('id')) === 'nouveau-devis', 'nouveau devis n\'est pas le premier geste');
    exiger((await page.locator('#guide-entreprise').count()) === 1 && (await page.locator('#guide-client').count()) === 1, 'guide absent');
    exiger((await texte(page, '#accueil-sans-devis')) === 'Aucun devis pour le moment.', 'accueil vide non dit');
  });
  await p.quand('j\'ouvre « Devis »', async () => {
    await Promise.all([page.waitForURL('**/app/devis/'), page.click('nav.barre-basse a[data-cle="devis"]')]);
    await page.locator('#aucun-devis').waitFor();
  });
  await p.alors('un message m\'invite à préparer mon premier devis', async () => {
    exiger((await texte(page, '#aucun-devis')).startsWith('Vous n\'avez encore aucun devis'), 'invitation absente');
  });
  await p.golden(page, 'devis-vide');
  await p.quand('j\'ouvre « nouveau devis »', async () => { await ouvrirNouveau(); });
  await p.alors('l\'écran me propose d\'ajouter un client, ou de continuer sans', async () => {
    exiger((await texte(page, '#aucun-client')).startsWith('Vous n\'avez encore aucun client'), 'proposition absente');
    exiger((await page.locator('#ajouter-client').count()) === 1, '« ajouter un client » absent');
  });
  await p.golden(page, 'nouveau-devis-sans-client');
  await p.quand('je continue sans client, j\'ajoute une ligne et j\'enregistre', async () => {
    await ajouterLigne('Conseil en aménagement', '1');
    await enregistrerVersFiche();
  });
  await p.alors('le brouillon est enregistré « à rattacher », sans aucune référence de document', async () => {
    exiger((await texte(page, '#devis-etat')) === 'Brouillon · À rattacher', `état : ${await texte(page, '#devis-etat')}`);
    exiger((await texte(page, '#devis-client')).startsWith('À rattacher'), 'client non dit « à rattacher »');
    exiger(!/n°|numéro|référence/i.test(await texte(page, '#fiche-devis')), 'une référence de document est montrée');
  });
  await p.etantDonne('que j\'ai maintenant un client', async () => {
    clientId = crypto.randomUUID();
    const r = await principal.request.post(`${BASE}/api/v1/clients`, {
      headers: { 'X-DF-CSRF': await csrf(principal) },
      data: { id: clientId, nom: 'Atelier du Fleuve', type: 'entreprise' },
    });
    exiger(r.status() === 201, `client ${r.status()}`);
  });
  await p.quand('j\'ouvre « nouveau devis »', async () => { await ouvrirNouveau(); });
  await p.golden(page, 'nouveau-devis-vide');
  if (MODE === 'e2e') {
    await p.quand('une ligne a une quantité nulle, une autre une désignation vide, et j\'enregistre', async () => {
      await ajouterLigne('Pose', '0');
      await ajouterLigne('   ', '2');
      await page.click('#enregistrer');
      await page.locator('#erreur').waitFor();
    });
    await p.alors('le service refuse, nomme chaque ligne, et rien n\'est enregistré', async () => {
      const e = await texte(page, '#erreur');
      exiger(e.includes('Ligne 1 : la quantité doit être plus grande que zéro.') && e.includes('Ligne 2 : la désignation est obligatoire.'), `message : ${e}`);
      exiger(page.url().endsWith('/app/devis/nouveau/'), 'l\'écran a quitté le formulaire');
    });
    await p.quand('la quantité n\'est pas un nombre', async () => {
      await remplirLigne(1, 'Pose', 'deux');
      await remplirLigne(2, 'Fourniture', '2');
      await page.click('#enregistrer');
      await attendre(async () => (await texte(page, '#erreur')).includes('la quantité doit être un nombre'), 'refus non dit');
    });
    await p.quand('je retire ces deux lignes', async () => {
      await page.locator('.ligne-devis').nth(1).locator('.retirer').click();
      await page.locator('.ligne-devis').nth(0).locator('.retirer').click();
      await page.locator('#aucune-ligne').waitFor();
    });
    await p.quand('je choisis une date de validité déjà passée', async () => {
      await page.fill('#validite', '2020-01-31');
      await page.locator('#validite-passee').waitFor();
      await page.fill('#validite', '');
    });
    await p.alors('un avertissement le dit, sans refuser', async () => {});
  }
  await p.quand('je choisis mon client, j\'ajoute deux lignes, une validité, des notes et des conditions', async () => {
    await page.selectOption('#client', clientId);
    await ajouterLigne('Pose de carrelage', '12,5', 'm²');
    await ajouterLigne('Fourniture des joints', '3', 'sac');
    if (MODE === 'e2e') {
      await ajouterLigne(PIEGE, '0,000001');
      await page.locator('.ligne-devis').nth(2).locator('.monter').click();
      await page.locator('.ligne-devis').nth(1).locator('.monter').click();
      await page.locator('.ligne-devis').nth(0).locator('.descendre').click();
    }
    await page.fill('#validite', '2030-06-30');
    await page.fill('#notes', 'Accès par la cour.\nSonner deux fois.');
    await page.fill('#conditions', 'Acompte à la commande.');
  });
  await page.evaluate(() => window.scrollTo(0, 0));
  await p.golden(page, 'nouveau-devis-rempli');
  await p.quand('j\'enregistre, en appuyant deux fois', async () => { await enregistrerVersFiche(true); });
  await p.alors('le brouillon existe, à l\'état « brouillon », avec mon client et les lignes dans l\'ordre saisi', async () => {
    devisClient = new URL(page.url()).searchParams.get('id');
    exiger((await texte(page, '#devis-etat')) === 'Brouillon', `état : ${await texte(page, '#devis-etat')}`);
    exiger((await texte(page, '#devis-client')) === 'Atelier du Fleuve', 'client absent');
    const lignes = await page.locator('#devis-lignes .designation-lue').allInnerTexts();
    const attendues = MODE === 'e2e' ? ['Pose de carrelage', PIEGE, 'Fourniture des joints'] : ['Pose de carrelage', 'Fourniture des joints'];
    exiger(JSON.stringify(lignes) === JSON.stringify(attendues), `lignes : ${lignes.join(' | ')}`);
    exiger((await page.locator('#devis-lignes .quantite-lue').first().innerText()) === '12,5 m²', 'quantité non relue chiffre pour chiffre');
    exiger((await texte(page, '#devis-validite')) === '30 juin 2030', `validité : ${await texte(page, '#devis-validite')}`);
    exiger((await texte(page, '#devis-notes')) === 'Accès par la cour.\nSonner deux fois.', 'notes');
    if (MODE === 'e2e') {
      exiger((await page.locator('#devis-lignes .quantite-lue').nth(1).innerText()) === '0,000001', 'plus petite quantité');
      exiger(alertes === 0 && (await page.locator('#fiche-devis img').count()) === 0, 'le texte piégé a eu un effet');
      const r = await principal.request.post(`${BASE}/api/v1/devis`, { headers: { 'X-DF-CSRF': await csrf(principal) }, data: { id: devisClient, client_id: clientId, lignes: [{ designation: 'Pose de carrelage', quantite: '12,5', unite: 'm²' }, { designation: PIEGE, quantite: '0,000001' }, { designation: 'Fourniture des joints', quantite: '3', unite: 'sac' }], validite: '2030-06-30', notes: 'Accès par la cour.\nSonner deux fois.', conditions: 'Acompte à la commande.' } });
      exiger(r.status() === 201 && (await r.json()).version === 1, `double appui : la création rejouée rend le même brouillon (${r.status()})`);
    }
  });
  await p.golden(page, 'devis');
  if (MODE === 'e2e') {
    await p.quand('je modifie la fiche de ce client, puis rouvre le brouillon', async () => {
      const r = await principal.request.put(`${BASE}/api/v1/clients/${clientId}`, { headers: { 'X-DF-CSRF': await csrf(principal) }, data: { version: 1, nom: 'Atelier du Fleuve et fils', type: 'entreprise' } });
      exiger(r.status() === 200, `modification du client ${r.status()}`);
      await page.reload({ waitUntil: 'networkidle' });
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    });
    await p.alors('il montre la fiche à jour', async () => {
      exiger((await texte(page, '#devis-client')) === 'Atelier du Fleuve et fils', `client : ${await texte(page, '#devis-client')}`);
    });
    let absent = '';
    await p.quand('un autre compte ouvre l\'adresse de mon brouillon, puis celle d\'un brouillon qui n\'existe pas', async () => {
      await connecter(await ctxB.newPage(), B);
      const pb = ctxB.pages()[0];
      await pb.goto(`${BASE}/app/devis/fiche/?id=${INCONNU}`, { waitUntil: 'networkidle' });
      await pb.locator('#introuvable').waitFor();
      absent = await texte(pb, '#introuvable');
      await pb.goto(`${BASE}/app/devis/fiche/?id=${devisClient}`, { waitUntil: 'networkidle' });
      await pb.locator('#introuvable').waitFor();
      exiger((await texte(pb, '#introuvable')) === absent, 'le brouillon d\'un autre ne répond pas comme un brouillon absent');
      exiger(!(await pb.content()).includes('Pose de carrelage'), 'une donnée du brouillon se montre');
    });
    await p.alors('il le trouve introuvable, exactement comme un brouillon absent, et son accueil ne montre rien de moi', async () => {
      const pb = ctxB.pages()[0];
      await pb.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
      await pb.locator('#accueil[data-etat="neuf"]').waitFor();
      exiger(!(await pb.content()).includes('Atelier du Fleuve'), 'l\'accueil d\'un autre montre mes données');
    });
    await p.quand('cet autre compte prépare un brouillon pour mon client, par le service', async () => {
      const essai = async (client_id) => {
        const r = await ctxB.request.post(`${BASE}/api/v1/devis`, { headers: { 'X-DF-CSRF': await csrf(ctxB) }, data: { id: crypto.randomUUID(), client_id } });
        return `${r.status()} ${await r.text()}`;
      };
      const pourLeMien = await essai(clientId);
      exiger(pourLeMien === (await essai(INCONNU)), `client d'un autre : ${pourLeMien}`);
      exiger(pourLeMien.startsWith('404'), `client d'un autre : ${pourLeMien}`);
    });
    await p.alors('le service refuse, comme pour un client qui n\'existe pas', async () => {});
  }
  // --- Story 4.2 : reprendre, modifier, rattacher, supprimer ----------------------------------------
  const lignesListe = () => page.locator('#devis .ligne-devis-liste');
  await p.quand('j\'ouvre la liste de mes devis', async () => {
    if (MODE === 'e2e') {
      // Un second brouillon « à rattacher », créé par le service (comme au retour du réseau, O1).
      const r = await principal.request.post(`${BASE}/api/v1/devis`, { headers: { 'X-DF-CSRF': await csrf(principal) }, data: { id: crypto.randomUUID(), lignes: [{ designation: 'Préparé sans réseau', quantite: '1' }] } });
      exiger(r.status() === 201, `brouillon du service ${r.status()}`);
    }
    await Promise.all([page.waitForURL('**/app/devis/'), page.click('nav.barre-basse a[data-cle="devis"]')]);
    await lignesListe().first().waitFor();
  });
  await p.alors('je vois chacun avec son client et sa date de création ; un brouillon sans client est marqué « à rattacher »', async () => {
    const noms = await page.locator('#devis .nom-fiche').allInnerTexts();
    const attendus = MODE === 'e2e' ? ['À rattacher', 'Atelier du Fleuve et fils', 'À rattacher'] : ['Atelier du Fleuve', 'À rattacher'];
    exiger(JSON.stringify(noms) === JSON.stringify(attendus), `liste : ${noms.join(' | ')}`);
    exiger((await page.locator('#devis .detail-fiche').first().innerText()).includes('Créé le'), 'date de création absente');
  });
  await p.golden(page, 'devis-liste', [page.locator('#devis .detail-fiche')]);
  // Story 7.1 : l'accueil fourni.
  await p.quand('je reviens à l\'accueil', async () => {
    await Promise.all([page.waitForURL(`${BASE}/app/`), page.click('nav.barre-basse a[data-cle="accueil"]')]);
    await page.locator('#accueil[data-etat="fourni"]').waitFor();
  });
  await p.alors('je vois mes derniers devis, avec leur client ou « à rattacher » et leur date, et mes derniers clients', async () => {
    const noms = await page.locator('#accueil-devis .nom-fiche').allInnerTexts();
    const attendus = MODE === 'e2e' ? ['À rattacher', 'Atelier du Fleuve et fils', 'À rattacher'] : ['Atelier du Fleuve', 'À rattacher'];
    exiger(JSON.stringify(noms) === JSON.stringify(attendus), `accueil : ${noms.join(' | ')}`);
    exiger((await page.locator('#accueil-clients .nom-fiche').allInnerTexts()).length === 1, 'clients récents absents');
    exiger((await page.locator('#guide-client').count()) === 0 && (await page.locator('#guide-entreprise').count()) === 1, 'guide : seule l\'entreprise reste à décrire');
    exiger((await page.locator('#accueil a').first().getAttribute('id')) === 'nouveau-devis', 'nouveau devis n\'est pas le premier geste');
  });
  await p.golden(page, 'accueil-fourni', [page.locator('#accueil .detail-fiche')]);
  await p.quand('j\'ouvre un brouillon depuis l\'accueil, en un geste', async () => {
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), page.locator('#accueil-devis .ligne-fiche').filter({ hasText: 'Atelier du Fleuve' }).click()]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
  });
  await p.quand('je choisis « modifier »', async () => {
    exiger(new URL(page.url()).searchParams.get('id') === devisClient, 'pas sur mon devis pour Atelier du Fleuve');
    await Promise.all([page.waitForURL('**/app/devis/modifier/?id=*'), page.click('#modifier')]);
    await attendre(async () => (await page.locator('.ligne-devis').count()) >= 2, 'brouillon non chargé dans le formulaire');
  });
  await p.golden(page, 'modifier-devis');
  await p.quand('je déplace la dernière ligne en tête, j\'en retire une, j\'en ajoute une, et j\'enregistre', async () => {
    const n = await page.locator('.ligne-devis').count();
    for (let i = n - 1; i > 0; i--) await page.locator('.ligne-devis').nth(i).locator('.monter').click();
    await page.locator('.ligne-devis').nth(1).locator('.retirer').click();
    await ajouterLigne('Nettoyage du chantier', '1', 'forfait');
    await enregistrerVersFiche();
  });
  await p.alors('il montre les lignes dans leur nouvel ordre', async () => {
    const lignes = await page.locator('#devis-lignes .designation-lue').allInnerTexts();
    const attendues = MODE === 'e2e' ? ['Fourniture des joints', PIEGE, 'Nettoyage du chantier'] : ['Fourniture des joints', 'Nettoyage du chantier'];
    exiger(JSON.stringify(lignes) === JSON.stringify(attendues), `lignes : ${lignes.join(' | ')}`);
  });
  let aRattacher = '';
  await p.quand('j\'ouvre un brouillon « à rattacher », lui choisis mon client et j\'enregistre', async () => {
    await page.goto(`${BASE}/app/devis/`, { waitUntil: 'networkidle' });
    await Promise.all([page.waitForURL('**/app/devis/fiche/?id=*'), lignesListe().filter({ hasText: 'À rattacher' }).last().click()]);
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    aRattacher = new URL(page.url()).searchParams.get('id');
    await Promise.all([page.waitForURL('**/app/devis/modifier/?id=*'), page.click('#modifier')]);
    await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
    await page.selectOption('#client', clientId);
    await enregistrerVersFiche();
  });
  await p.alors('il montre ce client et n\'est plus « à rattacher »', async () => {
    exiger((await texte(page, '#devis-etat')) === 'Brouillon', `état : ${await texte(page, '#devis-etat')}`);
    exiger((await texte(page, '#devis-client')).startsWith('Atelier du Fleuve'), 'client non rattaché');
  });
  if (MODE === 'e2e') {
    await p.quand('je demande à le supprimer, puis je ne confirme pas', async () => {
      await page.click('#supprimer');
      await page.locator('#confirmer-suppression').waitFor();
      await page.click('#garder');
      await page.locator('#supprimer').waitFor();
      await page.reload({ waitUntil: 'networkidle' });
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    });
    await p.alors('rien ne change', async () => {
      exiger((await texte(page, '#devis-client')).startsWith('Atelier du Fleuve'), 'le brouillon a changé');
    });
    const onglet = await principal.newPage();
    await p.quand('le même brouillon est ouvert dans deux onglets, et j\'enregistre sur le premier', async () => {
      await Promise.all([page.waitForURL('**/app/devis/modifier/?id=*'), page.click('#modifier')]);
      await page.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      await onglet.goto(page.url(), { waitUntil: 'networkidle' });
      await onglet.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      await onglet.fill('#notes', 'Version du premier appareil');
      await Promise.all([onglet.waitForURL('**/app/devis/fiche/?id=*'), onglet.click('#enregistrer')]);
    });
    await p.quand('j\'enregistre ensuite sur le second', async () => {
      await page.fill('#notes', 'Ma saisie du second appareil');
      await page.click('#enregistrer');
      await page.locator('#conflit').waitFor();
    });
    await p.alors('le service refuse, rien n\'est écrasé, je suis prévenu et ma saisie n\'est pas perdue', async () => {
      exiger((await page.locator('#notes').inputValue()) === 'Ma saisie du second appareil', 'saisie perdue');
      await onglet.reload({ waitUntil: 'networkidle' });
      await onglet.locator('#fiche-devis[data-etat="fiche"]').waitFor();
      exiger((await texte(onglet, '#devis-notes')) === 'Version du premier appareil', 'la version en ligne a été écrasée');
    });
    await p.quand('je demande sa suppression sur le second appareil, après une modification sur le premier', async () => {
      await page.goto(`${BASE}/app/devis/fiche/?id=${aRattacher}`, { waitUntil: 'networkidle' });
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
      await Promise.all([onglet.waitForURL('**/app/devis/modifier/?id=*'), onglet.click('#modifier')]);
      await onglet.locator('#brouillon-devis[data-etat="saisie"]').waitFor();
      await onglet.fill('#conditions', 'Changées sur le premier appareil');
      await Promise.all([onglet.waitForURL('**/app/devis/fiche/?id=*'), onglet.click('#enregistrer')]);
      await page.click('#supprimer');
      await page.click('#confirmer');
      await page.locator('#conflit-suppression').waitFor();
    });
    await p.alors('le service refuse, rien n\'est supprimé, et je suis prévenu', async () => {
      await onglet.reload({ waitUntil: 'networkidle' });
      await onglet.locator('#fiche-devis[data-etat="fiche"]').waitFor();
      exiger((await texte(onglet, '#devis-conditions')) === 'Changées sur le premier appareil', 'le brouillon a disparu');
    });
    await onglet.close();
    await p.quand('un autre compte tente de modifier puis de supprimer mon brouillon, par le service', async () => {
      const essai = async (methode, id, data) => {
        const r = await ctxB.request.fetch(`${BASE}/api/v1/devis/${id}`, { method: methode, headers: { 'X-DF-CSRF': await csrf(ctxB) }, data });
        return `${r.status()} ${await r.text()}`;
      };
      for (const [m, data] of [['PUT', { version: 1 }], ['DELETE', { version: 1 }]]) {
        const sur = await essai(m, devisClient, data);
        exiger(sur === (await essai(m, INCONNU, data)) && sur.startsWith('404'), `${m} : ${sur}`);
      }
    });
    await p.alors('il reçoit la réponse d\'un brouillon absent, et mon brouillon reste intact', async () => {
      await page.goto(`${BASE}/app/devis/fiche/?id=${devisClient}`, { waitUntil: 'networkidle' });
      await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
      exiger((await page.locator('#devis-lignes .designation-lue').count()) === 3, 'brouillon changé');
    });
  }
  await p.quand('je supprime un brouillon, après confirmation', async () => {
    await page.goto(`${BASE}/app/devis/fiche/?id=${devisClient}`, { waitUntil: 'networkidle' });
    await page.locator('#fiche-devis[data-etat="fiche"]').waitFor();
    await page.click('#supprimer');
    await page.locator('#confirmer-suppression').waitFor();
    await Promise.all([page.waitForURL('**/app/devis/'), page.click('#confirmer')]);
    await lignesListe().first().waitFor();
  });
  await p.alors('il disparaît de la liste et ne peut plus être ouvert', async () => {
    exiger((await page.locator(`#devis [data-id="${devisClient}"]`).count()) === 0, 'toujours dans la liste');
    await page.goto(`${BASE}/app/devis/fiche/?id=${devisClient}`, { waitUntil: 'networkidle' });
    await page.locator('#introuvable').waitFor();
  });
  await p.alors('il n\'apparaît plus non plus sur l\'accueil', async () => {
    await page.goto(`${BASE}/app/`, { waitUntil: 'networkidle' });
    await page.locator('#accueil[data-etat="fourni"]').waitFor();
    exiger((await page.locator(`#accueil-devis [data-id="${devisClient}"]`).count()) === 0, 'toujours sur l\'accueil');
  });
  if (MODE === 'e2e') {
    await p.alors('ma session tient du début à la fin', async () => {
      exiger((await lireSession(page)) === 200, 'session tombée');
    });
  }
} finally {
  await principal.close();
  await ctxB.close();
  await navigateur.close();
}
process.exit(p.finir());
