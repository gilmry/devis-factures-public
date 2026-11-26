<script lang="ts">
  // Story 5.5 — le client ouvre son devis par le lien reçu, sans compte. Le jeton est lu après le `#`
  // de l'adresse (jamais envoyé au serveur avec la page) et gardé dans la barre d'adresse : la page
  // se rouvre telle quelle. Tant que le lien vaut, le devis tel que l'entreprise l'a envoyé (rien
  // n'y est calculé ni mis en forme par l'écran : le texte `affiche` du service) ; sinon son état
  // seul. Un lien inconnu, incomplet ou remplacé : la même phrase. Rien ne se modifie ici. Écrit à neuf.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue, montants as tc } from '../textes/devis';
  import { page as t, reponse as tr } from '../textes/lien';
  import RepondreParLien from './RepondreParLien.svelte';
  import type { components } from '../genere/api';

  type Vue = components['schemas']['DevisParLienVue'];
  let vue = $state<Vue | null>(null);
  let introuvable = $state(false);
  let sansLien = $state(false);
  let erreur = $state<string | null>(null);
  // Story 5.6 : le jeton lu, pour répondre ; la réponse que le client vient de donner.
  let jeton = $state('');
  let merci = $state<string | null>(null);

  // Lit le devis du jeton de la barre d'adresse. Rejouée quand seul le `#` change (un autre lien
  // collé dans le même onglet ne recharge pas la page) : rien de l'ancien devis ne reste affiché.
  async function charger() {
    vue = null;
    introuvable = false;
    sansLien = false;
    erreur = null;
    jeton = window.location.hash.slice(1);
    merci = null;
    if (!jeton) {
      sansLien = true;
      return;
    }
    try {
      const { data, response } = await client.POST('/api/v1/public/devis/consulter', { body: { jeton } });
      if (window.location.hash.slice(1) !== jeton) return;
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

  const quantite = (q: string) => q.replace('.', ',');
</script>

<section id="devis-par-lien" data-etat={erreur ? 'erreur' : sansLien ? 'sans_lien' : introuvable ? 'introuvable' : vue ? vue.etat : 'chargement'}>
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if sansLien}
    <p id="sans-lien" class="information" role="alert">{t.sansLien}</p>
  {:else if introuvable}
    <p id="introuvable" class="information" role="alert">{t.introuvable}</p>
  {:else if vue}
    {#if vue.entreprise}<p id="lien-entreprise" class="texte-saisi">{t.de(vue.entreprise)}</p>{/if}
    <dl class="fiche">
      <dt>{t.reference}</dt>
      <dd id="lien-reference">{vue.reference ?? ''}</dd>
      <dt>{t.emisLe}</dt>
      <dd id="lien-emis-le">{dateLongue(vue.emis_le)}</dd>
    </dl>
    {#if merci}
      <p id="reponse-merci" class="information" role="status">{merci}</p>
    {:else if !vue.peut_repondre}
      <p id="lien-etat" class="information" role="status">{t.etats[vue.etat] ?? vue.etat}</p>
    {/if}
    {#if vue.contenu}
      <dl class="fiche">
        {#if vue.contenu.client}<dt>{t.pour}</dt><dd id="lien-client" class="texte-saisi">{vue.contenu.client}</dd>{/if}
        <dt>{t.validite}</dt>
        <dd id="lien-validite" class={vue.contenu.validite ? '' : 'note'}>{vue.contenu.validite ? dateLongue(vue.contenu.validite) : t.sansValidite}</dd>
      </dl>
      <h2 class="titre-lignes">{t.lignes}</h2>
      <ol id="lien-lignes" class="liste-lignes lecture">
        {#each vue.contenu.lignes as l, i (i)}
          <li class="ligne-lue">
            <span class="designation-lue texte-saisi">{l.designation}</span>
            <span class="detail-fiche quantite-lue">{quantite(l.quantite)}{#if l.unite}{' '}{l.unite}{/if}</span>
            {#if l.prix_unitaire}<span class="detail-fiche prix-lu">{t.prix} : {l.prix_unitaire.affiche}</span>{/if}
            {#if l.remise}<span class="detail-fiche remise-lue">{t.remise} : {l.remise.affiche}</span>{/if}
            {#if l.net}<span class="detail-fiche net-lu">{t.net} : {l.net.affiche}</span>{/if}
          </li>
        {/each}
      </ol>
      {#if vue.contenu.montants}
        <section id="lien-montants" class="montants" aria-labelledby="titre-montants-lien">
          <h2 id="titre-montants-lien" class="titre-lignes">{t.montants}</h2>
          <dl class="fiche">
            <dt>{tc.totalHorsTaxe}</dt><dd id="lien-total-hors-taxe">{vue.contenu.montants.total_hors_taxe.affiche}</dd>
            {#each vue.contenu.montants.taxes as x (x.traitement)}
              <dt class="libelle-taxe">{x.taux ? tc.taxeAuTaux(x.libelle, x.taux) : x.libelle}</dt>
              <dd class="montant-taxe">{x.taxe ? x.taxe.affiche : tc.nonCalcule}</dd>
            {/each}
            {#if vue.contenu.montants.taxes.length}
              <dt>{tc.totalToutesTaxes}</dt><dd id="lien-total-toutes-taxes">{vue.contenu.montants.total_toutes_taxes ? vue.contenu.montants.total_toutes_taxes.affiche : tc.nonCalcule}</dd>
            {/if}
            {#each vue.contenu.montants.ajoutes_au_du as x (x.id)}
              <dt class="libelle-prelevement">{x.libelle}</dt><dd class="montant-prelevement">{x.montant.affiche}</dd>
            {/each}
            {#if vue.contenu.montants.ajoutes_au_du.length}
              <dt>{tc.totalDu}</dt><dd id="lien-total-du">{vue.contenu.montants.total_du ? vue.contenu.montants.total_du.affiche : tc.nonCalcule}</dd>
            {/if}
            {#each vue.contenu.montants.retenues as x (x.id)}
              <dt class="libelle-retenue">{x.libelle}</dt><dd class="montant-retenue">{x.montant.affiche}</dd>
            {/each}
            {#if vue.contenu.montants.net_a_payer}
              <dt>{tc.netAPayer}</dt><dd id="lien-net-a-payer">{vue.contenu.montants.net_a_payer.affiche}</dd>
            {/if}
          </dl>
        </section>
      {/if}
      {#if vue.contenu.notes}<h2 class="titre-lignes">{t.notes}</h2><p id="lien-notes" class="texte-saisi">{vue.contenu.notes}</p>{/if}
      {#if vue.contenu.conditions}<h2 class="titre-lignes">{t.conditions}</h2><p id="lien-conditions" class="texte-saisi">{vue.contenu.conditions}</p>{/if}
    {/if}
    {#if vue.peut_repondre}
      <RepondreParLien
        {jeton}
        repondu={(v) => {
          vue = v;
          merci = tr.merci[v.etat] ?? null;
        }}
        relire={charger}
        introuvable={() => {
          vue = null;
          introuvable = true;
        }}
      />
    {/if}
  {:else}
    <p class="note">{t.chargement}</p>
  {/if}
</section>
