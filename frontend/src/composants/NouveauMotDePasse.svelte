<script lang="ts">
  // Choisir un nouveau mot de passe par le lien reçu (story 1.3) : le lien est consommé une fois, les
  // sessions du compte sont fermées, un éventuel verrou est levé ; l'écran propose de se connecter.
  //
  // Repris de Carnet (frontend/src/components/MotDePasse.svelte, commit 0599224c, licence MIT,
  // AVIS-TIERS.md), réduit au choix du nouveau mot de passe : le jeton vient de la partie de
  // l'adresse après « # » (jamais envoyée au serveur avec la page) au lieu de `?jeton=`, et il quitte
  // la barre d'adresse dès qu'il est lu, comme la confirmation de l'adresse (1.1, E53) ; textes au
  // catalogue ; lien échu ou déjà utilisé : on propose d'en demander un autre ; un mot de passe refusé
  // ne consomme pas le lien.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun, nouveauMotDePasse as t } from '../textes/identite';

  let jeton = $state('');
  let motDePasse = $state('');
  let erreur = $state<string | null>(null);
  let perime = $state(false);
  let fait = $state(false);
  let envoi = $state(false);
  let lu = $state(false);

  onMount(() => {
    jeton = window.location.hash.slice(1);
    if (jeton) history.replaceState(null, '', window.location.pathname);
    lu = true;
  });

  async function choisir(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    envoi = true;
    try {
      const { error, response } = await client.POST('/api/v1/mot-de-passe', { body: { jeton, mot_de_passe: motDePasse } });
      if (response.status === 204) {
        motDePasse = '';
        jeton = '';
        fait = true;
      } else if (response.status === 404) {
        perime = true;
        motDePasse = '';
      } else erreur = response.status === 400 ? messageErreur(error, response.status) : commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="nouveau-mot-de-passe" data-etat={!lu ? 'lecture' : fait ? 'fait' : perime ? 'perime' : jeton ? 'mot_de_passe' : 'sans_lien'}>
  {#if fait}
    <p id="fait" role="status">{t.fait}</p>
    <p><a id="se-connecter" class="bouton" href="/app/connexion/">{t.seConnecter}</a></p>
  {:else if perime}
    <p id="perime" class="erreur" role="alert">{t.perime}</p>
    <p><a class="bouton" href="/app/mot-de-passe-oublie/">{t.nouveauLien}</a></p>
  {:else if jeton}
    <p>{t.intro}</p>
    <form class="formulaire" onsubmit={choisir} novalidate>
      <label for="mot-de-passe">{t.motDePasse}</label>
      <input id="mot-de-passe" type="password" bind:value={motDePasse} autocomplete="new-password" maxlength="128" />
      <button id="valider" type="submit" disabled={envoi}>{t.valider}</button>
      {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
    </form>
  {:else if lu}
    <p>{t.sansLien}</p>
    <p><a class="lien-secondaire" href="/app/mot-de-passe-oublie/">{t.nouveauLien}</a></p>
  {/if}
</section>
