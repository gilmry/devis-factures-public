<script lang="ts">
  // Story 5.7 — le client ouvre sa facture (ou un avoir) par le lien reçu, sans compte, et en
  // télécharge le fichier. Le jeton est lu après le `#` de l'adresse (jamais envoyé au serveur avec la
  // page) et envoyé dans le corps des demandes. Le document est montré tel que son fichier l'imprime :
  // tous les textes viennent du service, déjà mis en forme (l'écran ne calcule rien) ; la mention de
  // non-certification du pays, quand il y en a une, est dite en premier. Une facture corrigée depuis :
  // l'écran dit combien d'avoirs existent, sans les montrer. Un lien inconnu, incomplet, retiré,
  // remplacé ou périmé : la même phrase. Rien ne se modifie ici. Écrit à neuf.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue } from '../textes/devis';
  import { documentParLien as t } from '../textes/lien';
  import type { components } from '../genere/api';

  let { marque }: { marque: string } = $props();
  type Vue = components['schemas']['DocumentParLienVue'];
  let vue = $state<Vue | null>(null);
  let introuvable = $state(false);
  let sansLien = $state(false);
  let erreur = $state<string | null>(null);
  let jeton = $state('');
  let enCours = $state(false);
  let pret = $state<string | null>(null);
  let refus = $state<string | null>(null);

  const lu = () => window.location.hash.slice(1 + marque.length);

  async function charger() {
    vue = null;
    introuvable = false;
    sansLien = false;
    erreur = null;
    pret = null;
    refus = null;
    if (!window.location.hash.slice(1).startsWith(marque)) return;
    jeton = lu();
    if (!jeton) {
      sansLien = true;
      return;
    }
    try {
      const { data, response } = await client.POST('/api/v1/public/document/consulter', { body: { jeton } });
      if (lu() !== jeton) return;
      if (data) vue = data;
      else if (response.status === 404 || response.status === 400) introuvable = true;
      else erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    charger();
    window.addEventListener('hashchange', charger);
    return () => window.removeEventListener('hashchange', charger);
  });

  /** Le nom donné par le service (`Content-Disposition`), sinon un nom générique. */
  function nomDuFichier(r: Response): string {
    const m = /filename="([A-Za-z0-9._-]+)"/.exec(r.headers.get('content-disposition') ?? '');
    return m ? m[1] : 'document.pdf';
  }

  /** Remet le fichier au navigateur, qui l'enregistre sous son nom ; rien n'est gardé ensuite. */
  function remettre(f: File) {
    const url = URL.createObjectURL(f);
    const a = Object.assign(window.document.createElement('a'), { href: url, download: f.name });
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 30_000);
  }

  async function telecharger() {
    if (enCours) return;
    enCours = true;
    pret = null;
    refus = null;
    try {
      const { data, response } = await client.POST('/api/v1/public/document/fichier', { body: { jeton }, parseAs: 'blob' });
      if (data && response.ok) {
        const f = new File([data], nomDuFichier(response), { type: 'application/pdf' });
        remettre(f);
        pret = f.name;
      } else if (response.status === 429) refus = t.trop;
      else if (response.status === 422) refus = t.tropLourd;
      else if (response.status === 404 || response.status === 400) {
        vue = null;
        introuvable = true;
      } else refus = commun.indisponible;
    } catch {
      refus = commun.reseau;
    }
    enCours = false;
  }
</script>

