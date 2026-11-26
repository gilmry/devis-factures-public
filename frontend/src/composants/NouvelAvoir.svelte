<script lang="ts">
  // Story 6.5 — la page « avoir — nouveau » (`/app/factures/avoir/?id=…`) : corriger une facture
  // émise. Les lignes de la facture, telles que le service les rend, avec ce qui reste à créditer de
  // chacune ; le professionnel dit la quantité à créditer et le motif (exigé si la règle du pays
  // l'exige). Avant d'émettre, le service montre l'avertissement que le profil exige (6.10) ; l'avoir
  // part après confirmation. L'identifiant est tiré ici : la demande est rejouable. Les refus du
  // service (contenu, motif, plafond) sont montrés tels quels ; l'écran ne contrôle ni ne calcule rien.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { nouvelAvoir as t } from '../textes/factures';
  import type { components } from '../genere/api';

  type Vue = components['schemas']['AvoirsVue'];
  let facture = $state('');
  let vue = $state<Vue | null>(null);
  let introuvable = $state(false);
  let erreur = $state<string | null>(null);
  let envoi = $state(false);
  let avertissement = $state<string | null>(null);
  const id = crypto.randomUUID();
  let quantites = $state<Record<number, string>>({});
  let motif = $state('');

  onMount(async () => {
    facture = new URLSearchParams(window.location.search).get('id') ?? '';
    try {
      const { data, response } = await client.GET('/api/v1/factures/{id}/avoirs', { params: { path: { id: facture } } });
      if (data) vue = data;
      else if (response.status === 404) introuvable = true;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  });

  function lignes() {
    return Object.entries(quantites)
      .filter(([, q]) => q.trim() !== '')
      .map(([l, q]) => ({ ligne: Number(l), quantite: q.trim() }));
  }

  async function emettre() {
    const { data, error, response } = await client.POST('/api/v1/factures/{id}/avoirs', {
      params: { path: { id: facture } },
      body: { id, motif: motif.trim() ? motif : null, lignes: lignes() },
    });
    if (data) {
      window.location.assign(`/app/factures/fiche/?id=${encodeURIComponent(facture)}#avoirs`);
      return true;
    }
    if (response.status === 404) introuvable = true;
    else if (response.status !== 401) erreur = messageErreur(error, response.status);
    return false;
  }

  async function demander(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    if (lignes().length === 0) {
      erreur = t.aucuneLigne;
      return;
    }
    envoi = true;
    try {
      const { data, error, response } = await client.POST('/api/v1/factures/{id}/avoirs/avertissement', { params: { path: { id: facture } }, body: { avoir: id } });
      if (data && data.avertissement) {
        avertissement = data.avertissement;
      } else if (data) {
        if (await emettre()) return;
      } else if (response.status === 404) introuvable = true;
      else if (response.status !== 401) erreur = messageErreur(error, response.status);
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }

  async function confirmer() {
    if (envoi) return;
    envoi = true;
    erreur = null;
    try {
      if (await emettre()) return;
    } catch {
      erreur = commun.reseau;
    }
    avertissement = null;
    envoi = false;
  }
</script>

<section id="nouvel-avoir" data-etat={introuvable ? 'introuvable' : vue ? (!vue.emise ? 'brouillon' : vue.annulee ? 'annulee' : 'formulaire') : erreur ? 'erreur' : 'chargement'}>
  {#if introuvable}
    <p id="introuvable" class="information" role="alert">{t.introuvable}</p>
  {:else if vue && !vue.emise}
    <p id="avoir-brouillon" class="information" role="alert">{t.brouillon}</p>
  {:else if vue && vue.annulee}
    <p id="avoir-annulee" class="information" role="alert">{t.annulee}</p>
  {:else if vue}
    <p class="note">{t.explication}</p>
    <form class="formulaire" onsubmit={demander} novalidate>
      <ol id="lignes-a-crediter" class="liste-lignes">
        {#each vue.lignes as l (l.ligne)}
          <li class="ligne-lue ligne-a-crediter" data-ligne={l.ligne}>
            <span class="designation-lue">{l.designation}</span>
            <span class="detail-fiche">{t.facture}{' : '}{l.quantite}{#if l.unite}{' '}{l.unite}{/if}{' · '}{t.reste}{' : '}{l.reste ?? t.toutCredite}</span>
            {#if l.remisee}<span class="detail-fiche note">{t.remisee}</span>{/if}
            {#if l.reste}
              <label for={`crediter-${l.ligne}`}>{t.crediter}</label>
              <input id={`crediter-${l.ligne}`} class="quantite-a-crediter" bind:value={quantites[l.ligne]} inputmode="decimal" autocomplete="off" placeholder={l.reste} />
            {/if}
          </li>
        {/each}
      </ol>
      <label for="avoir-motif">{vue.motif_obligatoire ? t.motifObligatoire : t.motif}</label>
      <textarea id="avoir-motif" bind:value={motif} maxlength="500" rows="2" required={vue.motif_obligatoire}></textarea>
      {#if avertissement}
        <div id="avoir-avertissement" class="information" role="alert">
          <p><strong>{t.avertissementTitre}</strong></p>
          <p>{avertissement}</p>
          <button id="avoir-confirmer" class="bouton" type="button" disabled={envoi} onclick={confirmer}>{envoi ? t.enCours : t.confirmer}</button>
        </div>
      {:else}
        <button id="avoir-emettre" type="submit" disabled={envoi}>{envoi ? t.enCours : t.emettre}</button>
      {/if}
    </form>
  {:else if !erreur}
    <p class="note">{t.chargement}</p>
  {/if}
  {#if erreur}<p id="avoir-erreur" class="erreur" role="alert">{erreur}</p>{/if}
  {#if facture}<p><a id="retour-facture" class="lien-secondaire" href={`/app/factures/fiche/?id=${encodeURIComponent(facture)}`}>{t.retour}</a></p>{/if}
</section>
