<script lang="ts">
  // Brouillon de devis (stories 4.1 et 4.2) : un client choisi parmi les miens, ou aucun pour le
  // moment (« à rattacher », O10) ; des lignes (désignation, quantité, unité) dans l'ordre où je les
  // range (ajouter, retirer, déplacer) ; une date de validité, des notes, des conditions, tout
  // facultatif. Écrit à neuf.
  //
  // Créer (4.1) : l'identifiant du brouillon est tiré **une fois par formulaire**, à l'ouverture ;
  // l'envoi rejoué (double appui, réponse perdue) porte le même et ne crée qu'un brouillon.
  // Modifier (4.2) : le brouillon est lu avec sa version ; l'enregistrement dit de quelle version il
  // part. S'il a changé ailleurs (409), rien n'est écrasé : l'écran montre les deux versions entières
  // (story S1) et l'on garde l'une ou l'autre ; s'il a été supprimé ailleurs (404), l'écran le dit et
  // propose de le recréer tel que saisi, ou d'abandonner. L'écran ne juge pas la saisie : les refus viennent du
  // service, chacun nommé (la ligne par son rang). Aucun montant n'est calculé ici. Une date de
  // validité déjà passée est acceptée, avec un avertissement.
  // Story 4.4 : le prix unitaire hors taxe et la remise (en montant) d'une ligne se saisissent dans
  // la monnaie de mon pays, que le service donne (`regle-des-lignes`) ; ils ne paraissent que le pays
  // choisi. L'écran envoie le nombre tel que tapé et le code de la monnaie ; le service le lit, le
  // refuse s'il est trop fin (jamais d'arrondi), et le rend écrit selon le profil.
  // Story 4.5 : le traitement de taxe d'une ligne se choisit parmi ceux que la règle offre à mon
  // régime, sous leurs libellés ; un régime à traitement imposé n'a aucun choix ni aucun champ de
  // taxe ; la nature de l'opération, si le profil en prévoit. Un régime à interdictions : l'écran
  // avertit que le texte libre n'est pas contrôlé (FR-070). Aucun taux ni code n'est saisi ici.
  // Story 4.11 : les exclusions et dispenses que le profil permet de déclarer pour ce document, avec
  // ce qui les motive (le service les garde, ne les vérifie pas).
  // Story 4.3 (FR-032, ADR-009) : sans réseau, un **nouveau** brouillon se prépare sans client (aucun
  // n'est proposé, aucune liste n'est gardée sur l'appareil), avec ses lignes et leurs prix tels que
  // tapés ; ni traitement de taxe, ni montant (le calcul appartient au service). Une ligne sans
  // désignation ou de quantité nulle est refusée dès la saisie, comme en ligne. Le brouillon est gardé
  // sur l'appareil (« pas encore en ligne »), sous l'identifiant tiré à l'ouverture, et part tout seul
  // au retour du réseau. Une création en ligne dont l'envoi échoue faute de réseau est gardée de même
  // (même identifiant : si elle était partie, le rejeu ne crée rien de plus).
  // Story 6.2 (FR-051) : le même écran prépare un brouillon de facture (`sorte="facture"`) : mêmes
  // règles, mêmes gestes (recherche, panneau « nouveau client »), l'échéance à la place de la validité,
  // ses routes (`/api/v1/factures`) et ses pages (`/app/factures/`). Pas de saisie sans réseau pour
  // une facture : elle se prépare en ligne (le rejeu de l'appareil ne connaît que le devis).
  import { onMount, tick } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { champs as champsDevis, dateLongue, etats, modification as tmDevis, montants as tc, nomDeNature, nouveau as tDevis } from '../textes/devis';
  import { champs as champsFacture, modification as tmFacture, nouvelle as tFacture } from '../textes/factures';
  import { versions as tv } from '../textes/versions';
  import DeuxVersions from './DeuxVersions.svelte';
  import PanneauClient from './PanneauClient.svelte';
  import { panneau as tp } from '../textes/devis';
  import { recherche as tr } from '../textes/clients';
  import { compteCourant, garder, rejouer } from '../attente';
  import { attente as ta, sansReseau as tsr } from '../textes/attente';
  import EnAttente from './EnAttente.svelte';

  let { mode = 'creer', sorte = 'devis' }: { mode?: 'creer' | 'modifier'; sorte?: 'devis' | 'facture' } = $props();
  const facture = $derived(sorte === 'facture');
  const t = $derived(facture ? tFacture : tDevis);
  const tm = $derived(facture ? tmFacture : tmDevis);
  const champs = $derived(facture ? champsFacture : champsDevis);
  // Les pages de la sorte : liste, fiche.
  const pages = $derived(facture ? '/app/factures' : '/app/devis');

  type Ligne = { cle: number; designation: string; quantite: string; unite: string; prix: string; remise: string; traitement: string; operation: string; impossible: boolean };
  type Offerte = { prelevement: string; libelle: string; sorte: string };
  type Declaree = { prelevement: string; sorte: string; motif: string };
  type Regle = { traitements: { id: string; libelle: string }[]; impose?: { id: string } | null; natures: string[]; interdictions: boolean; exclusions: Offerte[] };
  type MontantVu = { saisie: string; monnaie: string } | null | undefined;
  type Resume = { id: string; nom: string };
  type Vue = {
    id: string;
    version: number;
    a_rattacher: boolean;
    client?: { id: string; nom: string } | null;
    lignes: {
      designation: string;
      quantite: string;
      unite?: string | null;
      prix_unitaire?: MontantVu;
      remise?: MontantVu;
      traitement?: { id: string } | null;
      traitement_impossible?: boolean;
      operation?: string | null;
    }[];
    validite?: string | null;
    // Story 6.2 : la date d'un brouillon de facture ; relue comme la validité d'un devis.
    echeance?: string | null;
    notes?: string | null;
    conditions?: string | null;
    exclusions?: Declaree[];
  };
  // Une facture lue porte son échéance là où le devis porte sa validité.
  const enVue = (v: Vue): Vue => (facture ? { ...v, validite: v.echeance ?? null } : v);
  async function lireBrouillon(demande: string) {
    if (facture) return client.GET('/api/v1/factures/{id}', { params: { path: { id: demande } } });
    return client.GET('/api/v1/devis/{id}', { params: { path: { id: demande } } });
  }

  let id = $state('');
  // Story 4.11 : par (prélèvement, sorte), déclarée ou non, et son motif.
  let declarees = $state<Record<string, { oui: boolean; motif: string }>>({});
  const cleExclusion = (e: { prelevement: string; sorte: string }) => `${e.prelevement}/${e.sorte}`;
  let version = $state(0);
  // Story 4.4 : la monnaie de mon pays (code et décimales), si le pays est choisi.
  let monnaie = $state<{ code: string } | null>(null);
  let regle = $state<Regle | null>(null);
  let ecriture = $state<'creer' | 'modifier'>('creer');
  let clients = $state<Resume[] | null>(null);
  let clientId = $state('');
  let lignes = $state<Ligne[]>([]);
  let validite = $state('');
  let notes = $state('');
  let conditions = $state('');
  let erreur = $state<string | null>(null);
  let dejaLa = $state(false);
  let enLigne = $state<Vue | null>(null);
  let versionEnLigne = $state(0);
  let supprimeAilleurs = $state(false);
  // Story 3.6 : le panneau « nouveau client », dans le même îlot ; la saisie du brouillon reste.
  let panneau = $state(false);
  let nomPanneau = $state('');
  let introuvable = $state(false);
  let pret = $state(false);
  let envoi = $state(false);
  // Story 4.3 : ouvert sans réseau (nouveau brouillon seulement) ; gardé sur l'appareil.
  let horsReseau = $state(false);
  let garde = $state(false);
  let prochaine = 0;
  // Story 3.5 : chercher le client par une partie de son nom, comme dans la liste des clients.
  let texteClient = $state('');
  let resultats = $state<Resume[] | null>(null);
  let affinezClients = $state(false);
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  let demande = 0;
  // Les clients proposés : ceux trouvés (ou tous, sans texte), et toujours celui déjà choisi.
  const proposes = $derived.by(() => {
    const base = resultats ?? clients ?? [];
    const choisi = (clients ?? []).find((c) => c.id === clientId) ?? (clientId && clientNom ? { id: clientId, nom: clientNom } : null);
    return choisi && !base.some((c) => c.id === choisi.id) ? [choisi, ...base] : base;
  });
  let clientNom = $state('');

  async function chercherClient(texte: string) {
    const n = ++demande;
    try {
      const { data, response } = await client.GET('/api/v1/clients', { params: { query: texte.trim() ? { texte } : {} } });
      if (n !== demande) return;
      if (data) {
        resultats = texte.trim() ? data.clients.map((c) => ({ id: c.id, nom: c.nom })) : null;
        affinezClients = data.affinez;
      } else if (response.status !== 401 && response.status !== 400) erreur = commun.indisponible;
    } catch {
      if (n === demande) erreur = commun.reseau;
    }
  }

  function frappeClient() {
    clearTimeout(minuterie);
    minuterie = setTimeout(() => chercherClient(texteClient), 300);
  }

  const aujourdHui = () => {
    const d = new Date();
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  };
  const validitePassee = $derived(/^\d{4}-\d{2}-\d{2}$/.test(validite) && validite < aujourdHui());

  function remplir(v: Vue) {
    id = v.id;
    version = v.version;
    clientId = v.client?.id ?? '';
    clientNom = v.client?.nom ?? '';
    lignes = v.lignes.map((l) => ({
      cle: prochaine++,
      designation: l.designation,
      quantite: l.quantite.replace('.', ','),
      unite: l.unite ?? '',
      // Un prix gardé dans une autre monnaie que celle du pays (pays changé) n'est pas repris : il
      // redevient « non renseigné » plutôt que d'être relu dans la nouvelle monnaie (S4V1-E28).
      prix: l.prix_unitaire && l.prix_unitaire.monnaie === monnaie?.code ? l.prix_unitaire.saisie : '',
      remise: l.remise && l.remise.monnaie === monnaie?.code ? l.remise.saisie : '',
      traitement: l.traitement?.id ?? '',
      operation: l.operation ?? '',
      impossible: l.traitement_impossible ?? false,
    }));
    validite = v.validite ?? '';
    notes = v.notes ?? '';
    conditions = v.conditions ?? '';
    declarees = Object.fromEntries((v.exclusions ?? []).map((e) => [cleExclusion(e), { oui: true, motif: e.motif }]));
  }

  onMount(async () => {
    ecriture = mode;
    try {
      const lue = await client.GET('/api/v1/entreprise/regle-des-lignes');
      monnaie = lue.data?.monnaie ?? null;
      regle = lue.data?.pays_choisi ? lue.data : null;
      if (mode === 'creer') id = crypto.randomUUID();
      else {
        const demande = new URLSearchParams(window.location.search).get('id') ?? '';
        const { data, response } = await lireBrouillon(demande);
        if (data) remplir(enVue(data as Vue));
        else if (response.status === 404) introuvable = true;
        else if (response.status !== 401) erreur = commun.indisponible;
      }
      const { data, response } = await client.GET('/api/v1/clients');
      if (data) clients = data.clients.map((c) => ({ id: c.id, nom: c.nom }));
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      if (mode === 'creer' && !id && !facture) {
        horsReseau = true;
        id = crypto.randomUUID();
      } else erreur = commun.reseau;
    }
    pret = true;
  });

  function ajouter() {
    lignes = [...lignes, { cle: prochaine++, designation: '', quantite: '1', unite: '', prix: '', remise: '', traitement: '', operation: '', impossible: false }];
  }
  function retirer(i: number) {
    lignes = lignes.filter((_, j) => j !== i);
  }
  function deplacer(i: number, sens: -1 | 1) {
    const j = i + sens;
    if (j < 0 || j >= lignes.length) return;
    const copie = [...lignes];
    [copie[i], copie[j]] = [copie[j], copie[i]];
    lignes = copie;
  }

  const facultatif = (v: string) => (v.trim() ? v : null);

  // Story 4.3 : sans réseau, l'appareil refuse ce que le service refuserait d'emblée (4.1) : une
  // désignation vide, une quantité qui n'est pas un nombre plus grand que zéro. Rien n'est calculé.
  function refusSurLAppareil(): string[] {
    const refus: string[] = [];
    lignes.forEach((l, i) => {
      if (!l.designation.trim()) refus.push(tsr.designation(i + 1));
      if (!/^\s*\d+(?:[.,]\d+)?\s*$/.test(l.quantite) || !/[1-9]/.test(l.quantite)) refus.push(tsr.quantite(i + 1));
    });
    return refus;
  }

  // Garder la création sur l'appareil, pour le compte courant ; un échec est dit aussitôt.
  async function garderSurLAppareil(corps: Record<string, unknown>) {
    if (!compteCourant()) {
      erreur = ta.compteInconnu;
      return;
    }
    try {
      const premiere = lignes.find((l) => l.designation.trim())?.designation.trim() ?? '';
      await garder('devis', id, corps, premiere);
      garde = true;
      if (navigator.onLine) rejouer();
    } catch {
      erreur = ta.impossible;
    }
  }

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    dejaLa = false;
    if (horsReseau) {
      const refus = refusSurLAppareil();
      if (refus.length) {
        erreur = refus.join(' ');
        return;
      }
      envoi = true;
      await garderSurLAppareil({
        lignes: lignes.map((l) => ({
          designation: l.designation,
          quantite: l.quantite,
          unite: facultatif(l.unite),
          // Le prix tel que tapé ; la monnaie du compte est posée au rejeu, lue au service.
          prix_unitaire: l.prix.trim() ? { montant: l.prix } : null,
          remise: l.remise.trim() ? { montant: l.remise } : null,
        })),
        validite: facultatif(validite),
        notes: facultatif(notes),
        conditions: facultatif(conditions),
      });
      envoi = false;
      return;
    }
    envoi = true;
    const saisie = {
      client_id: clientId || null,
      lignes: lignes.map((l) => ({
        designation: l.designation,
        quantite: l.quantite,
        unite: facultatif(l.unite),
        // Story 4.4 : vide, « non renseigné » ; sinon le nombre tapé, dans la monnaie du compte.
        prix_unitaire: monnaie && l.prix.trim() ? { montant: l.prix, monnaie: monnaie.code } : null,
        remise: monnaie && l.remise.trim() ? { montant: l.remise, monnaie: monnaie.code } : null,
        // Story 4.5 : un régime à traitement imposé n'envoie aucun traitement (le service le pose).
        traitement: regle && !regle.impose && l.traitement && !l.impossible ? l.traitement : null,
        operation: regle && regle.natures.length && l.operation ? l.operation : null,
      })),
      validite: facultatif(validite),
      notes: facultatif(notes),
      conditions: facultatif(conditions),
      exclusions: (regle?.exclusions ?? [])
        .filter((e) => declarees[cleExclusion(e)]?.oui)
        .map((e) => ({ prelevement: e.prelevement, sorte: e.sorte, motif: declarees[cleExclusion(e)].motif })),
    };
    try {
      const { validite: echeance, ...sansDate } = saisie;
      const { data, error, response } = facture
        ? ecriture === 'creer'
          ? await client.POST('/api/v1/factures', { body: { id, ...sansDate, echeance } })
          : await client.PUT('/api/v1/factures/{id}', { params: { path: { id } }, body: { version, ...sansDate, echeance } })
        : ecriture === 'creer'
          ? await client.POST('/api/v1/devis', { body: { id, ...saisie } })
          : await client.PUT('/api/v1/devis/{id}', { params: { path: { id } }, body: { version, ...saisie } });
      if (data) {
        window.location.assign(`${pages}/fiche/?id=${encodeURIComponent(data.id)}`);
        return;
      }
      // Story 3.7 : 422, le client choisi est archivé ; le message du service le dit.
      if (response.status === 400 || response.status === 422) erreur = messageErreur(error, response.status);
      else if (response.status === 404) {
        // Le brouillon supprimé ailleurs, ou le client choisi qui n'existe plus : la relecture le dit.
        const relu = ecriture === 'modifier' ? await lireBrouillon(id) : null;
        if (relu && relu.response.status === 404) supprimeAilleurs = true;
        else erreur = t.clientIntrouvable;
      } else if (response.status === 409) {
        const conflit = error as { en_ligne?: { version: number; donnee: Vue } } | undefined;
        if (ecriture === 'creer') dejaLa = true;
        else if (conflit?.en_ligne) {
          enLigne = enVue(conflit.en_ligne.donnee);
          versionEnLigne = conflit.en_ligne.version;
        } else erreur = commun.indisponible;
      } else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      // Story 4.3 : plus de réseau à l'envoi d'une création : elle est gardée sur l'appareil.
      if (ecriture === 'creer' && !facture) await garderSurLAppareil({ ...saisie });
      else erreur = commun.reseau;
    }
    envoi = false;
    await tick();
    document.querySelector('#supprime-ailleurs, #brouillon-devis form [role="alert"]')?.scrollIntoView({ block: 'center' });
  }

  // Story S1 : les deux versions entières, dans le même ordre.
  const quantite = (q: string) => q.replace('.', ',');
  const lignesDe = (client: string, ls: { designation: string; quantite: string; unite?: string | null }[], val: string, n: string, c: string) => [
    { libelle: champs.client, valeur: client },
    { libelle: champs.lignes, valeur: ls.map((l) => `${l.designation} — ${quantite(l.quantite)}${l.unite ? ` ${l.unite}` : ''}`).join('\n') },
    { libelle: champs.validite, valeur: val ? dateLongue(val) : '' },
    { libelle: champs.notes, valeur: n },
    { libelle: champs.conditions, valeur: c },
  ];
  const nomDuClient = (id: string) => (id ? (proposes.find((c) => c.id === id)?.nom ?? clientNom) : etats.aRattacher);
  const mienne = $derived(lignesDe(nomDuClient(clientId), lignes.map((l) => ({ designation: l.designation, quantite: l.quantite, unite: l.unite })), validite, notes, conditions));
  const laVersionEnLigne = $derived(enLigne ? lignesDe(enLigne.client?.nom ?? etats.aRattacher, enLigne.lignes, enLigne.validite ?? '', enLigne.notes ?? '', enLigne.conditions ?? '') : []);

  function garderLaMienne() {
    version = versionEnLigne;
    enLigne = null;
    document.querySelector<HTMLFormElement>('#brouillon-devis form')?.requestSubmit();
  }
  function garderEnLigne() {
    if (enLigne) window.location.assign(`${pages}/fiche/?id=${encodeURIComponent(enLigne.id)}`);
  }
  function revenir() {
    enLigne = null;
  }
  // Story 3.6 : ouvrir le panneau (vide, ou avec le nom tapé dans la recherche) ; le client créé est
  // choisi, puis le brouillon s'enregistre avec lui et toute sa saisie, en une écriture.
  function ouvrirPanneau(nom: string) {
    nomPanneau = nom;
    panneau = true;
  }
  function clientCree(c: { id: string; nom: string }) {
    clients = [...(clients ?? []).filter((x) => x.id !== c.id), c];
    clientId = c.id;
    clientNom = c.nom;
    panneau = false;
    texteClient = '';
    resultats = null;
    // Le formulaire réapparaît : l'envoyer au rendu suivant.
    setTimeout(() => document.querySelector<HTMLFormElement>('#brouillon-devis form')?.requestSubmit(), 0);
  }

  // Supprimé ailleurs : le recréer tel que saisi (même identifiant, création rejouable), ou abandonner.
  function recreer() {
    supprimeAilleurs = false;
    ecriture = 'creer';
    document.querySelector<HTMLFormElement>('#brouillon-devis form')?.requestSubmit();
  }

  const retour = $derived(mode === 'creer' || !id ? `${pages}/` : `${pages}/fiche/?id=${encodeURIComponent(id)}`);
