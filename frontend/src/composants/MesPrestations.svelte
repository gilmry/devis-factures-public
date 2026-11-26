<script lang="ts">
  // Mes prestations (story 4.13) : les prestations habituelles du compte, rangées par désignation
  // (ordre du service), cherchées par une partie de leur désignation (même pliage que 3.5, au plus 50,
  // « affinez » au-delà) ; en enregistrer une (au moins sa désignation ; unité, prix hors taxe,
  // traitement et nature facultatifs), la modifier, la supprimer après une confirmation dans la page,
  // depuis la version montrée (changée ailleurs : rien n'est écrasé, la liste est relue). **Aucune
  // monnaie n'est envoyée** : le prix tapé est lu par le service dans la monnaie du profil du compte,
  // qu'il pose ; l'écran ne met en forme aucun montant (NF-15), il montre le texte `affiche`. En ligne
  // seulement (N1) : rien n'est gardé sur l'appareil, la liste ne vit que le temps de l'affichage.
  // Écrit à neuf.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { nomDeNature } from '../textes/devis';
  import { formulaire as tf, liste as t, recherche as tr } from '../textes/prestations';

  type Prestation = {
    id: string;
    version: number;
    designation: string;
    unite?: string | null;
    prix_unitaire?: { affiche: string; saisie: string } | null;
    traitement?: { id: string; libelle: string } | null;
    traitement_impossible: boolean;
    operation?: string | null;
  };
  type Regle = { traitements: { id: string; libelle: string }[]; impose?: { id: string } | null; natures: string[] };
  type Saisie = { id: string; version: number; designation: string; unite: string; prix: string; traitement: string; operation: string };

  let prestations = $state<Prestation[] | null>(null);
  let affinez = $state(false);
  let texte = $state('');
  let cherche = $state('');
  let erreur = $state<string | null>(null);
  let regle = $state<Regle | null>(null);
  let saisie = $state<Saisie | null>(null);
  let refus = $state<string | null>(null);
  let annonce = $state<string | null>(null);
  let aSupprimer = $state<Prestation | null>(null);
  let envoi = $state(false);
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  let demande = 0;

  async function lire(x: string) {
    const n = ++demande;
    try {
      const { data, error, response } = await client.GET('/api/v1/prestations', { params: { query: x.trim() ? { texte: x } : {} } });
      if (n !== demande) return; // une frappe plus récente a sa propre réponse
      erreur = null;
      if (data) {
        prestations = data.prestations;
        affinez = data.affinez;
        cherche = x.trim();
      } else if (response.status === 400) erreur = messageErreur(error, response.status);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      if (n === demande) erreur = commun.reseau;
    }
  }

  async function lireLaRegle() {
    try {
      const { data } = await client.GET('/api/v1/entreprise/regle-des-lignes');
      regle = data?.pays_choisi ? data : null;
    } catch {
      regle = null;
    }
  }

  function frappe() {
    clearTimeout(minuterie);
    minuterie = setTimeout(() => lire(texte), 300);
  }

  onMount(() => {
    lire('');
    lireLaRegle();
    const effacer = () => {
      prestations = null;
      saisie = null;
    };
    const relire = (e: PageTransitionEvent) => e.persisted && lire(texte);
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    return () => {
      clearTimeout(minuterie);
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
    };
  });

  function nouvelle() {
    annonce = null;
    refus = null;
    aSupprimer = null;
    saisie = { id: '', version: 0, designation: '', unite: '', prix: '', traitement: '', operation: '' };
  }

  function modifier(p: Prestation) {
    annonce = null;
    refus = null;
    aSupprimer = null;
    saisie = {
      id: p.id,
      version: p.version,
      designation: p.designation,
      unite: p.unite ?? '',
      prix: p.prix_unitaire?.saisie ?? '',
      traitement: p.traitement_impossible ? '' : (p.traitement?.id ?? ''),
      operation: p.operation ?? '',
    };
  }

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (!saisie || envoi) return;
    if (!saisie.designation.trim()) {
      refus = tf.designationObligatoire;
      return;
    }
    envoi = true;
    refus = null;
    const corps = {
      designation: saisie.designation,
      unite: saisie.unite.trim() || null,
      prix_unitaire: regle && saisie.prix.trim() ? saisie.prix : null,
      traitement: regle && !regle.impose && saisie.traitement ? saisie.traitement : null,
      operation: regle && regle.natures.length && saisie.operation ? saisie.operation : null,
    };
    try {
      const creation = !saisie.id;
      const { error, response } = creation
        ? await client.POST('/api/v1/prestations', { body: { id: crypto.randomUUID(), ...corps } })
        : await client.PUT('/api/v1/prestations/{id}', { params: { path: { id: saisie.id } }, body: { version: saisie.version, ...corps } });
      if (response.ok) {
        saisie = null;
        annonce = creation ? tf.enregistree : tf.modifiee;
        await lire(texte);
      } else if (response.status === 409 || response.status === 404) {
        saisie = null;
        annonce = tf.conflit;
        await lire(texte);
      } else if (response.status === 400) refus = messageErreur(error, response.status);
      else if (response.status !== 401) refus = commun.indisponible;
    } catch {
      refus = commun.reseau;
    }
    envoi = false;
  }

  async function supprimer() {
    if (!aSupprimer || envoi) return;
    envoi = true;
    try {
      const { response } = await client.DELETE('/api/v1/prestations/{id}', { params: { path: { id: aSupprimer.id } }, body: { version: aSupprimer.version } });
      if (response.status === 204 || response.status === 404) annonce = tf.supprimee;
      else if (response.status === 409) annonce = tf.conflit;
      else if (response.status !== 401) erreur = commun.indisponible;
      aSupprimer = null;
      await lire(texte);
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }

  const etat = $derived(erreur ? 'erreur' : prestations === null ? 'chargement' : prestations.length ? 'liste' : cherche ? 'aucun-resultat' : 'vide');
</script>

<section id="prestations" data-etat={etat} data-cherche={cherche} data-saisie={saisie ? (saisie.id ? 'modification' : 'nouvelle') : ''}>
  <p class="note">{t.enLigneSeulement}</p>
  {#if annonce}<p id="annonce" class="information" role="status">{annonce}</p>{/if}
  {#if saisie}
    <form id="formulaire-prestation" class="formulaire" onsubmit={enregistrer} novalidate>
      <h2 class="titre-lignes">{saisie.id ? tf.modification : tf.nouvelle}</h2>
      <label for="designation">{tf.designation}</label>
      <input id="designation" type="text" bind:value={saisie.designation} maxlength="300" autocomplete="off" />
      <label for="unite">{tf.unite} <span class="note">{tf.facultatif}</span></label>
      <input id="unite" type="text" bind:value={saisie.unite} maxlength="20" autocomplete="off" />
      {#if regle}
        <label for="prix">{tf.prix} <span class="note">{tf.facultatif}</span></label>
        <input id="prix" type="text" inputmode="decimal" bind:value={saisie.prix} autocomplete="off" />
        {#if !regle.impose && regle.traitements.length}
          <label for="traitement">{tf.traitement} <span class="note">{tf.facultatif}</span></label>
          <select id="traitement" bind:value={saisie.traitement}>
            <option value="">{tf.nonRenseigne}</option>
            {#each regle.traitements as x (x.id)}<option value={x.id}>{x.libelle}</option>{/each}
          </select>
        {/if}
        {#if regle.natures.length}
          <label for="operation">{tf.operation} <span class="note">{tf.facultatif}</span></label>
          <select id="operation" bind:value={saisie.operation}>
            <option value="">{tf.nonRenseigne}</option>
            {#each regle.natures as n (n)}<option value={n}>{nomDeNature(n)}</option>{/each}
          </select>
        {/if}
      {:else}
        <p id="prix-sans-pays" class="note">{tf.prixSansPays}</p>
      {/if}
      {#if refus}<p id="refus" class="erreur" role="alert">{refus}</p>{/if}
      <p class="gestes-ligne">
        <button id="enregistrer" type="submit" disabled={envoi}>{tf.enregistrer}</button>
        <button id="annuler" class="geste" type="button" onclick={() => (saisie = null)}>{tf.annuler}</button>
      </p>
    </form>
  {:else}
    <p><button id="ajouter" class="bouton" type="button" onclick={nouvelle}>{t.ajouter}</button></p>
  {/if}
  <label for="recherche" class="libelle-recherche">{tr.libelle}</label>
  <input id="recherche" class="recherche" type="search" bind:value={texte} oninput={frappe} autocomplete="off" enterkeyhint="search" />
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if prestations === null}
    <p class="note">{t.chargement}</p>
  {:else if prestations.length === 0 && cherche}
    <p id="aucun-resultat" class="information">{tr.aucun}</p>
  {:else if prestations.length === 0}
    <p id="aucune-prestation" class="information">{t.vide}</p>
  {:else}
    <ul class="liste-fiches">
      {#each prestations as p (p.id)}
        <li class="prestation" data-id={p.id}>
          <span class="nom-fiche texte-saisi">{p.designation}</span>
          <span class="detail-fiche">
            {#if p.prix_unitaire}{p.prix_unitaire.affiche}{:else}{t.sansPrix}{/if}{#if p.unite}{' · '}{p.unite}{/if}{#if p.traitement}{' · '}{p.traitement.libelle}{/if}
          </span>
          {#if p.traitement_impossible}<span class="detail-fiche note traitement-impossible">{tf.traitementImpossible}</span>{/if}
          {#if aSupprimer?.id === p.id}
            <span class="information confirmer-suppression" role="alert">
              {tf.confirmerSuppression}
              <span class="gestes-ligne">
                <button class="bouton danger confirmer" type="button" disabled={envoi} onclick={supprimer}>{tf.confirmer}</button>
                <button class="geste garder" type="button" onclick={() => (aSupprimer = null)}>{tf.garder}</button>
              </span>
            </span>
          {:else}
            <span class="gestes-ligne">
              <button class="geste modifier" type="button" onclick={() => modifier(p)}>{t.modifier}</button>
              <button class="geste supprimer" type="button" onclick={() => { annonce = null; aSupprimer = p; }}>{t.supprimer}</button>
            </span>
          {/if}
        </li>
      {/each}
    </ul>
    {#if affinez}<p id="affinez" class="information">{tr.affinez}</p>{/if}
  {/if}
</section>

<style>
  /* Une prestation par rangée : désignation, détail, puis ses gestes (téléphone d'abord). */
  .prestation { display: flex; flex-direction: column; gap: 0.25rem; padding: 0.75rem 0; }
  .prestation .gestes-ligne { margin-top: 0.25rem; }
  .confirmer-suppression { display: flex; flex-direction: column; gap: 0.5rem; padding: 0.75rem; border-radius: 0.5rem; }
</style>
