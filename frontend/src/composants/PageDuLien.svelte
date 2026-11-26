<script lang="ts">
  // La page du lien (`/app/lien/#…`), ouverte sans compte. Deux liens y mènent : celui d'un devis
  // (story 5.5 : le jeton seul après le `#`) et celui d'une facture ou d'un avoir à consulter
  // (story 5.7 : `document-` devant le jeton). L'îlot choisit ce qu'il montre d'après ce qui suit le
  // `#`, et le rechoisit quand seul le `#` change ; le titre de la page suit. Écrit à neuf.
  import { onMount } from 'svelte';
  import DevisParLien from './DevisParLien.svelte';
  import DocumentParLien from './DocumentParLien.svelte';
  import { documentParLien, page } from '../textes/lien';
  import { produit } from '../textes/socle';

  /** Ce qui précède le jeton d'un lien de consultation (le service l'écrit dans l'adresse). */
  const MARQUE = 'document-';
  let consultation = $state<boolean | null>(null);

  function choisir() {
    consultation = window.location.hash.slice(1).startsWith(MARQUE);
    const titre = consultation ? documentParLien.titre : page.titre;
    const h1 = window.document.getElementById('titre-page-lien');
    if (h1) h1.textContent = titre;
    window.document.title = `${titre} — ${produit}`;
  }

  onMount(() => {
    choisir();
    window.addEventListener('hashchange', choisir);
    return () => window.removeEventListener('hashchange', choisir);
  });
</script>

{#if consultation === true}
  <DocumentParLien marque={MARQUE} />
{:else if consultation === false}
  <DevisParLien />
{/if}
