<script lang="ts">
  // Accueil (story 7.1, FR-060) : reprendre là où j'en étais. « Nouveau devis » est le premier geste
  // proposé, « nouveau client » le second ; puis mes brouillons les plus récents (client, ou « à
  // rattacher », et date), chacun ouvert en un geste, et mes clients les plus récents. Un compte qui
  // n'a pas encore décrit son entreprise ou ajouté un client est guidé vers ces premières actions.
  // Les données ne sont gardées que le temps de l'affichage. Écrit à neuf.
  // Stories 4.3 et S2 : ce qui est gardé sur ce téléphone, pas encore en ligne, est signalé.
  // Story 7.4 : sous les deux gestes (« nouveau devis » reste le premier), les devis envoyés qui
  // attendent la réponse du client (référence, client tel que l'instantané le porte, validité) ; plus
  // bas, les documents émis les plus récents. Ces blocs n'apparaissent que s'ils ont quelque chose à
  // montrer : un compte sans document émis garde l'accueil de 7.1.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { accueil as t } from '../textes/accueil';
  import { dateLongue, etats, jourDe, liste as td } from '../textes/devis';
  import EnAttente from './EnAttente.svelte';
  import { etatsDuSuivi, sommes as ts, typesDeDocument } from '../textes/suivi';

  type Document = { document_id: string; type: string; reference?: string | null; client?: string | null; emis_le: string; etat: string; devis_id?: string | null; validite?: string | null; reste_du?: { affiche: string } | null; facture_id?: string | null };

  type Vue = {
    brouillons: { id: string; a_rattacher: boolean; client?: { id: string; nom: string } | null; lignes: number; cree_le: string }[];
    clients: { id: string; nom: string }[];
    entreprise_decrite: boolean;
    pays_choisi: boolean;
    neuf: boolean;
    en_attente: Document[];
    en_attente_total: number;
    documents_recents: Document[];
    a_encaisser: Document[];
    a_encaisser_total: number;
  };
  let vue = $state<Vue | null>(null);
  let erreur = $state<string | null>(null);

  async function lire() {
    try {
      const { data, response } = await client.GET('/api/v1/accueil');
      if (data) vue = data;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    lire();
    const effacer = () => (vue = null);
    const relire = (e: PageTransitionEvent) => e.persisted && lire();
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    return () => {
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
    };
  });

  const guide = $derived(vue ? !vue.entreprise_decrite || !vue.pays_choisi || vue.clients.length === 0 : false);
</script>

