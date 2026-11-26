<script lang="ts">
  // Créer un compte (story 1.1) : l'adresse seule. Le service répond toujours la même chose ; l'écran
  // passe alors à la page « message parti ». Un double appui n'envoie qu'une demande. Écrit à neuf.
  import { client, messageErreur } from '../client';
  import { commun, inscription as t } from '../textes/identite';

  let adresse = $state('');
  let erreur = $state<string | null>(null);
  let envoi = $state(false);

  async function demander(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    envoi = true;
    try {
      const { error, response } = await client.POST('/api/v1/inscription', { body: { adresse } });
      if (response.status === 202) {
        window.location.assign('/app/inscription/envoye/');
        return;
      }
      erreur = response.status === 400 ? messageErreur(error, response.status) : commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<form id="inscription" class="formulaire" onsubmit={demander} novalidate>
  <label for="adresse">{t.adresse}</label>
  <input id="adresse" type="email" bind:value={adresse} autocomplete="email" inputmode="email" maxlength="254" />
  <button id="envoyer" type="submit" disabled={envoi}>{t.envoyer}</button>
  {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
</form>
