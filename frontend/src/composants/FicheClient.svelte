<script lang="ts">
  // La fiche d'un client (story 3.2) : toute la fiche, lue par son identifiant (`?id=`). Une fiche
  // qui n'existe pas, ou d'un autre compte (même réponse du service), est dite clairement, sans
  // erreur brute. La fiche n'est gardée que le temps de l'affichage. Écrit à neuf.
  // Story 3.7 : « Retirer ce client », après confirmation ; le service choisit (archivé s'il figure
  // sur un document, supprimé sinon) et l'écran dit ce qu'il a fait. Une fiche archivée est en
  // lecture seule (pas de « Modifier ») et se rétablit.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { archives as ta, champs, fiche as t, jourArchive, retrait as tr, types } from '../textes/clients';

  type Vue = { id: string; version: number; nom: string; type: 'particulier' | 'entreprise'; adresse?: string | null; ville?: string | null; telephone?: string | null; adresse_electronique?: string | null; notes?: string | null; archive_le?: string | null };
  let vue = $state<Vue | null>(null);
  let introuvable = $state(false);
  let erreur = $state<string | null>(null);
  let confirmer = $state(false);
  let enCours = $state(false);
  let supprime = $state(false);
  let message = $state<string | null>(null);

  /** Réponse d'un retrait ou d'un rétablissement : 409 porte la fiche en ligne. */
  function refus(error: unknown, status: number) {
    const en = (error as { en_ligne?: { donnee?: Vue } } | undefined)?.en_ligne?.donnee;
    if (status === 409 && en) {
      vue = en;
      message = tr.conflit;
    } else if (status === 404) introuvable = true;
    else if (status !== 401) erreur = messageErreur(error, status);
  }

  async function retirer() {
    if (!vue || enCours) return;
    enCours = true;
    try {
      const { data, error, response } = await client.POST('/api/v1/clients/{id}/retrait', { params: { path: { id: vue.id } }, body: { version: vue.version, confirmation: true } });
      confirmer = false;
      if (data) {
        if (data.issue === 'supprime') {
          supprime = true;
          vue = null;
          message = tr.supprime;
        } else if (data.client) {
          vue = data.client;
          message = tr.archive;
        }
      } else refus(error, response.status);
    } catch {
      erreur = commun.reseau;
    } finally {
      enCours = false;
    }
  }

  async function retablir() {
    if (!vue || enCours) return;
    enCours = true;
    try {
      const { data, error, response } = await client.POST('/api/v1/clients/{id}/retablissement', { params: { path: { id: vue.id } }, body: { version: vue.version } });
      if (data) {
        vue = data;
        message = tr.retabli;
      } else refus(error, response.status);
    } catch {
      erreur = commun.reseau;
    } finally {
      enCours = false;
    }
  }

  async function lire() {
    const id = new URLSearchParams(window.location.search).get('id') ?? '';
    try {
      const { data, response } = await client.GET('/api/v1/clients/{id}', { params: { path: { id } } });
      if (data) vue = data;
      else if (response.status === 404) introuvable = true;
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

  const lignes = $derived(
    vue
      ? [
          { cle: 'type', libelle: champs.type, valeur: types[vue.type] },
          { cle: 'telephone', libelle: champs.telephone, valeur: vue.telephone },
          { cle: 'adresse-electronique', libelle: champs.adresseElectronique, valeur: vue.adresse_electronique },
          { cle: 'adresse', libelle: champs.adresse, valeur: vue.adresse },
          { cle: 'ville', libelle: champs.ville, valeur: vue.ville },
          { cle: 'notes', libelle: champs.notes, valeur: vue.notes },
        ]
      : [],
  );
</script>

<section id="fiche-client" data-etat={erreur ? 'erreur' : introuvable ? 'introuvable' : supprime ? 'supprime' : vue ? (vue.archive_le ? 'archive' : 'fiche') : 'chargement'}>
  {#if message}
    <p id="message-retrait" class="information" role="status">{message}</p>
  {/if}
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if introuvable}
    <p id="introuvable" class="information" role="alert">{t.introuvable}</p>
  {:else if supprime}
    <!-- Supprimé : plus rien à montrer ; le retour à la liste suit. -->
  {:else if vue}
    <h2 id="nom-du-client" class="nom-fiche">{vue.nom}</h2>
    {#if vue.archive_le}
      <p id="archive" class="information">{tr.enLectureSeule(jourArchive(vue.archive_le))}</p>
    {/if}
    <dl class="fiche">
      {#each lignes as l (l.cle)}
        <dt>{l.libelle}</dt>
        <dd id={`fiche-${l.cle}`} class={l.valeur ? 'texte-saisi' : 'note'}>{l.valeur ?? t.sansValeur}</dd>
      {/each}
    </dl>
    {#if vue.archive_le}
      <p><button id="retablir" class="bouton" type="button" disabled={enCours} onclick={retablir}>{tr.retablir}</button></p>
    {:else}
      <p><a id="modifier" class="bouton" href={`/app/clients/modifier/?id=${encodeURIComponent(vue.id)}`}>{t.modifier}</a></p>
    {/if}
  {:else}
    <p class="note">{t.chargement}</p>
  {/if}
  <p><a id="retour-liste" class="lien-secondaire" href="/app/clients/">{t.retour}</a></p>
  {#if vue?.archive_le}
    <p><a id="vers-archives" class="lien-secondaire" href="/app/clients/archives/">{ta.lien}</a></p>
  {:else if vue}
    {#if confirmer}
      <div id="confirmation-retrait" class="information" role="alert">
        <p id="question-retrait"><strong>{tr.question(vue.nom)}</strong></p>
        <p>{tr.explication}</p>
        <p class="gestes-ligne">
          <button id="confirmer-retrait" class="bouton danger" type="button" disabled={enCours} onclick={retirer}>{tr.confirmer}</button>
          <button id="garder" class="geste" type="button" onclick={() => (confirmer = false)}>{tr.garder}</button>
        </p>
      </div>
    {:else}
      <p><button id="retirer" class="geste" type="button" onclick={() => { confirmer = true; message = null; }}>{tr.retirer}</button></p>
    {/if}
  {/if}
</section>
