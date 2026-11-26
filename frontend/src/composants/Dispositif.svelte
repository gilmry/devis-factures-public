<script lang="ts">
  // « Le service et votre pays » (story 6.10, FR-072, part « avertissement ») : l'état du dispositif
  // d'émission du pays de l'entreprise, et l'avertissement que le service montre avant chaque facture,
  // facture d'acompte ou avoir. Lecture seule : l'écran ne garde rien, ne décide rien, et n'écrit
  // aucun texte d'avertissement (il montre celui du service, tiré du profil). Écrit à neuf.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dispositif as t, etats } from '../textes/dispositif';

  type Vue = { etat?: string | null; avertissement?: string | null };
  let vue = $state<Vue | null>(null);
  let sansEntreprise = $state(false);
  let erreur = $state<string | null>(null);

  onMount(async () => {
    try {
      const { data, response } = await client.GET('/api/v1/entreprise/dispositif');
      if (data) vue = data;
      else if (response.status === 404) sansEntreprise = true;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  });
</script>

<section id="dispositif" class="fiche" aria-live="polite">
  {#if erreur}
    <p role="alert">{erreur}</p>
  {:else if sansEntreprise}
    <p id="dispositif-sans-entreprise">{t.sansEntreprise}</p>
  {:else if !vue}
    <p>{t.chargement}</p>
  {:else if !vue.etat}
    <p id="dispositif-sans-pays">{t.sansPays}</p>
  {:else}
    <dl>
      <dt>{t.etat}</dt>
      <dd id="dispositif-etat" data-etat={vue.etat}>{etats[vue.etat] ?? vue.etat}</dd>
      <dt>{t.avertissement}</dt>
      {#if vue.avertissement}
        <dd id="dispositif-avertissement" class="avertissement">{vue.avertissement}</dd>
      {:else}
        <dd id="dispositif-sans-avertissement">{t.sansAvertissement}</dd>
      {/if}
    </dl>
  {/if}
</section>
