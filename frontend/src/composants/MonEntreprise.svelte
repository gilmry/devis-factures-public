<script lang="ts">
  // « Mon entreprise » (story 2.1) : lire l'identité de l'entreprise, la saisir, l'enregistrer depuis
  // sa version (S0.12). Écrit à neuf. L'écran n'est jamais juge : les refus de saisie (nom vide,
  // texte trop long, adresse mal formée) viennent du service, tous listés. Si l'identité a changé
  // sur un autre appareil, rien n'est écrasé et la saisie reste à l'écran ; story S1 : les deux
  // versions entières sont montrées, et l'on garde l'une ou l'autre.
  import { onMount, tick } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { monEntreprise as t } from '../textes/entreprise';
  import DeuxVersions from './DeuxVersions.svelte';
  import { versions as tv } from '../textes/versions';

  const vide = { nom: '', forme: '', activite: '', adresse: '', ville: '', telephone: '', courriel: '' };
  let champs = $state({ ...vide });
  let version = $state<number | null>(null);
  let pret = $state(false);
  let erreur = $state<string | null>(null);
  let information = $state<string | null>(null);
  let envoi = $state(false);
  // Story S1 : la version en ligne renvoyée avec le refus (409), et sa version.
  type Identite = typeof vide;
  let enLigne = $state<Identite | null>(null);
  let versionEnLigne = $state(0);
  const libelles: [keyof Identite, string][] = [['nom', t.nom], ['forme', t.forme], ['activite', t.activite], ['adresse', t.adresse], ['ville', t.ville], ['telephone', t.telephone], ['courriel', t.courriel]];
  const lignesDe = (v: Identite) => libelles.map(([cle, libelle]) => ({ libelle, valeur: v[cle] ?? '' }));

  async function lire() {
    try {
      const { data, response } = await client.GET('/api/v1/entreprise');
      if (data) {
        champs = { ...data.identite };
        version = data.version;
      } else if (response.status !== 404) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    pret = true;
  }

  onMount(() => {
    lire();
  });

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    envoi = true;
    erreur = null;
    information = null;
    try {
      const corps = version === null ? { ...champs } : { ...champs, version };
      const { data, error, response } = await client.PUT('/api/v1/entreprise', { body: corps });
      if (data) {
        champs = { ...data.identite };
        version = data.version;
        information = t.enregistre;
      } else if (response.status === 409) {
        const conflit = (error as { en_ligne?: { version?: number; donnee?: Identite } } | undefined)?.en_ligne;
        if (typeof conflit?.version === 'number' && conflit.donnee) {
          enLigne = { ...vide, ...conflit.donnee };
          versionEnLigne = conflit.version;
        }
        erreur = t.conflit;
      } else if (response.status === 400) erreur = messageErreur(error, response.status);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
    // La réponse est dite sous le bouton, en bas d'un long formulaire : elle est amenée à l'écran
    // (au-dessus de la barre basse), sans quoi un téléphone ne la montrerait pas.
    await tick();
    document.querySelector('#entreprise [role="alert"], #entreprise [role="status"]')?.scrollIntoView({ block: 'center' });
  }

  function garderLaMienne() {
    version = versionEnLigne;
    enLigne = null;
    erreur = null;
    document.querySelector<HTMLFormElement>('#entreprise')?.requestSubmit();
  }
  function garderEnLigne() {
    if (!enLigne) return;
    champs = { ...enLigne };
    version = versionEnLigne;
    enLigne = null;
    erreur = null;
    information = tv.gardeeEnLigne;
  }
  function revenir() {
    enLigne = null;
  }
</script>

<form id="entreprise" class="formulaire" onsubmit={enregistrer} novalidate data-pret={pret ? '' : undefined} data-version={version ?? ''}>
  <p>{t.facultatif}</p>
  <label for="nom">{t.nom}</label>
  <input id="nom" bind:value={champs.nom} autocomplete="organization" />
  <label for="forme">{t.forme}</label>
  <input id="forme" bind:value={champs.forme} />
  <label for="activite">{t.activite}</label>
  <input id="activite" bind:value={champs.activite} />
  <label for="adresse-entreprise">{t.adresse}</label>
  <textarea id="adresse-entreprise" bind:value={champs.adresse} rows="3" autocomplete="street-address"></textarea>
  <label for="ville">{t.ville}</label>
  <input id="ville" bind:value={champs.ville} autocomplete="address-level2" />
  <label for="telephone">{t.telephone}</label>
  <input id="telephone" type="tel" bind:value={champs.telephone} autocomplete="tel" inputmode="tel" />
  <label for="courriel">{t.courriel}</label>
  <input id="courriel" type="email" bind:value={champs.courriel} autocomplete="email" inputmode="email" />
  <button id="enregistrer" type="submit" disabled={envoi || !pret}>{t.enregistrer}</button>
  {#if information}<p id="information" class="information" role="status">{information}</p>{/if}
  {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
  {#if enLigne}
    <DeuxVersions mienne={lignesDe(champs)} enLigne={lignesDe(enLigne)} envoi={envoi} {garderLaMienne} {garderEnLigne} {revenir} />
  {/if}
</form>
