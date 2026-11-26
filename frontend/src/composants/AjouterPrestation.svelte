<script lang="ts">
  // Ajouter une prestation habituelle à un brouillon (story 4.13), depuis sa fiche : chercher une
  // prestation (même recherche que « Mes prestations »), la choisir, saisir la quantité, ajouter. Le
  // service copie la ligne en fin de brouillon **depuis la version montrée** : un double appui ou un
  // brouillon modifié ailleurs est un conflit, jamais une ligne de trop ; la fiche montre alors la
  // version en ligne (relue). Ce que la règle du jour n'offre plus est laissé « non renseigné » par le
  // service, qui le dit : l'écran affiche ses avertissements tels quels. Les montants sont ceux du
  // service (NF-15). En ligne seulement (N1) : sans réseau, le geste n'est pas proposé. Écrit à neuf.
  // Story 6.2 : le même geste sur un brouillon de facture (`sorte="facture"`), par sa route.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { ajout as t, liste as tl, recherche as tr } from '../textes/prestations';

  type Choix = { id: string; designation: string; unite?: string | null; prix_unitaire?: { affiche: string } | null };
  let { devis, version, ajoutee, sorte = 'devis' }: { devis: string; version: number; ajoutee: (vue: unknown | null) => void; sorte?: 'devis' | 'facture' } = $props();

  let ouvert = $state(false);
  let reseau = $state(true);
  let prestations = $state<Choix[] | null>(null);
  let affinez = $state(false);
  let texte = $state('');
  let choisie = $state('');
  let quantite = $state('1');
  let refus = $state<string | null>(null);
  let annonce = $state<string | null>(null);
  let avertissements = $state<string[]>([]);
  let envoi = $state(false);
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  let demande = 0;

  async function lire(x: string) {
    const n = ++demande;
    try {
      const { data, error, response } = await client.GET('/api/v1/prestations', { params: { query: x.trim() ? { texte: x } : {} } });
      if (n !== demande) return;
      refus = null;
      if (data) {
        prestations = data.prestations;
        affinez = data.affinez;
        if (!prestations.some((p) => p.id === choisie)) choisie = '';
      } else if (response.status === 400) refus = messageErreur(error, response.status);
      else if (response.status !== 401) refus = commun.indisponible;
    } catch {
      if (n === demande) refus = commun.reseau;
    }
  }

  function frappe() {
    clearTimeout(minuterie);
    minuterie = setTimeout(() => lire(texte), 300);
  }

  onMount(() => {
    reseau = navigator.onLine;
    const suivre = () => (reseau = navigator.onLine);
    window.addEventListener('online', suivre);
    window.addEventListener('offline', suivre);
    return () => {
      clearTimeout(minuterie);
      window.removeEventListener('online', suivre);
      window.removeEventListener('offline', suivre);
    };
  });

  function ouvrir() {
    ouvert = true;
    annonce = null;
    avertissements = [];
    lire(texte);
  }

  async function ajouter(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    if (!choisie) {
      refus = t.choisir;
      return;
    }
    envoi = true;
    refus = null;
    try {
      const corps = { params: { path: { id: devis } }, body: { version, prestation_id: choisie, quantite } };
      const { data, error, response } =
        sorte === 'facture' ? await client.POST('/api/v1/factures/{id}/prestations', corps) : await client.POST('/api/v1/devis/{id}/prestations', corps);
      if (data) {
        avertissements = data.avertissements;
        annonce = t.ajoutee;
        ouvert = false;
        quantite = '1';
        ajoutee('facture' in data ? data.facture : data.devis);
      } else if (response.status === 409) {
        // La fiche se relit : la version en ligne, avec ses montants calculés par le service.
        annonce = t.conflit;
        ouvert = false;
        ajoutee(null);
      } else if (response.status === 404) {
        refus = t.disparue;
        await lire(texte);
      } else if (response.status === 400) refus = messageErreur(error, response.status);
      else if (response.status !== 401) refus = commun.indisponible;
    } catch {
      refus = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="ajout-prestation" data-etat={ouvert ? 'ouvert' : 'ferme'}>
  {#if annonce}<p id="annonce-ajout" class="information" role="status">{annonce}</p>{/if}
  {#if avertissements.length}
    <div id="avertissements-ajout" class="information" role="alert">
      <p>{t.avertissement}</p>
      <ul>{#each avertissements as a (a)}<li class="avertissement-ajout">{a}</li>{/each}</ul>
    </div>
  {/if}
  {#if !reseau}
    <p id="ajout-en-ligne-seulement" class="note">{t.enLigneSeulement}</p>
  {:else if !ouvert}
    <p><button id="ouvrir-ajout" class="geste" type="button" onclick={ouvrir}>{t.ouvrir}</button></p>
  {:else}
    <form id="formulaire-ajout" class="formulaire" onsubmit={ajouter} novalidate>
      <h2 class="titre-lignes">{t.titre}</h2>
      <label for="recherche-prestation" class="libelle-recherche">{tr.libelle}</label>
      <input id="recherche-prestation" class="recherche" type="search" bind:value={texte} oninput={frappe} autocomplete="off" enterkeyhint="search" />
      {#if prestations === null}
        <p class="note">{tl.chargement}</p>
      {:else if prestations.length === 0 && texte.trim()}
        <p id="aucun-resultat-ajout" class="information">{tr.aucun}</p>
      {:else if prestations.length === 0}
        <p id="aucune-prestation-ajout" class="information">{t.aucune}</p>
        <p><a id="creer-prestations" class="lien-secondaire" href="/app/prestations/">{t.creer}</a></p>
      {:else}
        <fieldset class="choix-prestations">
          <legend class="libelle">{t.titre}</legend>
          {#each prestations as p (p.id)}
            <label class="choix-prestation" data-id={p.id}>
              <input type="radio" name="prestation" value={p.id} bind:group={choisie} />
              <span class="texte-saisi">{p.designation}</span>
              <span class="detail-fiche">{#if p.prix_unitaire}{p.prix_unitaire.affiche}{:else}{tl.sansPrix}{/if}{#if p.unite}{' · '}{p.unite}{/if}</span>
            </label>
          {/each}
        </fieldset>
        {#if affinez}<p class="information">{tr.affinez}</p>{/if}
      {/if}
      <label for="quantite-prestation">{t.quantite}</label>
      <input id="quantite-prestation" type="text" inputmode="decimal" bind:value={quantite} autocomplete="off" />
      {#if refus}<p id="refus-ajout" class="erreur" role="alert">{refus}</p>{/if}
      <p class="gestes-ligne">
        <button id="ajouter-prestation" type="submit" disabled={envoi}>{t.ajouter}</button>
        <button id="fermer-ajout" class="geste" type="button" onclick={() => (ouvert = false)}>{t.fermer}</button>
      </p>
    </form>
  {/if}
</section>

<style>
  /* Le choix d'une prestation : une rangée tactile par prestation (téléphone d'abord). */
  .choix-prestations { border: 0; margin: 0.5rem 0; padding: 0; }
  .choix-prestation { display: grid; grid-template-columns: auto 1fr; column-gap: 0.75rem; align-items: center; min-height: var(--tactile); padding: 0.5rem 0; border-bottom: 1px solid var(--bordure); }
  .choix-prestation .detail-fiche { grid-column: 2; }
</style>
