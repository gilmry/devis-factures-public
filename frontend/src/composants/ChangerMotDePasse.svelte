<script lang="ts">
  // Changer de mot de passe depuis « Mon compte » (story 1.3, FR-006) : l'actuel, puis le nouveau.
  // Les autres sessions du compte sont fermées, celle-ci reste. Les deux champs sont vidés après chaque
  // envoi : rien n'est gardé par l'écran. Écrit à neuf.
  import { client, messageErreur } from '../client';
  import { changerMotDePasse as t, commun } from '../textes/identite';

  let actuel = $state('');
  let nouveau = $state('');
  let erreur = $state<string | null>(null);
  let fait = $state(false);
  let envoi = $state(false);

  async function changer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    fait = false;
    if (!actuel || !nouveau) {
      erreur = t.champsVides;
      return;
    }
    envoi = true;
    try {
      const { error, response } = await client.PUT('/api/v1/compte/mot-de-passe', { body: { actuel, nouveau } });
      if (response.status === 204) fait = true;
      else if (response.status === 429) erreur = t.verrou;
      else erreur = response.status === 400 ? messageErreur(error, response.status) : commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    actuel = '';
    nouveau = '';
    envoi = false;
  }
</script>

<section id="changer-mot-de-passe" aria-labelledby="titre-changer">
  <h2 id="titre-changer">{t.titre}</h2>
  <form class="formulaire" onsubmit={changer} novalidate>
    <label for="actuel">{t.actuel}</label>
    <input id="actuel" type="password" bind:value={actuel} autocomplete="current-password" maxlength="128" />
    <label for="nouveau">{t.nouveau}</label>
    <input id="nouveau" type="password" bind:value={nouveau} autocomplete="new-password" maxlength="128" />
    <button id="changer" type="submit" disabled={envoi}>{t.valider}</button>
    {#if fait}<p id="fait" class="information" role="status">{t.fait}</p>{/if}
    {#if erreur}<p id="erreur-changer" class="erreur" role="alert">{erreur}</p>{/if}
  </form>
</section>

<style>
  /* Un titre de section sous celui de la page, à sa mesure (téléphone d'abord). */
  h2 { font-size: 1.125rem; margin: 1.5rem 0 0; }
</style>