</script>

<section id="brouillon-devis" data-etat={!pret ? 'chargement' : introuvable ? 'introuvable' : garde ? 'garde' : enLigne ? 'conflit' : 'saisie'} data-id={id} data-reseau={horsReseau ? 'absent' : undefined}>
  {#if garde}
    <p id="garde" class="information" role="status">{tsr.garde}</p>
    <EnAttente sorte="devis" />
    <p><a id="autre-devis" class="bouton" href="/app/devis/nouveau/">{tsr.autre}</a></p>
  {:else if introuvable}
    <p id="introuvable" class="erreur" role="alert">{mode === 'creer' ? t.clientIntrouvable : tm.introuvable}</p>
    <p><a class="lien-secondaire" href={`${pages}/`}>{tm.retour}</a></p>
  {:else}
  {#if enLigne}
    <div id="conflit">
      <DeuxVersions {mienne} enLigne={laVersionEnLigne} envoi={envoi} {garderLaMienne} {garderEnLigne} {revenir} />
    </div>
  {/if}
  {#if supprimeAilleurs}
    <div id="supprime-ailleurs" class="erreur" role="alert">
      <p>{tv.supprimeAilleurs}</p>
      <p class="gestes-versions">
        <button id="recreer" class="bouton" type="button" onclick={recreer}>{tv.recreer}</button>
        <a id="abandonner-recreation" class="lien-secondaire" href={`${pages}/`}>{tv.abandonner}</a>
      </p>
    </div>
  {/if}
  {#if panneau}
    <PanneauClient nomInitial={nomPanneau} onCree={clientCree} onAbandon={() => (panneau = false)} />
  {/if}
  <form class="formulaire" onsubmit={enregistrer} novalidate hidden={panneau}>
    {#if horsReseau}
      <p id="sans-reseau" class="information">{tsr.intro}</p>
      <EnAttente sorte="devis" />
    {:else}
    <label for="client">{champs.client}</label>
    {/if}
    {#if horsReseau}
      <!-- Story 4.3 : sans réseau, aucun client n'est proposé (O1). -->
    {:else if clients === null}
      <p class="note">{t.chargementClients}</p>
    {:else}
      {#if clients.length > 0 || texteClient}
        <label for="recherche-client" class="libelle-recherche">{tr.libelle}</label>
        <input id="recherche-client" class="recherche" type="search" bind:value={texteClient} oninput={frappeClient} autocomplete="off" enterkeyhint="search" />
      {/if}
      <select id="client" bind:value={clientId}>
        <option value="">{champs.sansClient}</option>
        {#each proposes as c (c.id)}
          <option value={c.id}>{c.nom}</option>
        {/each}
      </select>
      <p><button id="nouveau-client-brouillon" class="geste" type="button" onclick={() => ouvrirPanneau('')}>{tp.ouvrir}</button></p>
      {#if resultats && resultats.length === 0}
        <p id="recherche-aucun" class="information">{tr.aucun}</p>
        <p><button id="creer-client-recherche" class="geste" type="button" onclick={() => ouvrirPanneau(texteClient)}>{tr.creer}</button></p>
      {:else if resultats && affinezClients}
        <p id="recherche-affinez" class="information">{tr.affinez}</p>
      {/if}
      {#if clients.length === 0 && !texteClient}
        <p id="aucun-client" class="information">{t.aucunClient}</p>
        <p><button id="ajouter-client" class="geste" type="button" onclick={() => ouvrirPanneau('')}>{t.ajouterClient}</button></p>
      {/if}
    {/if}

    <fieldset class="lignes-devis">
      <legend>{champs.lignes}</legend>
      {#if lignes.length === 0}
        <p id="aucune-ligne" class="note">{t.aucuneLigne}</p>
      {/if}
      <ol class="liste-lignes">
        {#each lignes as l, i (l.cle)}
          <li class="ligne-devis" data-rang={i + 1}>
            <p class="libelle">{t.ligne} {i + 1}</p>
            <label for={`designation-${l.cle}`}>{champs.designation}</label>
            <input id={`designation-${l.cle}`} class="designation" type="text" bind:value={l.designation} autocomplete="off" />
            <div class="quantite-unite">
              <span>
                <label for={`quantite-${l.cle}`}>{champs.quantite}</label>
                <input id={`quantite-${l.cle}`} class="quantite" type="text" inputmode="decimal" bind:value={l.quantite} autocomplete="off" />
              </span>
              <span>
                <label for={`unite-${l.cle}`}>{champs.unite} <span class="note">{champs.facultatif}</span></label>
                <input id={`unite-${l.cle}`} class="unite" type="text" bind:value={l.unite} autocomplete="off" />
              </span>
            </div>
            {#if monnaie || horsReseau}
              <div class="quantite-unite prix-remise">
                <span>
                  <label for={`prix-${l.cle}`}>{champs.prix}</label>
                  <input id={`prix-${l.cle}`} class="prix" type="text" inputmode="decimal" bind:value={l.prix} autocomplete="off" />
                </span>
                <span>
                  <label for={`remise-${l.cle}`}>{champs.remise} <span class="note">{champs.facultatif}</span></label>
                  <input id={`remise-${l.cle}`} class="remise" type="text" inputmode="decimal" bind:value={l.remise} autocomplete="off" />
                </span>
              </div>
              <p class="note monnaie-ligne">{monnaie ? champs.enMonnaie(monnaie.code) : tsr.prix}</p>
            {/if}
            {#if regle && !regle.impose && regle.traitements.length}
              <label for={`traitement-${l.cle}`}>{champs.traitement}</label>
              <select id={`traitement-${l.cle}`} class="traitement" bind:value={l.traitement} onchange={() => (l.impossible = false)}>
                <option value="">{champs.nonRenseigneChoix}</option>
                {#each regle.traitements as x (x.id)}<option value={x.id}>{x.libelle}</option>{/each}
              </select>
              {#if l.impossible}<p class="information traitement-impossible">{champs.traitementImpossible}</p>{/if}
            {/if}
            {#if regle && regle.natures.length}
              <label for={`nature-${l.cle}`}>{champs.nature}</label>
              <select id={`nature-${l.cle}`} class="nature" bind:value={l.operation}>
                <option value="">{champs.nonRenseigneChoix}</option>
                {#each regle.natures as n (n)}<option value={n}>{nomDeNature(n)}</option>{/each}
              </select>
            {/if}
            <div class="gestes-ligne">
              <button type="button" class="geste monter" onclick={() => deplacer(i, -1)} disabled={i === 0}>{t.monter}</button>
              <button type="button" class="geste descendre" onclick={() => deplacer(i, 1)} disabled={i === lignes.length - 1}>{t.descendre}</button>
              <button type="button" class="geste retirer" onclick={() => retirer(i)}>{t.retirer}</button>
            </div>
          </li>
        {/each}
      </ol>
      <button id="ajouter-ligne" type="button" class="geste" onclick={ajouter}>{t.ajouterLigne}</button>
    </fieldset>
    {#if horsReseau}<p id="montants-en-ligne" class="note">{tsr.montants}</p>{/if}

    <label for="validite">{champs.validite} <span class="note">{champs.facultatif}</span></label>
    <input id="validite" type="date" bind:value={validite} />
    {#if validitePassee}<p id="validite-passee" class="information">{t.validitePassee}</p>{/if}
    {#if regle && regle.exclusions.length}
      <fieldset id="exclusions" class="choix choix-colonne">
        <legend>{tc.exclusions}</legend>
        <p class="note">{tc.exclusionsIntro}</p>
        {#each regle.exclusions as e (cleExclusion(e))}
          {@const cle = cleExclusion(e)}
          <label><input type="checkbox" class="exclusion" checked={declarees[cle]?.oui ?? false} onchange={(ev) => (declarees = { ...declarees, [cle]: { oui: ev.currentTarget.checked, motif: declarees[cle]?.motif ?? '' } })} /> {tc.sorte(e.sorte, e.libelle)}</label>
          {#if declarees[cle]?.oui}
            <label for={`motif-${cle}`}>{tc.motif}</label>
            <input id={`motif-${cle}`} class="motif-exclusion" type="text" bind:value={declarees[cle].motif} autocomplete="off" />
          {/if}
        {/each}
      </fieldset>
    {/if}
    {#if regle?.interdictions}<p id="texte-libre-non-controle" class="information">{champs.texteLibre}</p>{/if}
    <label for="notes">{champs.notes} <span class="note">{champs.facultatif}</span></label>
    <textarea id="notes" bind:value={notes} rows="3"></textarea>
    <label for="conditions">{champs.conditions} <span class="note">{champs.facultatif}</span></label>
    <textarea id="conditions" bind:value={conditions} rows="3"></textarea>
    <button id="enregistrer" type="submit" disabled={envoi}>{mode === 'creer' ? t.enregistrer : tm.enregistrer}</button>
    {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
    {#if dejaLa}
      <p id="deja-la" class="erreur" role="alert">{t.dejaEnregistre}</p>
      <p><a class="lien-secondaire" href={`${pages}/fiche/?id=${encodeURIComponent(id)}`}>{t.ouvrir}</a></p>
    {/if}
  </form>
  <p hidden={panneau}><a id="abandonner" class="lien-secondaire" href={retour}>{t.annuler}</a></p>
  {/if}
</section>