<section id="document-par-lien" data-etat={erreur ? 'erreur' : sansLien ? 'sans_lien' : introuvable ? 'introuvable' : vue ? 'document' : 'chargement'} data-type={vue?.type_document}>
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if sansLien}
    <p id="sans-lien" class="information" role="alert">{t.sansLien}</p>
  {:else if introuvable}
    <p id="introuvable" class="information" role="alert">{t.introuvable}</p>
  {:else if vue}
    {#if vue.mention_non_certification}<p id="document-mention-dispositif" class="information texte-saisi" role="note">{vue.mention_non_certification}</p>{/if}
    <h2 id="document-titre" class="titre-lignes texte-saisi">{vue.titre}</h2>
    {#if vue.entreprise}<p id="document-entreprise" class="texte-saisi">{t.de(vue.entreprise)}</p>{/if}
    {#if vue.emetteur.length}
      <dl id="document-emetteur" class="fiche">
        {#each vue.emetteur as l, i (i)}<dt class="texte-saisi">{l.libelle}</dt><dd class="texte-saisi">{l.valeur}</dd>{/each}
      </dl>
    {/if}
    <dl class="fiche">
      <dt>{t.reference}</dt>
      <dd id="document-reference">{vue.reference ?? ''}</dd>
      <dt>{t.emisLe}</dt>
      <dd id="document-emis-le">{vue.emis_le ?? ''}</dd>
      {#if vue.origine}
        <dt>{t.corrige}</dt>
        <dd id="document-origine" class="texte-saisi">{t.corrigeDu(vue.origine.reference ?? '', vue.origine.emise_le ?? '')}</dd>
        {#if vue.origine.motif}<dt>{t.motif}</dt><dd id="document-motif" class="texte-saisi">{vue.origine.motif}</dd>{/if}
      {/if}
      {#if vue.client}<dt>{t.pour}</dt><dd id="document-client" class="texte-saisi">{vue.client}</dd>{/if}
      {#each vue.client_identite as l, i (i)}<dt class="texte-saisi">{l.libelle}</dt><dd class="texte-saisi">{l.valeur}</dd>{/each}
    </dl>
    {#if vue.avoirs > 0}<p id="document-avoirs" class="information" role="status">{t.avoirs(vue.avoirs)}</p>{/if}
    <h2 class="titre-lignes">{t.lignes}</h2>
    <ol id="document-lignes" class="liste-lignes lecture">
      {#each vue.lignes as l, i (i)}
        <li class="ligne-lue">
          <span class="designation-lue texte-saisi">{l.designation}</span>
          <span class="detail-fiche quantite-lue texte-saisi">{l.quantite}</span>
          {#if l.prix_unitaire}<span class="detail-fiche prix-lu">{t.prix} : {l.prix_unitaire}</span>{/if}
          {#if l.remise}<span class="detail-fiche remise-lue">{t.remise} : {l.remise}</span>{/if}
          {#if l.net}<span class="detail-fiche net-lu">{t.net} : {l.net}</span>{/if}
        </li>
      {/each}
    </ol>
    {#if vue.totaux.length}
      <section id="document-montants" class="montants" aria-labelledby="titre-montants-document">
        <h2 id="titre-montants-document" class="titre-lignes">{t.montants}</h2>
        <dl class="fiche">
          {#each vue.totaux as x, i (i)}
            <dt class="texte-saisi">{x.libelle}</dt>
            <dd class={x.fort ? 'total-fort' : ''}>{x.montant}</dd>
          {/each}
        </dl>
      </section>
    {/if}
    {#if vue.mentions.length}
      <h2 class="titre-lignes">{t.mentions}</h2>
      <ul id="document-mentions" class="liste-lignes lecture">{#each vue.mentions as m, i (i)}<li class="texte-saisi">{m}</li>{/each}</ul>
    {/if}
    {#if vue.notes}<h2 class="titre-lignes">{t.notes}</h2><p id="document-notes" class="texte-saisi">{vue.notes}</p>{/if}
    {#if vue.conditions}<h2 class="titre-lignes">{t.conditions}</h2><p id="document-conditions" class="texte-saisi">{vue.conditions}</p>{/if}
    <p><button id="telecharger-document" class="bouton" type="button" disabled={enCours} onclick={telecharger}>{enCours ? t.enCours : t.telecharger}</button></p>
    {#if pret}<p id="document-pret" class="information" role="status">{t.pret(pret)}</p>{/if}
    {#if refus}<p id="document-refus" class="erreur" role="alert">{refus}</p>{/if}
    <p id="document-valable" class="note">{t.valableJusquAu(dateLongue(vue.valable_jusqu_au))}</p>
  {:else}
    <p class="note">{t.chargement}</p>
  {/if}
</section>

<style>
  .total-fort { font-weight: 700; }
</style>
