<script lang="ts">
  // Mot de passe oublié (story 1.3) : l'adresse seule ; le service répond toujours la même chose,
  // l'écran dit la même phrase, que l'adresse ait un compte ou non.
  //
  // Repris de Carnet (frontend/src/components/MotDePasse.svelte, commit 0599224c, licence MIT,
  // AVIS-TIERS.md), réduit à la demande du lien : sans établissement (ADR-015, point 3) ; le choix du
  // nouveau mot de passe est l'îlot NouveauMotDePasse ; textes au catalogue ; un double appui
  // n'envoie qu'une demande ; une adresse refusée est dite (message du service).
  import { client, messageErreur } from '../client';
  import { commun, motDePasseOublie as t } from '../textes/identite';

  let adresse = $state('');
  let erreur = $state<string | null>(null);
  let envoye = $state(false);
  let envoi = $state(false);

  async function demander(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    envoi = true;
    try {
      const { error, response } = await client.POST('/api/v1/mot-de-passe/oublie', { body: { adresse } });
      if (response.status === 202) envoye = true;
      else erreur = response.status === 400 ? messageErreur(error, response.status) : commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="mot-de-passe-oublie" data-etat={envoye ? 'envoye' : 'demande'}>
  {#if envoye}
    <p id="message-parti" role="status">{t.envoye}</p>
    <p>{t.suite}</p>
  {:else}
    <p>{t.intro}</p>
    <form class="formulaire" onsubmit={demander} novalidate>
      <label for="adresse">{t.adresse}</label>
      <input id="adresse" type="email" bind:value={adresse} autocomplete="username" inputmode="email" maxlength="254" />
      <button id="envoyer" type="submit" disabled={envoi}>{t.envoyer}</button>
      {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
    </form>
  {/if}
</section>
