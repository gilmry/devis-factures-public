<script lang="ts">
  // Choisir mon mot de passe depuis le lien de confirmation (story 1.1) : le compte devient actif, la
  // session s'ouvre, l'écran passe à l'accueil.
  //
  // Repris de Carnet (frontend/src/components/Activation.svelte, commit 0599224c, licence MIT,
  // AVIS-TIERS.md), réduit : sans enrôlement du second facteur ni codes de récupération (ADR-014,
  // ADR-015 point 3) ; le jeton vient de la partie de l'adresse après « # » (jamais envoyée au
  // serveur avec la page) au lieu de `?jeton=`, et il quitte la barre d'adresse dès qu'il est lu ;
  // textes au catalogue ; lien échu ou déjà utilisé : on propose d'en demander un autre.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun, confirmation as t } from '../textes/identite';

  let jeton = $state('');
  let motDePasse = $state('');
  let erreur = $state<string | null>(null);
  let perime = $state(false);
  let envoi = $state(false);
  let lu = $state(false);

  onMount(() => {
    jeton = window.location.hash.slice(1);
    if (jeton) history.replaceState(null, '', window.location.pathname);
    lu = true;
  });

  async function confirmer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    envoi = true;
    try {
      const { error, response } = await client.POST('/api/v1/inscription/confirmer', { body: { jeton, mot_de_passe: motDePasse } });
      if (response.ok) {
        motDePasse = '';
        window.location.replace('/app/');
        return;
      }
      if (response.status === 404) {
        perime = true;
        motDePasse = '';
      } else erreur = response.status === 400 ? messageErreur(error, response.status) : commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="confirmation" data-etat={!lu ? 'lecture' : perime ? 'perime' : jeton ? 'mot_de_passe' : 'sans_lien'}>
  {#if perime}
    <p id="perime" class="erreur" role="alert">{t.perime}</p>
    <p><a class="bouton" href="/app/inscription/">{t.nouveauLien}</a></p>
  {:else if jeton}
    <p>{t.intro}</p>
    <form class="formulaire" onsubmit={confirmer} novalidate>
      <label for="mot-de-passe">{t.motDePasse}</label>
      <input id="mot-de-passe" type="password" bind:value={motDePasse} autocomplete="new-password" maxlength="128" />
      <button id="valider" type="submit" disabled={envoi}>{t.valider}</button>
      {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
    </form>
  {:else if lu}
    <p>{t.sansLien}</p>
    <p><a class="lien-secondaire" href="/app/inscription/">{t.nouveauLien}</a></p>
  {/if}
</section>
