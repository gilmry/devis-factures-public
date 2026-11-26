<script lang="ts">
  // Se connecter (story 1.2) : adresse et mot de passe, puis l'accueil.
  //
  // Repris de Carnet (frontend/src/components/Connexion.svelte, commit 0599224c, licence MIT,
  // AVIS-TIERS.md), réduit : sans établissement ni second facteur (ADR-014, ADR-015 point 3), un seul
  // échange ; textes au catalogue. Ajouté : le même message, que l'adresse soit inconnue ou le mot de
  // passe faux (le service répond pareil) ; au cinquième échec de cette page, le verrou est dit, sans
  // dire si le compte existe (le service, lui, verrouille le compte s'il existe : réponse
  // identique) ; une session close en cours d'usage est dite (`?fin=session`). Le mot de passe est
  // effacé du champ après chaque envoi.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { deconnexionDue, marquerDeconnexion } from '../attente';
  import { commun, connexion as t, fermerCompte } from '../textes/identite';

  const ECHECS_AVANT_VERROU = 5;
  let adresse = $state('');
  let motDePasse = $state('');
  let echecs = $state(0);
  let erreur = $state<string | null>(null);
  let information = $state<string | null>(null);
  let envoi = $state(false);

  // Story 4.10 : une déconnexion confirmée sans réseau ferme la session au service dès que le réseau
  // revient (rien n'est montré de plus : l'appareil n'en garde plus rien).
  async function fermerLaSessionDue() {
    if (!deconnexionDue()) return;
    try {
      const { response } = await client.DELETE('/api/v1/session');
      if (response.status === 204 || response.status === 401) marquerDeconnexion(false);
    } catch {
      // toujours sans réseau : au prochain retour
    }
  }

  onMount(() => {
    if (new URLSearchParams(window.location.search).get('fin') === 'session') information = t.finDeSession;
    // Story 1.6 : on arrive ici après avoir fermé son compte.
    if (window.location.hash === '#compte-ferme') information = fermerCompte.ferme;
    fermerLaSessionDue();
    window.addEventListener('online', fermerLaSessionDue);
    return () => window.removeEventListener('online', fermerLaSessionDue);
  });

  async function seConnecter(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    information = null;
    if (!adresse.trim() || !motDePasse) {
      erreur = t.champsVides;
      return;
    }
    envoi = true;
    try {
      const { response } = await client.POST('/api/v1/session', { body: { adresse, mot_de_passe: motDePasse } });
      motDePasse = '';
      if (response.ok) {
        marquerDeconnexion(false);
        window.location.replace('/app/');
        return;
      }
      if (response.status === 401) {
        echecs += 1;
        erreur = echecs >= ECHECS_AVANT_VERROU ? t.verrou : t.refus;
      } else erreur = commun.indisponible;
    } catch {
      motDePasse = '';
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<form id="connexion" class="formulaire" onsubmit={seConnecter} novalidate data-echecs={echecs}>
  {#if information}<p id="information" class="information" role="status">{information}</p>{/if}
  <label for="adresse">{t.adresse}</label>
  <input id="adresse" type="email" bind:value={adresse} autocomplete="username" inputmode="email" maxlength="254" />
  <label for="mot-de-passe">{t.motDePasse}</label>
  <input id="mot-de-passe" type="password" bind:value={motDePasse} autocomplete="current-password" maxlength="128" />
  <button id="se-connecter" type="submit" disabled={envoi}>{t.seConnecter}</button>
  {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
</form>
