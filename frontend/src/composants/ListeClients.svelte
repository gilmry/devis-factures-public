<script lang="ts">
  // Mes clients (stories 3.2 et 3.5) : tous, rangés par nom (ordre du service), avec nom, type et
  // téléphone, lisibles à 360 px ; une ligne ouvre la fiche. Aucun client : une invitation à en
  // ajouter un. Story 3.5 : un champ de recherche ; la recherche part du service après une pause de
  // frappe de 300 ms (rien de l'existant n'est gardé sur l'appareil, N1) ; accents, majuscules et
  // espaces autour sans effet ; au plus 50 résultats, « affinez » au-delà ; aucun résultat : l'écran le
  // dit et propose de créer un client. Écrit à neuf. La liste n'est gardée que le temps de l'affichage.
  // Story 3.7 : `archives` montre les clients archivés (la recherche s'y applique) ; la liste
  // courante n'en montre aucun et propose « Clients archivés » seulement s'il en existe.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { archives as ta, jourArchive, liste as t, recherche as tr, types } from '../textes/clients';
  // Story S2 : les fiches gardées sur ce téléphone, pas encore en ligne, sont signalées en tête.
  import EnAttente from './EnAttente.svelte';

  let { archives = false }: { archives?: boolean } = $props();

  type Resume = { id: string; nom: string; type: 'particulier' | 'entreprise'; telephone?: string | null; archive_le?: string | null };
  let archivesExistent = $state(false);
  let clients = $state<Resume[] | null>(null);
  let affinez = $state(false);
  let texte = $state('');
  let cherche = $state('');
  let erreur = $state<string | null>(null);
  let minuterie: ReturnType<typeof setTimeout> | undefined;
  let demande = 0;

  async function lire(t: string) {
    const n = ++demande;
    try {
      const query = { ...(t.trim() ? { texte: t } : {}), ...(archives ? { archives: true } : {}) };
      const { data, error, response } = await client.GET('/api/v1/clients', { params: { query } });
      if (n !== demande) return; // une frappe plus récente a sa propre réponse
      erreur = null;
      if (data) {
        clients = data.clients;
        affinez = data.affinez;
        cherche = t.trim();
      } else if (response.status === 400) erreur = messageErreur(error, response.status);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      if (n === demande) erreur = commun.reseau;
    }
  }

  function frappe() {
    clearTimeout(minuterie);
    minuterie = setTimeout(() => lire(texte), 300);
  }

  /** Story 3.7 : la liste courante ne propose les archivés que s'il en existe. */
  async function voirArchives() {
    try {
      const { data } = await client.GET('/api/v1/clients', { params: { query: { archives: true } } });
      archivesExistent = !!data && data.clients.length > 0;
    } catch {
      archivesExistent = false;
    }
  }

  onMount(() => {
    lire('');
    if (!archives) voirArchives();
    const effacer = () => (clients = null);
    const relire = (e: PageTransitionEvent) => e.persisted && lire(texte);
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    return () => {
      clearTimeout(minuterie);
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
    };
  });

  const etat = $derived(erreur ? 'erreur' : clients === null ? 'chargement' : clients.length ? 'liste' : cherche ? 'aucun-resultat' : 'vide');
</script>

<section id="clients" data-etat={etat} data-cherche={cherche} data-archives={archives}>
  {#if !archives}
    <p><a id="ajouter" class="bouton" href="/app/clients/nouveau/">{t.ajouter}</a></p>
    <!-- Fusion S7 : les fiches en attente (S2) sont des fiches courantes, hors de la vue des archivés (3.7). -->
    <EnAttente sorte="client" />
  {/if}
  <label for="recherche" class="libelle-recherche">{tr.libelle}</label>
  <input id="recherche" class="recherche" type="search" bind:value={texte} oninput={frappe} autocomplete="off" enterkeyhint="search" />
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if clients === null}
    <p class="note">{t.chargement}</p>
  {:else if clients.length === 0 && cherche}
    <p id="aucun-resultat" class="information">{tr.aucun}</p>
    {#if !archives}<p><a id="creer-depuis-recherche" class="lien-secondaire" href="/app/clients/nouveau/">{tr.creer}</a></p>{/if}
  {:else if clients.length === 0}
    <p id="aucun-client" class="information">{archives ? ta.vide : t.vide}</p>
  {:else}
    <ul class="liste-fiches">
      {#each clients as c (c.id)}
        <li>
          <a class="ligne-fiche" href={`/app/clients/fiche/?id=${encodeURIComponent(c.id)}`} data-id={c.id}>
            <span class="nom-fiche">{c.nom}</span>
            <span class="detail-fiche">{types[c.type]} · {c.archive_le ? ta.archiveLe(jourArchive(c.archive_le)) : (c.telephone ?? t.sansTelephone)}</span>
          </a>
        </li>
      {/each}
    </ul>
    {#if affinez}<p id="affinez" class="information">{tr.affinez}</p>{/if}
  {/if}
  {#if archives}
    <p><a id="retour-courants" class="lien-secondaire" href="/app/clients/">{ta.retour}</a></p>
  {:else if archivesExistent}
    <p><a id="vers-archives" class="lien-secondaire" href="/app/clients/archives/">{ta.lien}</a></p>
  {/if}
</section>
