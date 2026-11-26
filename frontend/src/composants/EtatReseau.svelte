<script lang="ts">
  // État du réseau (story S6, FR-039) : un bandeau « hors réseau » tant que le téléphone n'a pas de
  // réseau, retiré dès qu'il revient ; il ne prend aucune place avec du réseau. L'îlot inscrit aussi
  // la coquille hors réseau (service worker, ADR-009 point 1) : un navigateur qui n'en a pas, ou une
  // mémoire pleine, n'empêche rien en ligne. Écrit à neuf.
  import { onMount } from 'svelte';
  import { horsReseau } from '../textes/socle';

  let enLigne = $state(true);

  function suivre() {
    enLigne = navigator.onLine;
    document.body.dataset.reseau = enLigne ? 'present' : 'absent';
  }

  onMount(() => {
    suivre();
    window.addEventListener('online', suivre);
    window.addEventListener('offline', suivre);
    if ('serviceWorker' in navigator) navigator.serviceWorker.register('/app/sw.js', { scope: '/app/' }).catch(() => {});
    return () => {
      window.removeEventListener('online', suivre);
      window.removeEventListener('offline', suivre);
    };
  });
</script>

{#if !enLigne}
  <p id="bandeau-reseau" class="bandeau-reseau" role="status">{horsReseau.bandeau}</p>
{/if}
