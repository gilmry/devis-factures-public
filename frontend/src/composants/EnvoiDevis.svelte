<script lang="ts">
  // Story 4.7 — envoyer un devis depuis sa fiche, depuis la version montrée : un brouillon complet
  // passe à « envoyé » et la fiche montre ce que le service rend (référence, contenu figé, montants
  // scellés) ; un brouillon incomplet est refusé et **chaque manque est listé**, tel que le service
  // le nomme ; modifié ailleurs ou déjà envoyé : rien n'est envoyé, l'écran le dit. Pour un devis
  // envoyé : sa référence, sa date d'envoi, « expiré » quand le service le déduit. L'écran ne
  // calcule rien. Aucun courriel n'est déposé. Écrit à neuf.
  // Stories 4.8 et 4.9 — sur un devis envoyé : noter la réponse du client (pas après expiration),
  // ou l'annuler après confirmation ; un refus du service (état changé entre-temps) est dit.
  // Story 5.5 — sur un devis envoyé, pas expiré : obtenir le lien à transmettre au client.
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue } from '../textes/devis';
  import { envoi as t, suivi as s } from '../textes/envoi';
  import type { components } from '../genere/api';
  import LienDevis from './LienDevis.svelte';
  // Story 5.1 — le document présentable du devis envoyé, quel que soit son état.
  import DocumentDevis from './DocumentDevis.svelte';
  // Story 5.4 — l'envoi par courriel du devis émis, le fichier en pièce jointe.
  import RemiseDevis from './RemiseDevis.svelte';

  type Envoye = components['schemas']['BrouillonVue'];
  type Vue = { id: string; version: number; etat?: string; client?: { id: string } | null; envoi?: { reference?: string | null; emis_le: string; expire: boolean; reponse?: { sens: string; notee_le: string; par_le_lien?: boolean } | null } | null };
  let { vue, envoye, relire }: { vue: Vue; envoye: (v: Envoye) => void; relire: () => void } = $props();
  let manques = $state<string[]>([]);
  let conflit = $state(false);
  let erreur = $state<string | null>(null);
  let enCours = $state(false);

  async function envoyer() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    manques = [];
    try {
      const { data, error, response } = await client.POST('/api/v1/devis/{id}/envoi', { params: { path: { id: vue.id } }, body: { version: vue.version } });
      if (data) envoye(data);
      else if (response.status === 422) manques = (error as { details?: string[] } | undefined)?.details ?? [];
      else if (response.status === 409) conflit = true;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }

  let confirmation = $state(false);
  let refus = $state<string | null>(null);

  async function suivre(appel: () => Promise<{ data?: Envoye; error?: unknown; response: Response }>) {
    if (enCours) return;
    enCours = true;
    erreur = null;
    refus = null;
    try {
      const { data, error, response } = await appel();
      if (data) { confirmation = false; envoye(data); }
      else if (response.status === 409) refus = (error as { message?: string } | undefined)?.message ?? t.conflit;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    enCours = false;
  }
  const noter = (sens: 'accepte' | 'refuse') =>
    suivre(() => client.POST('/api/v1/devis/{id}/reponse', { params: { path: { id: vue.id } }, body: { version: vue.version, sens } }));
  const annuler = () =>
    suivre(() => client.POST('/api/v1/devis/{id}/annulation', { params: { path: { id: vue.id } }, body: { version: vue.version, confirmation: true } }));
</script>

<section id="envoi-devis">
  {#if vue.envoi}
    <dl class="fiche">
      <dt>{t.reference}</dt>
      <dd id="devis-reference">{vue.envoi.reference ?? ''}</dd>
      <dt>{t.emisLe}</dt>
      <dd id="devis-emis-le">{dateLongue(vue.envoi.emis_le)}</dd>
    </dl>
    {#if vue.envoi.expire}<p id="devis-expire" class="information">{t.expire}</p>{/if}
    <p id="devis-fige" class="note">{t.fige}</p>
    <DocumentDevis devis={vue.id} />
    <RemiseDevis devis={vue.id} client={vue.client?.id} />
    {#if vue.envoi.reponse}
      <p id="devis-reponse">{s.reponseNotee(s.sens[vue.envoi.reponse.sens] ?? vue.envoi.reponse.sens, dateLongue(vue.envoi.reponse.notee_le.slice(0, 10)))}</p>
      {#if vue.envoi.reponse.par_le_lien}<p id="reponse-par-le-lien" class="note">{s.parLeLien}</p>{/if}
    {/if}
    {#if vue.etat === 'annule'}<p id="devis-annule" class="information">{s.annule}</p>{/if}
    {#if erreur}<p id="erreur-suivi" class="erreur" role="alert">{erreur}</p>{/if}
    {#if refus}
      <p id="refus-suivi" class="erreur" role="alert">{refus}</p>
      <p><button id="relire-suivi" class="geste" type="button" onclick={() => { refus = null; relire(); }}>{t.relire}</button></p>
    {/if}
    {#if vue.etat === 'envoye'}
      {#if vue.envoi.expire}
        <p class="note">{s.expireSansReponse}</p>
      {:else}
        <p>{s.question}</p>
        <p>
          <button id="noter-accepte" class="bouton" type="button" disabled={enCours} onclick={() => noter('accepte')}>{enCours ? s.enCours : s.accepte}</button>
          <button id="noter-refuse" class="geste" type="button" disabled={enCours} onclick={() => noter('refuse')}>{s.refuse}</button>
        </p>
        <LienDevis devis={vue.id} refuse={(m) => (refus = m)} />
      {/if}
      {#if confirmation}
        <div id="confirmation-annulation" class="information" role="alert">
          <p>{s.annulerExplication}</p>
          <p>
            <button id="confirmer-annulation" class="bouton" type="button" disabled={enCours} onclick={annuler}>{s.confirmer}</button>
            <button id="renoncer-annulation" class="geste" type="button" onclick={() => (confirmation = false)}>{s.renoncer}</button>
          </p>
        </div>
      {:else}
        <p><button id="annuler-devis" class="geste" type="button" onclick={() => (confirmation = true)}>{s.annuler}</button></p>
      {/if}
    {/if}
  {:else}
    {#if erreur}<p id="erreur-envoi" class="erreur" role="alert">{erreur}</p>{/if}
    {#if conflit}
      <p id="conflit-envoi" class="erreur" role="alert">{t.conflit}</p>
      <p><button id="relire-envoi" class="geste" type="button" onclick={() => { conflit = false; relire(); }}>{t.relire}</button></p>
    {:else if manques.length}
      <div id="manques-envoi" class="information" role="alert">
        <p>{t.manquent}</p>
        <ul>{#each manques as m (m)}<li>{m}</li>{/each}</ul>
        <p><a id="completer" class="geste" href={`/app/devis/modifier/?id=${encodeURIComponent(vue.id)}`}>{t.completer}</a></p>
      </div>
    {/if}
    <p class="note">{t.explication}</p>
    <p><button id="envoyer" class="bouton" type="button" disabled={enCours} onclick={envoyer}>{enCours ? t.envoiEnCours : t.envoyer}</button></p>
  {/if}
</section>
