<script lang="ts">
  // Story 5.4 — envoyer le devis émis par courriel depuis le service, le fichier en pièce jointe (sans
  // lien), et voir si l'envoi a été fait, et quand. Un client sans adresse : l'écran invite à la
  // renseigner sur sa fiche, rien ne part ; un refus du service (brouillon, document trop lourd,
  // envois de l'heure épuisés) est dit tel quel. Écrit à neuf. Story 6.11 : la même remise pour une
  // facture émise (`facture` au lieu de `devis`).
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { jourDe } from '../textes/devis';
  import { remise as tr, remiseFacture } from '../textes/document';

  type Remise = { envoye_a: string; demandee_le: string; etat: string; faite_le?: string | null; raison?: string | null };
  let { devis = '', facture = '', client: fiche }: { devis?: string; facture?: string; client?: string | null } = $props();
  const t = $derived(facture ? { ...tr, ...remiseFacture } : tr);
  let remises = $state<Remise[]>([]);
  let erreur = $state<string | null>(null);
  let sansAdresse = $state(false);
  let demande = $state(false);
  let enCours = $state(false);

  async function lire() {
    try {
      const { data } = facture
        ? await client.GET('/api/v1/factures/{id}/remises', { params: { path: { id: facture } } })
        : await client.GET('/api/v1/devis/{id}/remises', { params: { path: { id: devis } } });
      if (data) remises = data.remises;
    } catch {
      erreur = commun.reseau;
    }
  }

  async function envoyer() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    sansAdresse = false;
    demande = false;
    try {
      const { error, response } = facture
        ? await client.POST('/api/v1/factures/{id}/remise', { params: { path: { id: facture } } })
        : await client.POST('/api/v1/devis/{id}/remise', { params: { path: { id: devis } } });
      const message = (error as { message?: string; code?: string } | undefined) ?? {};
      if (response.status === 202) demande = true;
      else if (response.status === 422) {
        erreur = message.message ?? commun.indisponible;
        sansAdresse = message.code === 'client_sans_adresse' || message.code === 'adresse_invalide';
      } else if (response.status === 409) erreur = message.message ?? commun.indisponible;
      else if (response.status === 429) erreur = t.tropDEnvois;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    await lire();
    enCours = false;
  }

  onMount(lire);
</script>

<section id="remise-devis" aria-labelledby="titre-remise">
  <h2 id="titre-remise" class="titre-lignes">{t.titre}</h2>
  <p class="note">{t.explication}</p>
  {#if erreur}<p id="erreur-remise" class="erreur" role="alert">{erreur}</p>{/if}
  {#if sansAdresse && fiche}<p><a id="renseigner-adresse" href={`/app/clients/fiche/?id=${encodeURIComponent(fiche)}`}>{t.ficheClient}</a></p>{/if}
  {#if demande}<p id="remise-demandee" role="status">{t.demande}</p>{/if}
  <p class="gestes-ligne">
    <button id="envoyer-courriel" class="bouton" type="button" disabled={enCours} onclick={envoyer}>{enCours ? t.enCours : t.envoyer}</button>
    <button id="relire-remises" class="geste" type="button" disabled={enCours} onclick={lire}>{t.relire}</button>
  </p>
  {#if remises.length === 0}
    <p id="aucune-remise" class="note">{t.aucune}</p>
  {:else}
    <ul id="remises" class="liste-lignes lecture">
      {#each remises as r, i (i)}
        <li class="ligne-lue remise" data-etat={r.etat}>
          <span>{t.ligne(r.envoye_a, t.etats[r.etat] ?? r.etat)}</span>
          {#if r.faite_le}<span class="detail-fiche remise-faite-le">{t.le(jourDe(r.faite_le))}</span>{/if}
          {#if r.raison}<span class="detail-fiche remise-raison">{t.raisons[r.raison] ?? r.raison}</span>{/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>
