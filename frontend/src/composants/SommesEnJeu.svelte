<script lang="ts">
  // Les sommes en jeu (story 7.3, FR-062) : telles que le service les calcule, dans la monnaie du
  // profil du compte ; le reste à encaisser, puis à part le total dû des devis envoyés sans réponse ;
  // combien de documents sont laissés de côté (une somme non calculée, ou une autre monnaie). L'écran
  // ne calcule rien. Écrit à neuf.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { sommes as t } from '../textes/suivi';
  import type { components } from '../genere/api';

  type Vue = components['schemas']['SommesEnJeuVue'];
  let vue = $state<Vue | null>(null);
  let erreur = $state<string | null>(null);

  onMount(async () => {
    try {
      const { data, response } = await client.GET('/api/v1/sommes-en-jeu');
      if (data) vue = data;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  });
</script>

<section id="sommes-en-jeu" data-etat={erreur ? 'erreur' : vue === null ? 'chargement' : 'fourni'}>
  {#if erreur}
    <p id="sommes-erreur" class="erreur" role="alert">{erreur}</p>
  {:else if vue === null}
    <p class="note">{t.chargement}</p>
  {:else}
    <dl class="fiche">
      <dt>{t.resteAEncaisser}</dt>
      <dd id="reste-a-encaisser">{vue.reste_a_encaisser ? vue.reste_a_encaisser.affiche : t.sansMonnaie}<span class="detail-fiche">{' · '}{t.factures(vue.factures)}</span></dd>
      <dt>{t.devisSansReponse}</dt>
      <dd id="devis-sans-reponse">{vue.devis_sans_reponse ? vue.devis_sans_reponse.affiche : t.sansMonnaie}<span class="detail-fiche">{' · '}{t.devis(vue.devis)}</span></dd>
    </dl>
    {#if vue.factures === 0 && vue.devis === 0}<p id="rien-en-jeu" class="information">{t.rien}</p>{/if}
    {#if vue.laisses_de_cote > 0}<p id="laisses-de-cote" class="information" role="status">{t.laissesDeCote(vue.laisses_de_cote)}</p>{/if}
    <p><a id="vers-suivi" class="lien-secondaire" href="/app/suivi/">{t.versSuivi}</a></p>
  {/if}
</section>
