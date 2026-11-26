<script lang="ts">
  // Ce qui n'est pas encore en ligne (stories 4.3 et S2 ; ADR-009, point 4) : les brouillons et les
  // fiches gardés sur ce téléphone pour le compte courant, chacun nommé ; un élément refusé par le
  // service est dit avec son motif, et peut être retiré du téléphone. Ne rend rien quand rien
  // n'attend (aucune place prise). Écrit à neuf.
  import { onMount } from 'svelte';
  import { elements, retirer, suivre, type Element, type Sorte } from '../attente';
  import { attente as t } from '../textes/attente';

  let { sorte }: { sorte?: Sorte } = $props();
  let liste = $state<Element[]>([]);

  async function lire() {
    liste = await elements(sorte);
  }

  onMount(() => {
    lire();
    return suivre(lire);
  });

  const nom = (e: Element) => (e.sorte === 'devis' ? t.devis(e.resume) : t.client(e.resume));
</script>

{#if liste.length}
  <section id="en-attente" class="information en-attente" aria-labelledby="titre-en-attente">
    <h2 id="titre-en-attente" class="titre-attente">{t.titre}</h2>
    <p class="note">{t.intro}</p>
    <ul class="liste-attente">
      {#each liste as e (e.id)}
        <li class="element-attente" data-id={e.id} data-sorte={e.sorte} data-etat={e.etat}>
          <span class="nom-fiche">{nom(e)}</span>
          {#if e.etat === 'refuse'}
            <span class="erreur motif-refus" role="alert">{t.refuse} : {e.motif}</span>
            <button type="button" class="geste-attente retirer-attente" onclick={() => retirer(e.id)}>{t.retirer}</button>
          {:else}
            <span class="detail-fiche pas-encore">{t.pasEncore}</span>
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/if}
