<script lang="ts">
  // « Mon compte » (story 1.2) : l'adresse du compte et « se déconnecter ». L'adresse n'est gardée
  // que le temps de l'affichage : effacée quand la page est quittée (cache de pages du navigateur).
  // Écrit à neuf.
  // Story 4.3 : un élément gardé sur ce téléphone, pas encore en ligne, est annoncé avant de se
  // déconnecter. Story 4.10 (défaut O2) : le service dit combien, et propose d'attendre leur envoi
  // (avec du réseau seulement), de confirmer (ils sont effacés de ce téléphone, rien ne reste
  // consultable) ou de rester connecté (rien n'est effacé). Le compte suit l'attente pendant
  // l'avertissement : un élément qui part le fait baisser. Confirmée sans réseau, la déconnexion
  // efface tout de suite ; la session se ferme au service dès que le réseau revient (la garde, ou la
  // page de connexion), et ce téléphone ne s'ouvre plus que sur la connexion.
  // L'adresse du compte n'est pas montrée sans réseau (rien de ce qui est en ligne n'est gardé).
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { effacerLeCompte, elements, marquerDeconnexion, rejouer, suivre } from '../attente';
  import { deconnexion as tdc } from '../textes/attente';
  import { commun, monCompte as t } from '../textes/identite';
  import { monEntreprise } from '../textes/entreprise';

  let adresse = $state('');
  let erreur = $state<string | null>(null);
  let envoi = $state(false);
  let enAttente = $state(0);
  let avertir = $state(false);
  let attendre = $state(false);
  let restent = $state(false);
  let reseau = $state(true);

  async function lire() {
    try {
      const { data } = await client.GET('/api/v1/session');
      adresse = data?.adresse ?? '';
    } catch {
      // Story 4.10 : sans réseau, la page sert à se déconnecter ; le bandeau dit déjà « hors réseau ».
      adresse = '';
    }
  }

  async function compter() {
    enAttente = (await elements()).length;
    if (avertir && !enAttente && !attendre) avertir = false;
  }

  onMount(() => {
    lire();
    reseau = navigator.onLine;
    const effacer = () => (adresse = '');
    const relire = (e: PageTransitionEvent) => e.persisted && lire();
    const suivreReseau = () => (reseau = navigator.onLine);
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    window.addEventListener('online', suivreReseau);
    window.addEventListener('offline', suivreReseau);
    const arreter = suivre(compter);
    return () => {
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
      window.removeEventListener('online', suivreReseau);
      window.removeEventListener('offline', suivreReseau);
      arreter();
    };
  });

  async function demander() {
    restent = false;
    enAttente = (await elements()).length;
    if (enAttente) avertir = true;
    else await seDeconnecter();
  }

  // Attendre leur envoi : l'appareil les rejoue ; tout est parti, la déconnexion suit ; un élément
  // refusé, ou le réseau perdu, les laisse : l'avertissement le dit, et rien n'est effacé.
  async function attendreLEnvoi() {
    attendre = true;
    await rejouer();
    await compter();
    attendre = false;
    if (!enAttente) await seDeconnecter();
    else restent = true;
  }

  function rester() {
    avertir = false;
    restent = false;
  }

  async function seDeconnecter() {
    if (envoi) return;
    envoi = true;
    erreur = null;
    try {
      const { response } = await client.DELETE('/api/v1/session');
      if (response.status === 204) {
        adresse = '';
        await effacerLeCompte();
        window.location.replace('/app/connexion/');
        return;
      }
      erreur = commun.indisponible;
    } catch {
      // Sans réseau : effacée de ce téléphone tout de suite, fermée au service au retour du réseau.
      adresse = '';
      marquerDeconnexion(true);
      await effacerLeCompte();
      window.location.replace('/app/connexion/');
      return;
    }
    envoi = false;
  }
</script>

<section id="mon-compte">
  <p class="libelle">{t.adresse}</p>
  <p id="adresse-du-compte" class="valeur">{adresse}</p>
  <!-- Story 2.1 : l'identité de l'entreprise, rangée avec le compte (S1V2-E14). -->
  <p><a id="mon-entreprise" class="lien-secondaire" href="/app/entreprise/">{monEntreprise.lien}</a></p>
  {#if avertir}
    <div id="avertissement-deconnexion" class="information" role="alert" data-elements={enAttente}>
      <p id="elements-en-attente">{tdc.question(enAttente)}</p>
      {#if attendre}<p id="envoi-en-cours" class="note">{tdc.attente}</p>{/if}
      {#if restent}<p id="elements-restent" class="erreur">{tdc.restent}</p>{/if}
      <p class="gestes-attente">
        {#if reseau}
          <button id="attendre-envoi" class="bouton" type="button" onclick={attendreLEnvoi} disabled={envoi || attendre}>{tdc.attendre}</button>
        {/if}
        <button id="confirmer-deconnexion" class="geste-attente" type="button" onclick={seDeconnecter} disabled={envoi || attendre}>{tdc.confirmer}</button>
        <button id="rester-connecte" class="geste-attente" type="button" onclick={rester} disabled={attendre}>{tdc.rester}</button>
      </p>
    </div>
  {:else}
    <button id="se-deconnecter" class="bouton" type="button" onclick={demander} disabled={envoi}>{t.seDeconnecter}</button>
  {/if}
  {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
</section>
