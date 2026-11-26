<script lang="ts">
  // Story 4.12 — refaire un devis à partir de celui-ci, quel que soit son état : le service crée un
  // nouveau brouillon avec ses lignes, ses notes et ses conditions, sans client ni validité, ses
  // montants calculés selon le profil du jour. L'identifiant est tiré une fois : un second appui, ou
  // la même demande rejouée, ne crée rien de plus. Ce qui n'a pas été repris (traitement, nature,
  // prix d'une autre monnaie) est gardé le temps d'ouvrir le nouveau brouillon, qui le montre.
  // Écrit à neuf.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { refaire as t, CLE_AVERTISSEMENTS } from '../textes/devis';

  let { origine }: { origine: string } = $props();
  const nouveau = crypto.randomUUID();
  let enCours = $state(false);
  let erreur = $state<string | null>(null);
  // Hors réseau, refaire n'est pas proposé : l'origine ne se lit qu'en ligne (N1).
  let reseau = $state(true);

  onMount(() => {
    reseau = navigator.onLine;
    const suivre = () => (reseau = navigator.onLine);
    window.addEventListener('online', suivre);
    window.addEventListener('offline', suivre);
    return () => {
      window.removeEventListener('online', suivre);
      window.removeEventListener('offline', suivre);
    };
  });

  async function refaire() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    try {
      const { data, response } = await client.POST('/api/v1/devis/{id}/refaire', { params: { path: { id: origine } }, body: { id: nouveau } });
      if (data) {
        if (data.avertissements.length) sessionStorage.setItem(CLE_AVERTISSEMENTS + data.devis.id, JSON.stringify(data.avertissements));
        window.location.assign(`/app/devis/fiche/?id=${encodeURIComponent(data.devis.id)}`);
        return;
      }
      if (response.status === 404) erreur = t.introuvable;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }
</script>

<section id="refaire-devis" aria-labelledby="titre-refaire">
  <h2 id="titre-refaire" class="titre-lignes">{t.titre}</h2>
  <p class="note">{t.explication}</p>
  {#if erreur}<p id="erreur-refaire" class="erreur" role="alert">{erreur}</p>{/if}
  {#if reseau}
    <p><button id="refaire" class="geste" type="button" disabled={enCours} onclick={refaire}>{enCours ? t.enCours : t.bouton}</button></p>
  {:else}
    <p id="refaire-en-ligne-seulement" class="note">{t.enLigneSeulement}</p>
  {/if}
</section>
