<script lang="ts">
  // Story 6.5 — les avoirs d'une facture émise, sur sa fiche : chacun tel que le service le rend
  // (référence, date, motif, total dû), son fichier ; le total dû de la facture et ce qui en reste
  // après ses avoirs ; « Corriger par un avoir » ouvre la page « avoir — nouveau ». Story 6.4 : une
  // facture couverte par ses avoirs est dite annulée (déduit par le service) ; « Annuler la facture »
  // émet, après confirmation (et l'avertissement du profil), l'avoir de tout le reste ; les paiements
  // reçus restent tels quels, l'écran le dit. L'écran ne calcule rien.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue } from '../textes/devis';
  import { avoirs as t, registreAvoirs as tr } from '../textes/factures';
  import type { components } from '../genere/api';

  let { facture }: { facture: string } = $props();
  let payee = $state(false);
  type Vue = components['schemas']['AvoirsVue'];
  let vue = $state<Vue | null>(null);
  let erreur = $state<string | null>(null);
  let aAnnuler = $state(false);
  let enCours = $state(false);
  let motif = $state('');
  let avertissement = $state<string | null>(null);
  let annulation = crypto.randomUUID();

  // 6.4 : prévenir quand la facture a reçu des paiements (la somme reçue, telle que le service la rend).
  async function demanderAnnulation() {
    aAnnuler = true;
    try {
      const { data } = await client.GET('/api/v1/factures/{id}/paiements', { params: { path: { id: facture } } });
      payee = (data?.paiements.length ?? 0) > 0;
    } catch {
      payee = false;
    }
  }

  async function annuler() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    try {
      if (avertissement === null) {
        const a = await client.POST('/api/v1/factures/{id}/avoirs/avertissement', { params: { path: { id: facture } }, body: { avoir: annulation } });
        if (!a.data) {
          if (a.response.status !== 401) erreur = messageErreur(a.error, a.response.status);
          enCours = false;
          return;
        }
        if (a.data.avertissement) {
          avertissement = a.data.avertissement;
          enCours = false;
          return;
        }
      }
      const { data, error, response } = await client.POST('/api/v1/factures/{id}/annulation', { params: { path: { id: facture } }, body: { id: annulation, motif: motif.trim() ? motif : null } });
      if (data) {
        vue = data;
        aAnnuler = false;
      } else if (response.status !== 401) {
        erreur = messageErreur(error, response.status);
        annulation = crypto.randomUUID();
        avertissement = null;
      }
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  onMount(async () => {
    try {
      const { data, response } = await client.GET('/api/v1/factures/{id}/avoirs', { params: { path: { id: facture } } });
      if (data) vue = data;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  });

  async function telecharger(avoir: string, reference: string | null | undefined) {
    erreur = null;
    try {
      const { data, response } = await client.GET('/api/v1/factures/{id}/avoirs/fichier', { params: { path: { id: facture }, query: { avoir } }, parseAs: 'blob' });
      if (!data) {
        if (response.status !== 401) erreur = commun.indisponible;
        return;
      }
      const url = URL.createObjectURL(data as Blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `avoir-${reference ?? avoir}.pdf`;
      a.click();
      URL.revokeObjectURL(url);
    } catch {
      erreur = commun.reseau;
    }
  }
</script>

{#if vue && vue.emise}
  <section id="avoirs" aria-labelledby="titre-avoirs" data-annulee={vue.annulee}>
    <h2 id="titre-avoirs" class="titre-lignes">{t.titre}</h2>
    {#if vue.annulee}<p id="facture-annulee" class="information" role="status">{t.annulee}</p>{/if}
    {#if vue.avoirs.length === 0}
      <p id="aucun-avoir" class="note">{t.aucun}</p>
    {:else}
      <ol id="liste-avoirs" class="liste-lignes lecture">
        {#each vue.avoirs as a (a.id)}
          <li class="ligne-lue avoir" data-id={a.id}>
            <span class="designation-lue">{t.avoir(a.reference ?? '')}{' · '}{dateLongue(a.emis_le)}{#if a.solde}{' · '}{t.solde}{/if}</span>
            <span class="detail-fiche somme-avoir">{a.total_du?.affiche ?? ''}</span>
            {#if a.motif}<span class="detail-fiche texte-saisi">{a.motif}</span>{/if}
            <button class="geste fichier-avoir" type="button" onclick={() => telecharger(a.id, a.reference)}>{t.fichier}</button>
          </li>
        {/each}
      </ol>
    {/if}
    <dl class="fiche">
      {#if vue.total_du}<dt>{t.totalDu}</dt><dd id="avoirs-total-du">{vue.total_du.affiche}</dd>{/if}
      {#if vue.reste_du && vue.avoirs.length > 0}<dt>{t.resteDu}</dt><dd id="avoirs-reste-du">{vue.reste_du.affiche}</dd>{/if}
    </dl>
    {#if vue.registre && vue.avoirs.length > 0}<p><a id="vers-registre-avoirs" class="lien-secondaire" href="/app/factures/registre-avoirs/">{tr.lien}</a></p>{/if}
    {#if erreur}<p id="avoirs-erreur" class="erreur" role="alert">{erreur}</p>{/if}
    {#if !vue.annulee}
      <p class="note">{t.rappel}</p>
      <p><a id="corriger-par-avoir" class="bouton" href={`/app/factures/avoir/?id=${encodeURIComponent(facture)}`}>{t.corriger}</a></p>
      {#if aAnnuler}
        <div id="annulation" class="information" role="alert">
          <p>{t.question}</p>
          {#if payee}<p id="annulation-paiements">{t.avecPaiements}</p>{/if}
          <label for="annulation-motif">{vue.motif_obligatoire ? t.motifObligatoire : t.motif}</label>
          <textarea id="annulation-motif" bind:value={motif} maxlength="500" rows="2" required={vue.motif_obligatoire}></textarea>
          {#if avertissement}<p id="annulation-avertissement"><strong>{t.avertissementTitre}</strong>{' : '}{avertissement}</p>{/if}
          <span class="gestes-ligne">
            <button id="confirmer-annulation" class="bouton danger" type="button" disabled={enCours} onclick={annuler}>{enCours ? t.enCours : t.confirmer}</button>
            <button class="geste" type="button" onclick={() => (aAnnuler = false)}>{t.garder}</button>
          </span>
        </div>
      {:else}
        <p><button id="annuler-facture" class="geste" type="button" onclick={demanderAnnulation}>{t.annuler}</button></p>
      {/if}
    {/if}
  </section>
{:else if erreur}
  <p id="avoirs-erreur" class="erreur" role="alert">{erreur}</p>
{/if}
