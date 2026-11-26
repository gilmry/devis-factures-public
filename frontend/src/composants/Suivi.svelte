<script lang="ts">
  // Mes documents émis (story 7.2, FR-061) : le plus récent d'abord, chacun avec son type, sa
  // référence, son client tel que l'instantané le porte (jamais la fiche d'aujourd'hui) et son état du
  // jour (« expiré » est lu par le service). Filtre par type, par état, ou les deux ; le filtre vit
  // dans l'adresse (`?type=…&etat=…`, un lien de l'accueil y mène) et se lève en un geste. Un devis
  // ouvre sa fiche. La liste n'est gardée que le temps de l'affichage. Écrit à neuf.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue } from '../textes/devis';
  import { etatsDuSuivi, suivi as t, typesDeDocument } from '../textes/suivi';

  type Document = { document_id: string; type: string; reference?: string | null; client?: string | null; emis_le: string; etat: string; devis_id?: string | null; validite?: string | null; reste_du?: { affiche: string } | null; facture_id?: string | null };
  let documents = $state<Document[] | null>(null);
  let erreur = $state<string | null>(null);
  let type = $state('');
  let etat = $state('');
  let demande = 0;

  async function lire() {
    const n = ++demande;
    const query = { ...(type ? { type } : {}), ...(etat ? { etat } : {}) };
    try {
      const { data, error, response } = await client.GET('/api/v1/documents', { params: { query } });
      if (n !== demande) return;
      erreur = null;
      if (data) documents = data.documents;
      else if (response.status === 400) erreur = messageErreur(error, response.status);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      if (n === demande) erreur = commun.reseau;
    }
  }

  /** Le filtre suit l'adresse : un retour arrière ou un lien partagé le retrouvent. */
  function filtrer() {
    const p = new URLSearchParams();
    if (type) p.set('type', type);
    if (etat) p.set('etat', etat);
    const q = p.toString();
    history.replaceState(null, '', q ? `?${q}` : window.location.pathname);
    lire();
  }

  function lever() {
    type = '';
    etat = '';
    filtrer();
  }

  onMount(() => {
    const p = new URLSearchParams(window.location.search);
    type = typesDeDocument[p.get('type') ?? ''] ? (p.get('type') ?? '') : '';
    etat = etatsDuSuivi[p.get('etat') ?? ''] ? (p.get('etat') ?? '') : '';
    lire();
    const effacer = () => (documents = null);
    const relire = (e: PageTransitionEvent) => e.persisted && lire();
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    return () => {
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
    };
  });

  const filtre = $derived(type !== '' || etat !== '');
  const vue = $derived(erreur ? 'erreur' : documents === null ? 'chargement' : documents.length ? 'liste' : filtre ? 'aucun-resultat' : 'vide');
</script>

<section id="suivi" data-etat={vue} data-filtre={filtre}>
  <form class="formulaire filtres-suivi" onsubmit={(e) => e.preventDefault()}>
    <label for="filtre-type">{t.filtreType}</label>
    <select id="filtre-type" bind:value={type} onchange={filtrer}>
      <option value="">{t.tous}</option>
      {#each Object.entries(typesDeDocument) as [cle, libelle] (cle)}<option value={cle}>{libelle}</option>{/each}
    </select>
    <label for="filtre-etat">{t.filtreEtat}</label>
    <select id="filtre-etat" bind:value={etat} onchange={filtrer}>
      <option value="">{t.tous}</option>
      {#each Object.entries(etatsDuSuivi) as [cle, libelle] (cle)}<option value={cle}>{libelle}</option>{/each}
    </select>
  </form>
  {#if filtre}
    <p><button id="lever-filtre" class="geste" type="button" onclick={lever}>{t.leverFiltre}</button></p>
  {/if}
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if documents === null}
    <p class="note">{t.chargement}</p>
  {:else if documents.length === 0}
    <p id={filtre ? 'aucun-resultat' : 'aucun-document'} class="information">{filtre ? t.aucunFiltre : t.vide}</p>
  {:else}
    <ul id="documents" class="liste-fiches">
      {#each documents as d (d.document_id)}
        <li>
          <svelte:element this={d.devis_id || d.facture_id ? 'a' : 'div'} class="ligne-fiche ligne-devis-liste" href={d.devis_id ? `/app/devis/fiche/?id=${encodeURIComponent(d.devis_id)}` : d.facture_id ? `/app/factures/fiche/?id=${encodeURIComponent(d.facture_id)}` : undefined} data-id={d.document_id} data-etat={d.etat}>
            <span class="nom-fiche">{d.client ?? t.sansClient}</span>
            <span class="detail-fiche">{typesDeDocument[d.type] ?? d.type}{#if d.reference}{' '}<span class="reference-devis">{d.reference}</span>{/if} · <span class="etat-document">{etatsDuSuivi[d.etat] ?? d.etat}</span>{#if d.reste_du && d.etat !== 'payee'}{' · '}<span class="reste-du">{t.resteDu} {d.reste_du.affiche}</span>{/if}</span>
            <span class="detail-fiche date-document">{t.emisLe} {dateLongue(d.emis_le)}{#if d.validite}{' · '}{t.validite} {dateLongue(d.validite)}{/if}</span>
          </svelte:element>
        </li>
      {/each}
    </ul>
  {/if}
</section>
