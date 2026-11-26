<script lang="ts">
  // Story 5.5 — sur un devis envoyé, pas expiré : obtenir le lien à transmettre au client. Un nouveau
  // lien est tiré à chaque demande, le précédent ne s'ouvre plus (l'écran le dit). Un client sans
  // adresse électronique au devis ne pourra pas répondre par le lien : l'écran le dit (défaut O4).
  // Le lien n'est gardé que le temps de l'affichage. Écrit à neuf.
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { obtenir as t } from '../textes/lien';

  let { devis, refuse }: { devis: string; refuse: (message: string) => void } = $props();
  let lien = $state<string | null>(null);
  let sansAdresse = $state(false);
  let copie = $state(false);
  let erreur = $state<string | null>(null);
  let enCours = $state(false);

  async function demander() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    copie = false;
    try {
      const { data, error, response } = await client.POST('/api/v1/devis/{id}/lien', { params: { path: { id: devis } } });
      if (data) {
        lien = new URL(data.lien, window.location.origin).href;
        sansAdresse = data.sans_adresse;
      } else if (response.status === 409) refuse((error as { message?: string } | undefined)?.message ?? commun.indisponible);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  async function copier() {
    if (!lien) return;
    try {
      await navigator.clipboard.writeText(lien);
      copie = true;
    } catch {
      copie = false;
    }
  }
</script>

<section id="lien-devis" aria-labelledby="titre-lien">
  <h2 id="titre-lien" class="titre-lignes">{t.titre}</h2>
  <p class="note">{t.explication}</p>
  {#if erreur}<p id="erreur-lien" class="erreur" role="alert">{erreur}</p>{/if}
  {#if lien}
    <label for="lien-client">{t.libelle}</label>
    <input id="lien-client" type="text" readonly value={lien} />
    <p class="gestes-ligne">
      <button id="copier-lien" class="geste" type="button" onclick={copier}>{t.copier}</button>
      {#if copie}<span id="lien-copie" role="status">{t.copie}</span>{/if}
    </p>
    {#if sansAdresse}<p id="lien-sans-adresse" class="information" role="alert">{t.sansAdresse}</p>{/if}
    <p class="note">{t.remplace}</p>
  {/if}
  <p><button id="obtenir-lien" class={lien ? 'geste' : 'bouton'} type="button" disabled={enCours} onclick={demander}>{enCours ? t.enCours : t.obtenir}</button></p>
</section>
