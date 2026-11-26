<script lang="ts">
  // Story 5.7 — sur une facture émise : le lien de consultation à transmettre au client, pour la
  // facture et pour chacun de ses avoirs. Un nouveau lien est tiré à chaque demande, le précédent ne
  // s'ouvre plus ; le lien n'est montré qu'au moment où il est tiré (le service ne garde pas de quoi
  // le redonner) : l'écran dit seulement s'il y en a un en cours, et jusqu'à quel jour. « Retirer le
  // lien » le fait cesser à l'instant. Écrit à neuf.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue } from '../textes/devis';
  import { consultation as t } from '../textes/lien';

  let { facture }: { facture: string } = $props();
  type Ligne = { avoir: string | null; libelle: string; valable: string | null; perime: boolean };
  let lignes = $state<Ligne[] | null>(null);
  let erreur = $state<string | null>(null);
  // Le lien qui vient d'être tiré : montré une fois, pour le document dit.
  let tire = $state<{ avoir: string | null; lien: string; valable: string } | null>(null);
  let retire = $state<string | null | undefined>(undefined);
  let copie = $state(false);
  let enCours = $state(false);

  async function lire() {
    try {
      const [avoirs, liens] = await Promise.all([
        client.GET('/api/v1/factures/{id}/avoirs', { params: { path: { id: facture } } }),
        client.GET('/api/v1/factures/{id}/liens', { params: { path: { id: facture } } }),
      ]);
      if (!avoirs.data || !liens.data) {
        if (avoirs.response.status !== 401 && liens.response.status !== 401) erreur = commun.indisponible;
        return;
      }
      const duLien = (avoir: string | null) => liens.data.liens.find((l) => (l.avoir ?? null) === avoir);
      const ligne = (avoir: string | null, libelle: string): Ligne => {
        const l = duLien(avoir);
        return { avoir, libelle, valable: l ? l.valable_jusqu_au : null, perime: l ? l.perime : false };
      };
      lignes = [ligne(null, t.laFacture), ...avoirs.data.avoirs.map((a) => ligne(a.id, t.lAvoir(a.reference ?? '')))];
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(lire);

  async function obtenir(avoir: string | null) {
    if (enCours) return;
    enCours = true;
    erreur = null;
    copie = false;
    retire = undefined;
    try {
      const { data, response } = await client.POST('/api/v1/factures/{id}/lien', { params: { path: { id: facture } }, body: { avoir } });
      if (data) {
        tire = { avoir, lien: new URL(data.lien, window.location.origin).href, valable: data.valable_jusqu_au };
        await lire();
      } else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  async function retirer(avoir: string | null) {
    if (enCours) return;
    enCours = true;
    erreur = null;
    try {
      const { response } = await client.DELETE('/api/v1/factures/{id}/lien', { params: { path: { id: facture }, query: avoir ? { avoir } : {} } });
      if (response.status === 204) {
        if (tire && tire.avoir === avoir) tire = null;
        retire = avoir;
        await lire();
      } else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  async function copier() {
    if (!tire) return;
    try {
      await navigator.clipboard.writeText(tire.lien);
      copie = true;
    } catch {
      copie = false;
    }
  }
</script>

<section id="lien-facture" aria-labelledby="titre-lien-facture">
  <h2 id="titre-lien-facture" class="titre-lignes">{t.titre}</h2>
  <p class="note">{t.explication}</p>
  {#if erreur}<p id="erreur-lien-facture" class="erreur" role="alert">{erreur}</p>{/if}
  {#if lignes}
    <ul id="liens-consultation" class="liste-lignes lecture">
      {#each lignes as l, i (l.avoir ?? '')}
        <li class="ligne-lue lien-consultation" data-document={l.avoir ? 'avoir' : 'facture'}>
          <span class="designation-lue">{l.libelle}</span>
          <span class="detail-fiche etat-lien" class:note={!l.valable}>{l.valable ? (l.perime ? t.perime(dateLongue(l.valable)) : t.enCoursJusquAu(dateLongue(l.valable))) : t.aucun}</span>
          {#if tire && tire.avoir === l.avoir}
            <label for={`lien-document-${i}`}>{t.libelle}</label>
            <input id={`lien-document-${i}`} class="lien-document" type="text" readonly value={tire.lien} />
            <span class="gestes-ligne">
              <button class="geste copier-lien-document" type="button" onclick={copier}>{t.copier}</button>
              {#if copie}<span class="lien-document-copie" role="status">{t.copie}</span>{/if}
            </span>
            <span class="note">{t.remplace(dateLongue(tire.valable))}</span>
          {/if}
          {#if retire === l.avoir && !l.valable}<span class="information lien-retire" role="status">{t.retire}</span>{/if}
          <span class="gestes-ligne">
            <button class="geste obtenir-lien-document" type="button" disabled={enCours} onclick={() => obtenir(l.avoir)}>{enCours ? t.enCours : l.valable ? t.redemander : t.obtenir}</button>
            {#if l.valable}<button class="geste retirer-lien-document" type="button" disabled={enCours} onclick={() => retirer(l.avoir)}>{t.retirer}</button>{/if}
          </span>
        </li>
      {/each}
    </ul>
  {/if}
</section>
