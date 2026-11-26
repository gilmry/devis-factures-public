<script lang="ts">
  // Story 6.6 — les paiements reçus d'une facture émise, sur sa fiche : chacun tel que le service le
  // rend (date, moyen et son libellé du profil, somme mise en forme, note), la somme reçue, le net à
  // payer attendu, l'avertissement de trop-perçu ; « Noter un paiement reçu » ouvre sa page ; un
  // paiement erroné se contre-passe (rien n'est effacé), après confirmation. Story 6.7 : l'état de
  // paiement et le reste dû, tels que le service les déduit. L'écran ne calcule rien.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue } from '../textes/devis';
  import { paiements as t } from '../textes/factures';
  import type { components } from '../genere/api';

  let { facture }: { facture: string } = $props();
  type Vue = components['schemas']['PaiementsVue'];
  let vue = $state<Vue | null>(null);
  let erreur = $state<string | null>(null);
  let aContrePasser = $state<string | null>(null);
  let enCours = $state(false);

  async function lire() {
    try {
      const { data, response } = await client.GET('/api/v1/factures/{id}/paiements', { params: { path: { id: facture } } });
      if (data) vue = data;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(lire);

  async function contrePasser(paiement: string) {
    if (enCours) return;
    enCours = true;
    erreur = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/factures/{id}/contre-passation', {
        params: { path: { id: facture } },
        body: { id: crypto.randomUUID(), paiement },
      });
      if (data) vue = data;
      else if (response.status !== 401) erreur = messageErreur(error, response.status);
    } catch {
      erreur = commun.reseau;
    }
    aContrePasser = null;
    enCours = false;
  }
</script>

{#if vue && vue.emise}
  <section id="paiements" aria-labelledby="titre-paiements">
    <h2 id="titre-paiements" class="titre-lignes">{t.titre}</h2>
    {#if vue.paiements.length === 0}
      <p id="aucun-paiement" class="note">{t.aucun}</p>
    {:else}
      <ol id="liste-paiements" class="liste-lignes lecture">
        {#each vue.paiements as p (p.id)}
          <li class="ligne-lue paiement" data-id={p.id}>
            <span class="designation-lue">{p.contre_passe ? t.contrePassation(dateLongue(p.date)) : dateLongue(p.date)}{' · '}{p.moyen.libelle}</span>
            <span class="detail-fiche somme-paiement">{p.somme.affiche}</span>
            {#if p.note}<span class="detail-fiche texte-saisi">{p.note}</span>{/if}
            {#each p.droits as d, i (i)}
              <span class="detail-fiche droit-encaissement" data-annule={d.annule}>{t.droit(d.libelle, d.montant.affiche)}{#if d.annule}{' · '}{t.droitAnnule}{/if}{#if d.regle_attente}{' · '}{t.regleAttente(d.regle_attente)}{/if}</span>
            {/each}
            {#if p.contre_passe_par_un_autre}
              <span class="detail-fiche note">{t.contrePasse}</span>
            {:else if !p.contre_passe}
              {#if aContrePasser === p.id}
                <span class="information" role="alert">
                  {t.question}
                  <span class="gestes-ligne">
                    <button class="bouton danger confirmer-contre-passation" type="button" disabled={enCours} onclick={() => contrePasser(p.id)}>{enCours ? t.enCours : t.confirmer}</button>
                    <button class="geste" type="button" onclick={() => (aContrePasser = null)}>{t.garder}</button>
                  </span>
                </span>
              {:else}
                <button class="geste contre-passer" type="button" onclick={() => (aContrePasser = p.id)}>{t.contrePasser}</button>
              {/if}
            {/if}
          </li>
        {/each}
      </ol>
    {/if}
    <dl class="fiche">
      {#if vue.etat_paiement}<dt>{t.etat}</dt><dd id="etat-paiement" data-etat={vue.etat_paiement}>{t.etats[vue.etat_paiement] ?? vue.etat_paiement}</dd>{/if}
      <dt>{t.recu}</dt><dd id="paiements-recu">{vue.recu?.affiche ?? ''}</dd>
      <dt>{t.attendu}</dt><dd id="paiements-attendu" class={vue.attendu ? '' : 'note'}>{vue.attendu ? vue.attendu.affiche : t.attenduNonCalcule}</dd>
      {#if vue.reste}<dt>{t.reste}</dt><dd id="paiements-reste">{vue.reste.affiche}</dd>{/if}
    </dl>
    {#if vue.avertissement}<p id="trop-percu" class="information" role="status">{vue.avertissement}</p>{/if}
    {#if erreur}<p id="paiements-erreur" class="erreur" role="alert">{erreur}</p>{/if}
    <p><a id="noter-paiement" class="bouton" href={`/app/factures/paiement/?id=${encodeURIComponent(facture)}`}>{t.noter}</a></p>
  </section>
{:else if erreur}
  <p id="paiements-erreur" class="erreur" role="alert">{erreur}</p>
{/if}
