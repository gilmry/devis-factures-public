<script lang="ts">
  // « Mon entreprise », bloc « logo » (story S4) : voir le logo en ligne, le déposer, le remplacer,
  // le retirer. Écrit à neuf. L'image est relue par le client unique (jamais une adresse écrite dans
  // la page) et montrée par une adresse `data:`, que la politique de sécurité des pages admet
  // (`img-src 'self' data:`). L'écran n'est jamais juge : les refus (type, poids, fichier déguisé)
  // viennent du service. Les documents déjà émis gardent le logo de leur émission.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { logo as t } from '../textes/entreprise';

  let image = $state<string | null>(null);
  let pret = $state(false);
  let envoi = $state(false);
  let erreur = $state<string | null>(null);
  let information = $state<string | null>(null);
  let champ: HTMLInputElement | undefined = $state();

  function enAdresseData(b: Blob): Promise<string> {
    return new Promise((ok, ko) => {
      const lecteur = new FileReader();
      lecteur.onload = () => ok(String(lecteur.result));
      lecteur.onerror = () => ko(lecteur.error);
      lecteur.readAsDataURL(b);
    });
  }

  async function lire() {
    try {
      const { data, response } = await client.GET('/api/v1/entreprise/logo', { parseAs: 'blob' });
      if (response.ok && data) image = await enAdresseData(data as unknown as Blob);
      else if (response.status === 404) image = null;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    pret = true;
  }

  onMount(() => {
    lire();
  });

  async function deposer() {
    const fichier = champ?.files?.[0];
    if (!fichier || envoi) return;
    envoi = true;
    erreur = null;
    information = null;
    try {
      const { response, error } = await client.PUT('/api/v1/entreprise/logo', {
        body: fichier as unknown as string,
        bodySerializer: (b: unknown) => b as BodyInit,
        headers: { 'Content-Type': fichier.type || 'application/octet-stream' },
      });
      if (response.ok) {
        await lire();
        information = t.enregistre;
      } else if ([400, 413, 415].includes(response.status)) erreur = messageErreur(error, response.status);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    if (champ) champ.value = '';
    envoi = false;
  }

  async function retirer() {
    if (envoi) return;
    envoi = true;
    erreur = null;
    information = null;
    try {
      const { response } = await client.DELETE('/api/v1/entreprise/logo');
      if (response.status === 204 || response.status === 404) {
        image = null;
        information = t.retire;
      } else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="logo" class="bloc-logo" data-pret={pret ? '' : undefined} data-logo={image ? 'present' : 'absent'}>
  <h2>{t.titre}</h2>
  <p class="note">{t.aide}</p>
  {#if image}
    <img id="logo-image" class="logo" src={image} alt={t.alt} />
  {:else}
    <p id="logo-absent">{t.absent}</p>
  {/if}
  <input id="logo-fichier" class="fichier" type="file" accept="image/png,image/jpeg,image/webp" bind:this={champ} onchange={deposer} disabled={envoi || !pret} />
  <label for="logo-fichier" class="bouton" aria-disabled={envoi || !pret}>{image ? t.remplacer : t.deposer}</label>
  {#if image}<button id="logo-retirer" class="bouton" type="button" onclick={retirer} disabled={envoi}>{t.retirer}</button>{/if}
  {#if information}<p id="logo-information" class="information" role="status">{information}</p>{/if}
  {#if erreur}<p id="logo-erreur" class="erreur" role="alert">{erreur}</p>{/if}
</section>
