<script lang="ts">
  // Choisir entre deux versions (story S1, décision N2, FR-007 ; ADR-009, conflits) : composant
  // commun, branché sur « Mon entreprise », la fiche client et le brouillon de devis. Quand une donnée
  // a changé ailleurs pendant la saisie, l'écran montre **les deux versions entières**, la mienne et
  // celle en ligne (les lignes qui diffèrent marquées), et le professionnel garde l'une ou l'autre ;
  // le choix porte sur la version entière, jamais champ par champ. « Revenir à ma saisie » abandonne
  // le choix : rien n'est enregistré, la saisie reste. Les valeurs sont des textes, jamais du HTML
  // (Svelte les échappe). Écrit à neuf.
  import { onMount } from 'svelte';
  import { versions as t } from '../textes/versions';

  type Ligne = { libelle: string; valeur: string };
  let {
    mienne,
    enLigne,
    envoi = false,
    garderLaMienne,
    garderEnLigne,
    revenir,
  }: { mienne: Ligne[]; enLigne: Ligne[]; envoi?: boolean; garderLaMienne: () => void; garderEnLigne: () => void; revenir: () => void } = $props();

  // Le choix naît au-dessus du formulaire, l'appui « enregistrer » en bas : il est amené à l'écran.
  onMount(() => document.getElementById('deux-versions')?.scrollIntoView({ block: 'start' }));

  const differe = (i: number) => (mienne[i]?.valeur ?? '') !== (enLigne[i]?.valeur ?? '');
  const identiques = $derived(mienne.every((_, i) => !differe(i)) && mienne.length === enLigne.length);
</script>

<div id="deux-versions" class="deux-versions" role="alert">
  <p>{t.intro}</p>
  {#if identiques}<p id="versions-identiques" class="note">{t.identiques}</p>{/if}
  <div class="versions">
    <section id="ma-version" class="version">
      <h2 class="titre-version">{t.mienne}</h2>
      <dl>
        {#each mienne as l, i (i)}
          <dt>{l.libelle}</dt>
          <dd class={differe(i) ? 'differe texte-saisi' : 'texte-saisi'}>{l.valeur || t.vide}</dd>
        {/each}
      </dl>
    </section>
    <section id="version-en-ligne" class="version">
      <h2 class="titre-version">{t.enLigne}</h2>
      <dl>
        {#each enLigne as l, i (i)}
          <dt>{l.libelle}</dt>
          <dd class={differe(i) ? 'differe texte-saisi' : 'texte-saisi'}>{l.valeur || t.vide}</dd>
        {/each}
      </dl>
    </section>
  </div>
  <div class="gestes-versions">
    <button id="garder-la-mienne" class="bouton" type="button" disabled={envoi} onclick={garderLaMienne}>{t.garderLaMienne}</button>
    <button id="garder-en-ligne" class="geste" type="button" disabled={envoi} onclick={garderEnLigne}>{t.garderEnLigne}</button>
    <button id="revenir-a-ma-saisie" class="geste" type="button" disabled={envoi} onclick={revenir}>{t.revenir}</button>
  </div>
</div>
