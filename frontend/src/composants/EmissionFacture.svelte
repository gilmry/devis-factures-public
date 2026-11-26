<script lang="ts">
  // Story 6.3 — émettre une facture depuis sa fiche, depuis la version montrée. D'abord le service
  // montre l'avertissement que le profil exige (6.10 ; texte du profil, jamais de l'écran) et en
  // garde la trace ; puis, confirmée, la facture est émise : référence attribuée par le service,
  // montants recalculés à la date d'émission, contenu figé. Un brouillon incomplet, une interdiction
  // du profil : rien n'est émis, chaque cause listée telle que le service la nomme. Une facture
  // émise : sa référence, sa date, et « marquer envoyée » une fois remise. L'écran ne calcule rien.
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue } from '../textes/devis';
  import { emission as t } from '../textes/factures';
  import type { components } from '../genere/api';

  type Facture = components['schemas']['FactureVue'];
  // Ce que l'îlot lit de la fiche : son identifiant, sa version, son état et son émission.
  type Lue = { id: string; version: number; etat: string; emission?: { reference?: string | null; emis_le: string } | null };
  let { vue, emise }: { vue: Lue; emise: (v: Facture) => void } = $props();
  let avertissement = $state<string | null>(null);
  let aConfirmer = $state(false);
  let causes = $state<string[]>([]);
  let conflit = $state<string | null>(null);
  let erreur = $state<string | null>(null);
  let enCours = $state(false);

  async function demander() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    causes = [];
    conflit = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/factures/{id}/avertissement', { params: { path: { id: vue.id } } });
      if (data) { avertissement = data.avertissement ?? null; aConfirmer = true; }
      else if (response.status === 409) conflit = (error as { message?: string } | undefined)?.message ?? t.conflit;
      else if (response.status === 400) causes = (error as { details?: string[] } | undefined)?.details ?? [];
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  async function confirmer() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    causes = [];
    try {
      const { data, error, response } = await client.POST('/api/v1/factures/{id}/emission', { params: { path: { id: vue.id } }, body: { version: vue.version } });
      if (data) { aConfirmer = false; emise(data); }
      else if (response.status === 422) { aConfirmer = false; causes = (error as { details?: string[] } | undefined)?.details ?? []; }
      else if (response.status === 409) { aConfirmer = false; conflit = (error as { message?: string } | undefined)?.message ?? t.conflit; }
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  async function marquer() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    conflit = null;
    try {
      const { data, error, response } = await client.POST('/api/v1/factures/{id}/envoi', { params: { path: { id: vue.id } }, body: { version: vue.version } });
      if (data) emise(data);
      else if (response.status === 409) conflit = (error as { message?: string } | undefined)?.message ?? t.conflit;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }
</script>

<section id="emission-facture">
  {#if vue.emission}
    <dl class="fiche">
      <dt>{t.reference}</dt>
      <dd id="facture-reference">{vue.emission.reference ?? ''}</dd>
      <dt>{t.emiseLe}</dt>
      <dd id="facture-emise-le">{dateLongue(vue.emission.emis_le)}</dd>
    </dl>
    <p id="facture-figee" class="note">{t.figee}</p>
    {#if vue.etat === 'emise'}
      <button id="marquer-envoyee" class="bouton" type="button" disabled={enCours} onclick={marquer}>{enCours ? t.enCours : t.marquer}</button>
    {:else if vue.etat === 'envoyee'}
      <p id="facture-envoyee" class="information">{t.envoyee}</p>
    {/if}
  {:else if vue.etat === 'brouillon'}
    <p class="note">{t.explication}</p>
    {#if aConfirmer}
      {#if avertissement}<p id="avertissement-emission" class="information" role="alert">{avertissement}</p>{/if}
      <p class="gestes-ligne">
        <button id="confirmer-emission" class="bouton" type="button" disabled={enCours} onclick={confirmer}>{enCours ? t.enCours : t.confirmer}</button>
        <button id="renoncer-emission" class="geste" type="button" disabled={enCours} onclick={() => (aConfirmer = false)}>{t.renoncer}</button>
      </p>
    {:else}
      <button id="emettre" class="bouton" type="button" disabled={enCours} onclick={demander}>{enCours ? t.enCours : t.emettre}</button>
    {/if}
  {/if}
  {#if causes.length}
    <div id="emission-refusee" role="alert">
      <p>{t.refusee}</p>
      <ul>{#each causes as c (c)}<li class="cause">{c}</li>{/each}</ul>
    </div>
  {/if}
  {#if conflit}<p id="emission-conflit" class="erreur" role="alert">{conflit}</p>{/if}
  {#if erreur}<p class="erreur" role="alert">{erreur}</p>{/if}
</section>