<section id="accueil" data-etat={erreur ? 'erreur' : vue === null ? 'chargement' : vue.neuf ? 'neuf' : 'fourni'}>
  <p class="gestes-accueil">
    <a id="nouveau-devis" class="bouton" href="/app/devis/nouveau/">{t.nouveauDevis}</a>
    <a id="nouveau-client" class="geste-lien" href="/app/clients/nouveau/">{t.nouveauClient}</a>
  </p>
  <EnAttente />
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if vue === null}
    <p class="note">{t.chargement}</p>
  {:else}
    {#if vue.en_attente.length}
      <h2 class="titre-section">{t.attenteTitre}</h2>
      <ul id="accueil-en-attente" class="liste-fiches">
        {#each vue.en_attente as d (d.document_id)}
          <li>
            <a class="ligne-fiche ligne-devis-liste" href={`/app/devis/fiche/?id=${encodeURIComponent(d.devis_id ?? '')}`} data-id={d.document_id}>
              <span class="nom-fiche">{d.client ?? ''}</span>
              <span class="detail-fiche">{#if d.reference}<span class="reference-devis">{d.reference}</span>{' · '}{/if}<span class="date-document">{d.validite ? t.valableJusquau(dateLongue(d.validite)) : t.sansValidite}</span></span>
            </a>
          </li>
        {/each}
      </ul>
      {#if vue.en_attente_total > vue.en_attente.length}
        <p><a id="toute-l-attente" class="lien-secondaire" href="/app/suivi/?type=devis&etat=envoye">{t.attenteAutres(vue.en_attente_total - vue.en_attente.length)}</a></p>
      {/if}
    {/if}
    {#if vue.a_encaisser.length}
      <h2 class="titre-section">{t.encaisserTitre}</h2>
      <ul id="accueil-a-encaisser" class="liste-fiches">
        {#each vue.a_encaisser as d (d.document_id)}
          <li>
            <a class="ligne-fiche ligne-devis-liste" href={d.facture_id ? `/app/factures/fiche/?id=${encodeURIComponent(d.facture_id)}` : '/app/suivi/?type=facture'} data-id={d.document_id} data-etat={d.etat}>
              <span class="nom-fiche">{d.client ?? ''}</span>
              <span class="detail-fiche">{#if d.reference}<span class="reference-devis">{d.reference}</span>{' · '}{/if}<span class="etat-document">{etatsDuSuivi[d.etat] ?? d.etat}</span>{#if d.reste_du}{' · '}<span class="reste-du">{t.resteDu(d.reste_du.affiche)}</span>{/if}</span>
            </a>
          </li>
        {/each}
      </ul>
      {#if vue.a_encaisser_total > vue.a_encaisser.length}
        <p><a id="tout-a-encaisser" class="lien-secondaire" href="/app/suivi/?type=facture">{t.encaisserAutres(vue.a_encaisser_total - vue.a_encaisser.length)}</a></p>
      {/if}
      <p><a id="vers-sommes" class="lien-secondaire" href="/app/suivi/sommes/">{ts.lien}</a></p>
    {/if}
    {#if guide}
      <div id="guide" class="information">
        <h2 class="titre-section">{t.guideTitre}</h2>
        <p>{t.guideIntro}</p>
        <ul class="guide">
          {#if !vue.entreprise_decrite}<li><a id="guide-entreprise" class="lien-secondaire" href="/app/entreprise/">{t.decrireEntreprise}</a></li>{/if}
          {#if !vue.pays_choisi}<li><a id="guide-pays" class="lien-secondaire" href="/app/entreprise/#pays-et-regime">{t.choisirPays}</a></li>{/if}
          {#if vue.clients.length === 0}<li><a id="guide-client" class="lien-secondaire" href="/app/clients/nouveau/">{t.ajouterClient}</a></li>{/if}
        </ul>
      </div>
    {/if}
    <h2 class="titre-section">{t.devisTitre}</h2>
    {#if vue.brouillons.length === 0}
      <p id="accueil-sans-devis" class="note">{t.devisVide}</p>
    {:else}
      <ul id="accueil-devis" class="liste-fiches">
        {#each vue.brouillons as b (b.id)}
          <li>
            <a class="ligne-fiche ligne-devis-liste" href={`/app/devis/fiche/?id=${encodeURIComponent(b.id)}`} data-id={b.id}>
              {#if b.client}
                <span class="nom-fiche">{b.client.nom}</span>
              {:else}
                <span class="nom-fiche a-rattacher">{etats.aRattacher}</span>
              {/if}
              <span class="detail-fiche">{etats.brouillon} · {td.lignes(b.lignes)} · {td.creeLe} {jourDe(b.cree_le)}</span>
            </a>
          </li>
        {/each}
      </ul>
      <p><a id="tous-les-devis" class="lien-secondaire" href="/app/devis/">{t.tousLesDevis}</a></p>
    {/if}
    {#if vue.documents_recents.length}
      <h2 class="titre-section">{t.documentsTitre}</h2>
      <ul id="accueil-documents" class="liste-fiches">
        {#each vue.documents_recents as d (d.document_id)}
          <li>
            <a class="ligne-fiche ligne-devis-liste" href={d.devis_id ? `/app/devis/fiche/?id=${encodeURIComponent(d.devis_id)}` : '/app/suivi/'} data-id={d.document_id}>
              <span class="nom-fiche">{d.client ?? ''}</span>
              <span class="detail-fiche">{typesDeDocument[d.type] ?? d.type}{#if d.reference}{' '}<span class="reference-devis">{d.reference}</span>{/if} · <span class="etat-document">{etatsDuSuivi[d.etat] ?? d.etat}</span></span>
            </a>
          </li>
        {/each}
      </ul>
      <p><a id="tous-les-documents" class="lien-secondaire" href="/app/suivi/">{t.tousLesDocuments}</a></p>
    {/if}
    <h2 class="titre-section">{t.clientsTitre}</h2>
    {#if vue.clients.length === 0}
      <p id="accueil-sans-client" class="note">{t.clientsVide}</p>
    {:else}
      <ul id="accueil-clients" class="liste-fiches">
        {#each vue.clients as c (c.id)}
          <li><a class="ligne-fiche" href={`/app/clients/fiche/?id=${encodeURIComponent(c.id)}`} data-id={c.id}><span class="nom-fiche">{c.nom}</span></a></li>
        {/each}
      </ul>
      <p><a id="tous-les-clients" class="lien-secondaire" href="/app/clients/">{t.tousLesClients}</a></p>
    {/if}
  {/if}
</section>
