<script lang="ts">
  // Mes factures (story 6.2) : tous mes brouillons de facture, le plus récemment créé d'abord (ordre
  // du service), chacun avec son client (ou « à rattacher ») et sa date de création ; une ligne ouvre
  // la facture. Aucune : une invitation à en préparer une. Écrit à neuf, sur le modèle de « Mes
  // devis ». La liste n'est gardée que le temps de l'affichage.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue, etats, jourDe, liste as tld } from '../textes/devis';
  import { acompte as ta, etatsDeLaFacture, exportComptable as te, liste as t } from '../textes/factures';

  type Resume = { id: string; etat: string; a_rattacher: boolean; client?: { id: string; nom: string } | null; lignes: number; echeance?: string | null; cree_le: string; reference?: string | null; type_document?: string };
  let factures = $state<Resume[] | null>(null);
  let erreur = $state<string | null>(null);

  async function lire() {
    try {
      const { data, response } = await client.GET('/api/v1/factures');
      if (data) factures = data.factures;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    lire();
    const effacer = () => (factures = null);
    const relire = (e: PageTransitionEvent) => e.persisted && lire();
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    return () => {
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
    };
  });
</script>

<section id="factures" data-etat={erreur ? 'erreur' : factures === null ? 'chargement' : factures.length ? 'liste' : 'vide'}>
  <p><a id="nouvelle-facture" class="bouton" href="/app/factures/nouvelle/">{t.nouvelle}</a></p>
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if factures === null}
    <p class="note">{t.chargement}</p>
  {:else if factures.length === 0}
    <p id="aucune-facture" class="information">{t.vide}</p>
  {:else}
    <ul class="liste-fiches">
      {#each factures as f (f.id)}
        <li>
          <a class="ligne-fiche ligne-facture-liste" href={`/app/factures/fiche/?id=${encodeURIComponent(f.id)}`} data-id={f.id}>
            {#if f.client}
              <span class="nom-fiche">{f.client.nom}</span>
            {:else}
              <span class="nom-fiche a-rattacher">{etats.aRattacher}</span>
            {/if}
            <span class="detail-fiche">{#if f.type_document === 'facture_acompte'}<span class="type-acompte">{ta.nom}</span>{' · '}{/if}{etatsDeLaFacture[f.etat] ?? f.etat}{#if f.reference}{' · '}<span class="reference-facture">{f.reference}</span>{/if} · {tld.lignes(f.lignes)}{#if f.echeance}{' · '}{t.echeance} {dateLongue(f.echeance)}{/if} · {t.creeLe} {jourDe(f.cree_le)}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
  <p><a id="vers-export-comptable" class="lien-secondaire" href="/app/factures/export-comptable/">{te.lien}</a></p>
  <p><a id="vers-devis" class="lien-secondaire" href="/app/devis/">{t.devis}</a></p>
</section>
