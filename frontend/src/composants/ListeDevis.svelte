<script lang="ts">
  // Mes devis (story 4.2) : tous mes brouillons, le plus récemment créé d'abord (ordre du service),
  // chacun avec son client (ou « à rattacher », bien visible) et sa date de création, lisibles à
  // 360 px ; une ligne ouvre le devis. Aucun devis : une invitation à en préparer un. Écrit à neuf.
  // La liste n'est gardée que le temps de l'affichage.
  // Story 4.3 : les brouillons gardés sur ce téléphone, pas encore en ligne, sont signalés en tête.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { etats, jourDe, liste as t } from '../textes/devis';
  import { envoi as te, etatsDuDevis } from '../textes/envoi';
  import EnAttente from './EnAttente.svelte';
  import { suivi as ts } from '../textes/suivi';

  type Resume = { id: string; etat: string; reference?: string | null; expire: boolean; a_rattacher: boolean; client?: { id: string; nom: string } | null; lignes: number; cree_le: string };
  let devis = $state<Resume[] | null>(null);
  let erreur = $state<string | null>(null);

  async function lire() {
    try {
      const { data, response } = await client.GET('/api/v1/devis');
      if (data) devis = data.devis;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    lire();
    const effacer = () => (devis = null);
    const relire = (e: PageTransitionEvent) => e.persisted && lire();
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    return () => {
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
    };
  });
</script>

<section id="devis" data-etat={erreur ? 'erreur' : devis === null ? 'chargement' : devis.length ? 'liste' : 'vide'}>
  <p><a id="nouveau-devis" class="bouton" href="/app/devis/nouveau/">{t.nouveau}</a></p>
  <EnAttente sorte="devis" />
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if devis === null}
    <p class="note">{t.chargement}</p>
  {:else if devis.length === 0}
    <p id="aucun-devis" class="information">{t.vide}</p>
  {:else}
    <ul class="liste-fiches">
      {#each devis as d (d.id)}
        <li>
          <a class="ligne-fiche ligne-devis-liste" href={`/app/devis/fiche/?id=${encodeURIComponent(d.id)}`} data-id={d.id}>
            {#if d.client}
              <span class="nom-fiche">{d.client.nom}</span>
            {:else}
              <span class="nom-fiche a-rattacher">{etats.aRattacher}</span>
            {/if}
            <span class="detail-fiche">{etatsDuDevis[d.etat] ?? d.etat}{#if d.reference}{' · '}<span class="reference-devis">{d.reference}</span>{/if}{#if d.expire}{' · '}<span class="expire">{te.expireCourt}</span>{/if} · {t.lignes(d.lignes)} · {t.creeLe} {jourDe(d.cree_le)}</span>
          </a>
        </li>
      {/each}
    </ul>
    {#if devis.some((d) => d.etat !== 'brouillon')}
      <!-- Story 7.2 : le suivi n'est proposé que s'il a quelque chose à montrer (un devis émis). -->
      <p><a id="vers-suivi" class="lien-secondaire" href="/app/suivi/">{ts.lien}</a></p>
    {/if}
  {/if}
</section>
