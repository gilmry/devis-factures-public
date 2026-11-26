<script lang="ts">
  // Story 6.8 — la page « registre des avoirs » (`/app/factures/registre-avoirs/`) : sur la période
  // choisie, le registre tel que le service le rend (colonnes du profil, cases tirées des instantanés,
  // « non collectée » quand la donnée ne l'est pas) ; l'export structuré et imprimable, identiques.
  // Un profil qui n'exige pas de registre : la page le dit, rien d'autre. L'écran ne calcule rien.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { registreAvoirs as t } from '../textes/factures';
  import type { components } from '../genere/api';

  type Vue = components['schemas']['RegistreVue'];
  const annee = new Date().getFullYear();
  let du = $state(`${annee}-01-01`);
  let au = $state(`${annee}-12-31`);
  let vue = $state<Vue | null>(null);
  let nonExige = $state(false);
  let erreur = $state<string | null>(null);

  async function lire(e?: SubmitEvent) {
    e?.preventDefault();
    erreur = null;
    try {
      const { data, error, response } = await client.GET('/api/v1/avoirs/registre', { params: { query: { du, au } } });
      if (data && !data.exige) nonExige = true;
      else if (data) vue = data;
      else if (response.status !== 401) erreur = messageErreur(error, response.status);
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => lire());

  async function exporter(forme: 'csv' | 'pdf') {
    erreur = null;
    try {
      const { data, error, response } = await client.GET('/api/v1/avoirs/registre/fichier', { params: { query: { du, au, forme } }, parseAs: 'blob' });
      if (!data) {
        if (response.status !== 401) erreur = messageErreur(error, response.status);
        return;
      }
      const url = URL.createObjectURL(data as Blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `registre-avoirs-${du}-${au}.${forme}`;
      a.click();
      URL.revokeObjectURL(url);
    } catch {
      erreur = commun.reseau;
    }
  }
</script>

<section id="registre-avoirs" data-etat={nonExige ? 'non-exige' : vue ? 'fourni' : erreur ? 'erreur' : 'chargement'}>
  {#if nonExige}
    <p id="registre-non-exige" class="information" role="status">{t.nonExige}</p>
  {:else}
    <p class="note">{t.explication}</p>
    <form class="formulaire" onsubmit={lire} novalidate>
      <label for="registre-du">{t.du}</label>
      <input id="registre-du" type="date" bind:value={du} required />
      <label for="registre-au">{t.au}</label>
      <input id="registre-au" type="date" bind:value={au} required />
      <button id="registre-afficher" type="submit">{t.afficher}</button>
    </form>
    {#if vue}
      {#if vue.lignes.length === 0}
        <p id="registre-vide" class="note">{t.aucun}</p>
      {:else}
        <div class="tableau-defilant">
          <table id="registre">
            <thead><tr>{#each vue.colonnes as c, i (i)}<th scope="col">{c}</th>{/each}</tr></thead>
            <tbody>
              {#each vue.lignes as l, i (i)}<tr class="ligne-registre">{#each l as c, k (k)}<td>{c}</td>{/each}</tr>{/each}
            </tbody>
          </table>
        </div>
      {/if}
      <p class="gestes-ligne">
        <button id="registre-csv" class="geste" type="button" onclick={() => exporter('csv')}>{t.csv}</button>
        <button id="registre-pdf" class="geste" type="button" onclick={() => exporter('pdf')}>{t.pdf}</button>
      </p>
    {:else if !erreur}
      <p class="note">{t.chargement}</p>
    {/if}
  {/if}
  {#if erreur}<p id="registre-erreur" class="erreur" role="alert">{erreur}</p>{/if}
  <p><a id="retour-liste" class="lien-secondaire" href="/app/factures/">{t.retour}</a></p>
</section>
