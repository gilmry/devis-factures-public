<script lang="ts">
  // Fermer son compte depuis « Mon compte » (story 1.6, FR-009 ; ADR-017). Le service dit d'abord ce
  // qui sera effacé, ce qui sera gardé et combien de temps, et propose la copie des données (1.5) ;
  // la fermeture se confirme par le mot de passe actuel, jamais gardé par l'écran. Fermé : ce que ce
  // téléphone gardait est effacé, et la page de connexion le dit. Écrit à neuf.
  import { client, messageErreur } from '../client';
  import { effacerLeCompte } from '../attente';
  import { commun, fermerCompte as t } from '../textes/identite';

  let ouvert = $state(false);
  let documents = $state(0);
  let mois = $state<number | null>(null);
  let motDePasse = $state('');
  let erreur = $state<string | null>(null);
  let envoi = $state(false);

  async function annoncer() {
    if (envoi) return;
    envoi = true;
    erreur = null;
    try {
      const { data, response } = await client.GET('/api/v1/compte/fermeture');
      if (response.status === 200 && data) {
        documents = data.documents_emis;
        mois = data.conservation_mois ?? null;
        ouvert = true;
      } else erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }

  function renoncer() {
    ouvert = false;
    motDePasse = '';
    erreur = null;
  }

  async function fermer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    if (!motDePasse) {
      erreur = t.motDePasseVide;
      return;
    }
    envoi = true;
    try {
      const { error, response } = await client.POST('/api/v1/compte/fermeture', { body: { mot_de_passe: motDePasse } });
      motDePasse = '';
      if (response.status === 204) {
        await effacerLeCompte();
        window.location.replace('/app/connexion/#compte-ferme');
        return;
      }
      if (response.status === 429) erreur = t.verrou;
      else erreur = response.status === 400 ? messageErreur(error, response.status) : commun.indisponible;
    } catch {
      motDePasse = '';
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="fermer-compte" aria-labelledby="titre-fermer" data-etat={ouvert ? 'annonce' : 'repos'}>
  <h2 id="titre-fermer">{t.titre}</h2>
  {#if ouvert}
    <div id="annonce-fermeture" class="information" role="alert">
      <p id="fermeture-definitive">{t.definitif}</p>
      <p id="fermeture-efface">{t.efface}</p>
      <p id="fermeture-garde" data-documents={documents}>{t.garde(documents)}{#if documents > 0}{' '}{mois === null ? t.sansDuree : t.duree(mois)}{' '}{t.adresse}{/if}</p>
    </div>
    <p id="fermeture-copie" class="note">{t.copie} <a id="vers-ma-copie" class="lien-secondaire" href="#mes-donnees">{t.versCopie}</a></p>
    <form class="formulaire" onsubmit={fermer} novalidate>
      <label for="mot-de-passe-fermeture">{t.motDePasse}</label>
      <input id="mot-de-passe-fermeture" type="password" bind:value={motDePasse} autocomplete="current-password" maxlength="128" />
      {#if erreur}<p id="erreur-fermeture" class="erreur" role="alert">{erreur}</p>{/if}
      <button id="confirmer-fermeture" type="submit" disabled={envoi}>{t.confirmer}</button>
      <button id="renoncer-fermeture" class="geste-attente" type="button" onclick={renoncer} disabled={envoi}>{t.renoncer}</button>
    </form>
  {:else}
    <p class="note">{t.intro}</p>
    <button id="ouvrir-fermeture" class="geste-attente" type="button" onclick={annoncer} disabled={envoi}>{t.ouvrir}</button>
  {/if}
  {#if erreur && !ouvert}<p id="erreur-fermeture" class="erreur" role="alert">{erreur}</p>{/if}
</section>

<style>
  /* Un titre de section sous celui de la page, à sa mesure (téléphone d'abord). */
  h2 { font-size: 1.125rem; margin: 1.5rem 0 0; }
  /* Dernière section de la page : ses gestes restent au-dessus de la barre du bas, même sur deux lignes. */
  section { margin-bottom: 2rem; }
</style>
