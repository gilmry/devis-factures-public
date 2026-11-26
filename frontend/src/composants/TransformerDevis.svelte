<script lang="ts">
  // Story 6.1 — sur un devis accepté : le transformer en facture. Un brouillon de facture naît du
  // devis (même client, mêmes lignes, sa trace), sous un identifiant tiré ici une fois : un double
  // appui ou une réponse perdue rejouent la même transformation, rien de plus. L'écran ouvre
  // ensuite la facture. Un devis déjà transformé (ou changé entre-temps) : le service le dit,
  // l'écran le montre. L'écran ne calcule rien.
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { transformation as t } from '../textes/factures';

  let { vue }: { vue: { id: string; etat?: string } } = $props();
  const factureId = crypto.randomUUID();
  let enCours = $state(false);
  let refus = $state<string | null>(null);
  let erreur = $state<string | null>(null);

  async function transformer() {
    if (enCours) return;
    enCours = true;
    refus = null;
    erreur = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/devis/{id}/facture', { params: { path: { id: vue.id } }, body: { facture_id: factureId } });
      if (data) { window.location.assign(`/app/factures/fiche/?id=${encodeURIComponent(data.id)}`); return; }
      if (response.status === 422 || response.status === 409) refus = (error as { message?: string } | undefined)?.message ?? t.refus;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }
</script>

<section id="transformer-devis">
  {#if vue.etat === 'accepte'}
    <p class="note">{t.explication}</p>
    <button id="transformer" class="bouton" type="button" disabled={enCours} onclick={transformer}>{enCours ? t.enCours : t.bouton}</button>
  {:else if vue.etat === 'converti'}
    <p id="devis-converti" class="information">{t.converti} <a id="vers-factures" href="/app/factures/">{t.versFactures}</a></p>
  {/if}
  {#if refus}<p id="transformation-refusee" class="erreur" role="alert">{refus}</p>{/if}
  {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
</section>
