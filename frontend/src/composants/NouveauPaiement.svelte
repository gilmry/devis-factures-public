<script lang="ts">
  // Story 6.6 — la page « paiement — nouveau » (`/app/factures/paiement/?id=…`) : noter une somme reçue
  // pour une facture émise, avec sa date (aujourd'hui proposé, au fuseau du profil), sa somme (forme
  // d'un prix), son moyen (liste du profil, rendue par le service) et une note. L'identifiant est tiré
  // ici : la demande est rejouable (double appui, réponse perdue). Les refus du service sont montrés
  // tels quels ; l'écran ne contrôle ni ne calcule rien. Noté : retour à la fiche, sur ses paiements.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { nouveauPaiement as t } from '../textes/factures';
  import type { components } from '../genere/api';

  type Vue = components['schemas']['PaiementsVue'];
  let facture = $state('');
  let vue = $state<Vue | null>(null);
  let introuvable = $state(false);
  let erreur = $state<string | null>(null);
  let envoi = $state(false);
  const id = crypto.randomUUID();
  let date = $state('');
  let somme = $state('');
  let moyen = $state('');
  let note = $state('');

  onMount(async () => {
    facture = new URLSearchParams(window.location.search).get('id') ?? '';
    try {
      const { data, response } = await client.GET('/api/v1/factures/{id}/paiements', { params: { path: { id: facture } } });
      if (data) {
        vue = data;
        date = data.aujourd_hui ?? '';
      } else if (response.status === 404) introuvable = true;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  });

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    envoi = true;
    erreur = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/factures/{id}/paiements', {
        params: { path: { id: facture } },
        body: { id, date, somme, moyen, note: note.trim() ? note : null },
      });
      if (data) {
        window.location.assign(`/app/factures/fiche/?id=${encodeURIComponent(facture)}#paiements`);
        return;
      }
      if (response.status === 404) introuvable = true;
      else if (response.status !== 401) erreur = messageErreur(error, response.status);
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="nouveau-paiement" data-etat={introuvable ? 'introuvable' : vue ? (vue.emise ? 'formulaire' : 'brouillon') : erreur ? 'erreur' : 'chargement'}>
  {#if introuvable}
    <p id="introuvable" class="information" role="alert">{t.introuvable}</p>
  {:else if vue && !vue.emise}
    <p id="paiement-brouillon" class="information" role="alert">{t.brouillon}</p>
  {:else if vue && vue.moyens.length === 0}
    <p id="aucun-moyen" class="information" role="alert">{t.aucunMoyen}</p>
  {:else if vue}
    <form class="formulaire" onsubmit={enregistrer} novalidate>
      <label for="paiement-date">{t.date}</label>
      <input id="paiement-date" type="date" bind:value={date} max={vue.aujourd_hui ?? undefined} required />
      <label for="paiement-somme">{t.somme}</label>
      <input id="paiement-somme" bind:value={somme} inputmode="decimal" autocomplete="off" required />
      <p class="note">{t.sommeAide}</p>
      <label for="paiement-moyen">{t.moyen}</label>
      <select id="paiement-moyen" bind:value={moyen} required>
        <option value="">{t.choisir}</option>
        {#each vue.moyens as m (m.cle)}<option value={m.cle}>{m.libelle}</option>{/each}
      </select>
      <label for="paiement-note">{t.note}</label>
      <textarea id="paiement-note" bind:value={note} maxlength="300" rows="2"></textarea>
      <p class="note">{t.rappel}</p>
      <button id="paiement-enregistrer" type="submit" disabled={envoi}>{envoi ? t.enCours : t.enregistrer}</button>
    </form>
  {:else if !erreur}
    <p class="note">{t.chargement}</p>
  {/if}
  {#if erreur}<p id="paiement-erreur" class="erreur" role="alert">{erreur}</p>{/if}
  {#if facture}<p><a id="retour-facture" class="lien-secondaire" href={`/app/factures/fiche/?id=${encodeURIComponent(facture)}`}>{t.retour}</a></p>{/if}
</section>
