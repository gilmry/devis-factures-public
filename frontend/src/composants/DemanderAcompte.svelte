<script lang="ts">
  // Story 6.9 — demander une facture d'acompte : depuis un devis accepté (`devis`), ou sans devis.
  // Le geste n'est montré que si le service dit que le pays de l'entreprise propose ce type ; sinon
  // rien n'apparaît, nulle part. Le brouillon naît sous un identifiant tiré ici une fois (un double
  // appui rejoue la même demande), sans ligne : l'écran ouvre aussitôt sa saisie, où le
  // professionnel écrit ce qu'il demande. L'écran ne calcule rien.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { acompte as t } from '../textes/factures';

  let { devis = null }: { devis?: string | null } = $props();
  const factureId = crypto.randomUUID();
  let offert = $state(false);
  let enCours = $state(false);
  let refus = $state<string | null>(null);
  let erreur = $state<string | null>(null);

  onMount(async () => {
    try {
      const { data } = await client.GET('/api/v1/acomptes/offre');
      offert = data?.offert ?? false;
    } catch {
      offert = false;
    }
  });

  async function demander() {
    if (enCours) return;
    enCours = true;
    refus = null;
    erreur = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/acomptes', { body: devis ? { id: factureId, devis_id: devis } : { id: factureId } });
      if (data) { window.location.assign(`/app/factures/modifier/?id=${encodeURIComponent(data.id)}`); return; }
      if (response.status === 422 || response.status === 409 || response.status === 404) refus = (error as { message?: string } | undefined)?.message ?? t.refus;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }
</script>

{#if offert}
  <section id="demander-acompte" data-devis={devis ? 'oui' : 'non'}>
    <p class="note">{devis ? t.surDevis : t.sansDevis}</p>
    <button id="acompte" class="geste" type="button" disabled={enCours} onclick={demander}>{enCours ? t.enCours : devis ? t.bouton : t.boutonSansDevis}</button>
    {#if refus}<p id="acompte-refuse" class="erreur" role="alert">{refus}</p>{/if}
    {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
  </section>
{/if}
