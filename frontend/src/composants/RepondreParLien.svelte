<script lang="ts">
  // Story 5.6 — sur la page du lien, tant que le devis attend une réponse : le client demande un code
  // (il part à l'adresse électronique que le devis a figée à l'envoi), le saisit, puis accepte ou
  // refuse. Une seule réponse compte : le service la tient ; un second appui ne fait rien de plus.
  // Un refus du code (faux, périmé, trop d'essais) est dit tel que le service le nomme. Si le devis
  // n'attend plus de réponse, la page se relit et montre son état. Écrit à neuf.
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { reponse as t } from '../textes/lien';
  import type { components } from '../genere/api';

  type Vue = components['schemas']['DevisParLienVue'];
  let { jeton, repondu, relire, introuvable }: { jeton: string; repondu: (v: Vue) => void; relire: () => void; introuvable: () => void } = $props();
  let minutes = $state<number | null>(null);
  let code = $state('');
  let message = $state<string | null>(null);
  let erreur = $state<string | null>(null);
  let enCours = $state(false);
  let reponseEnCours = $state(false);

  const motif = (e: unknown) => (e as { message?: string } | undefined)?.message ?? commun.indisponible;

  async function demander() {
    if (enCours) return;
    enCours = true;
    message = null;
    erreur = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/public/devis/code', { body: { jeton } });
      if (data) {
        minutes = data.valable_minutes;
        code = '';
      } else if (response.status === 404) introuvable();
      else if (response.status === 409 || response.status === 429) message = motif(error);
      else erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  async function repondre(sens: 'accepte' | 'refuse') {
    if (reponseEnCours) return;
    reponseEnCours = true;
    message = null;
    erreur = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/public/devis/reponse', { body: { jeton, code: code.trim(), reponse: sens } });
      if (data) repondu(data);
      else if (response.status === 404) introuvable();
      else if (response.status === 409) relire();
      else if (response.status === 422 || response.status === 429) message = motif(error);
      else erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    reponseEnCours = false;
  }
</script>

<section id="repondre-par-lien" aria-labelledby="titre-reponse" data-etape={minutes === null ? 'demande' : 'code'}>
  <h2 id="titre-reponse" class="titre-lignes">{t.titre}</h2>
  {#if minutes === null}
    <p class="note">{t.explication}</p>
  {:else}
    <p id="code-envoye" class="information" role="status">{t.envoye(minutes)}</p>
    <label for="code">{t.code}</label>
    <input id="code" type="text" inputmode="numeric" autocomplete="one-time-code" maxlength="6" bind:value={code} />
    <p class="gestes-ligne">
      <button id="accepter-devis" class="bouton" type="button" disabled={reponseEnCours} onclick={() => repondre('accepte')}>{reponseEnCours ? t.reponseEnCours : t.accepter}</button>
      <button id="refuser-devis" class="geste" type="button" disabled={reponseEnCours} onclick={() => repondre('refuse')}>{t.refuser}</button>
    </p>
  {/if}
  {#if message}<p id="refus-reponse" class="information" role="alert">{message}</p>{/if}
  {#if erreur}<p id="erreur-reponse" class="erreur" role="alert">{erreur}</p>{/if}
  <p><button id="demander-code" class={minutes === null ? 'bouton' : 'geste'} type="button" disabled={enCours} onclick={demander}>{enCours ? t.enCours : minutes === null ? t.demander : t.redemander}</button></p>
</section>
