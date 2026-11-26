<script lang="ts">
  // Une facture (story 6.2), lue par son identifiant (`?id=`) : son état, son client tel que sa fiche
  // est aujourd'hui (ou « à rattacher »), ses lignes, ses montants **tels que le service les rend**
  // (indicatifs pour un brouillon : recalculés à l'émission), son échéance (passée : l'écran le dit),
  // ses notes et ses conditions. Brouillon : le modifier, y ajouter une prestation habituelle, le
  // supprimer après confirmation depuis la version montrée. Même lecture que la fiche du devis ;
  // l'écran ne calcule ni ne met en forme aucun montant (NF-15). Écrit à neuf. Story 6.3 : l'émettre
  // (avertissement d'abord), puis la lire figée, sa référence et sa date ; la marquer envoyée. Story 6.6 :
  // ses paiements reçus (`PaiementsFacture`), sous la fiche. Story 6.5 : ses avoirs (`AvoirsFacture`),
  // en dernier (les blocs existants ne bougent pas). Story 5.7 : le lien de consultation à transmettre au
  // client (`LienFacture`), après eux.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { dateLongue, etats, montants as tc } from '../textes/devis';
  import { acompte as ta, champs, etatsDeLaFacture, fiche as t, suppression as ts } from '../textes/factures';
  import AjouterPrestation from './AjouterPrestation.svelte';
  import EmissionFacture from './EmissionFacture.svelte';
  import PaiementsFacture from './PaiementsFacture.svelte';
  import AvoirsFacture from './AvoirsFacture.svelte';
  import DocumentDevis from './DocumentDevis.svelte';
  import RemiseDevis from './RemiseDevis.svelte';
  import LienFacture from './LienFacture.svelte';

  type Affiche = { affiche: string };
  type Prelevement = { id: string; libelle: string; montant: Affiche };
  type Montants = {
    lignes: Affiche[];
    total_hors_taxe: Affiche;
    taxes: { traitement: string; libelle: string; taux?: string | null; taxe?: Affiche | null }[];
    total_toutes_taxes?: Affiche | null;
    ajoutes_au_du: Prelevement[];
    total_du?: Affiche | null;
    retenues: Prelevement[];
    net_a_payer?: Affiche | null;
  };
  type Vue = {
    id: string;
    version: number;
    etat: string;
    a_rattacher: boolean;
    client?: { id: string; nom: string } | null;
    lignes: { designation: string; quantite: string; unite?: string | null; prix_unitaire?: Affiche | null; remise?: Affiche | null }[];
    echeance?: string | null;
    echeance_passee: boolean;
    notes?: string | null;
    conditions?: string | null;
    montants?: Montants | null;
    manquants: string[];
    exclusions: { prelevement: string; sorte: string; motif: string }[];
    indicatif: boolean;
    // Story 6.3 : le document émis (référence, date) ; absent pour un brouillon.
    emission?: { document_id: string; reference?: string | null; emis_le: string } | null;
    // Story 6.9 : le type gardé par le service, la trace du devis, les autres factures du même devis,
    // et l'avertissement d'une facture finale après des acomptes émis (rien n'est déduit par calcul).
    type_document?: string;
    devis_origine?: string | null;
    acomptes?: Liee[];
    finale?: Liee | null;
    avertissement_acomptes?: string | null;
  };
  type Liee = { id: string; etat: string; reference?: string | null };
  let vue = $state<Vue | null>(null);
  let paysChoisi = $state(false);
  let offertes = $state<{ prelevement: string; libelle: string }[]>([]);
  const libelleDe = (p: string) => offertes.find((o) => o.prelevement === p)?.libelle ?? p;
  let introuvable = $state(false);
  let erreur = $state<string | null>(null);
  let confirmer = $state(false);
  let conflit = $state(false);
  let envoi = $state(false);

  async function lire() {
    const id = new URLSearchParams(window.location.search).get('id') ?? '';
    try {
      const [lu, regle] = await Promise.all([client.GET('/api/v1/factures/{id}', { params: { path: { id } } }), client.GET('/api/v1/entreprise/regle-des-lignes')]);
      const { data, response } = lu;
      paysChoisi = regle.data?.pays_choisi ?? false;
      offertes = regle.data?.exclusions ?? [];
      if (data) vue = data;
      else if (response.status === 404) introuvable = true;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    lire();
    const effacer = () => (vue = null);
    const relire = (e: PageTransitionEvent) => e.persisted && lire();
    window.addEventListener('pagehide', effacer);
    window.addEventListener('pageshow', relire);
    return () => {
      window.removeEventListener('pagehide', effacer);
      window.removeEventListener('pageshow', relire);
    };
  });

  const quantite = (q: string) => q.replace('.', ',');

  async function supprimer() {
    if (!vue || envoi) return;
    envoi = true;
    try {
      const { response } = await client.DELETE('/api/v1/factures/{id}', { params: { path: { id: vue.id } }, body: { version: vue.version } });
      if (response.status === 204 || response.status === 404) {
        window.location.replace('/app/factures/');
        return;
      }
      if (response.status === 409) conflit = true;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    confirmer = false;
    envoi = false;
  }

  async function relire() {
    conflit = false;
    await lire();
  }
</script>

<section id="fiche-facture" data-etat={erreur ? 'erreur' : introuvable ? 'introuvable' : vue ? 'fiche' : 'chargement'}>
  {#if erreur}
    <p id="erreur" class="erreur" role="alert">{erreur}</p>
  {:else if introuvable}
    <p id="introuvable" class="information" role="alert">{t.introuvable}</p>
  {:else if vue}
    <dl class="fiche">
      <dt>{t.etat}</dt>
      <dd id="facture-etat">{etatsDeLaFacture[vue.etat] ?? vue.etat}{#if vue.a_rattacher}{' · '}<span class="a-rattacher">{etats.aRattacher}</span>{/if}</dd>
      {#if vue.type_document === 'facture_acompte'}
        <dt>{ta.type}</dt>
        <dd id="facture-type">{ta.nom}</dd>
        {#if vue.devis_origine}
          <dt>{ta.devis}</dt>
          <dd id="acompte-devis"><a href={`/app/devis/fiche/?id=${encodeURIComponent(vue.devis_origine)}`}>{ta.voirDevis}</a></dd>
        {/if}
      {/if}
      <dt>{t.client}</dt>
      <dd id="facture-client" class={vue.client ? '' : 'note'}>
        {#if vue.client}<a href={`/app/clients/fiche/?id=${encodeURIComponent(vue.client.id)}`}>{vue.client.nom}</a>{:else}{t.aRattacher}{/if}
      </dd>
    </dl>
    <h2 class="titre-lignes">{champs.lignes}</h2>
    {#if vue.lignes.length === 0}
      <p id="facture-sans-ligne" class="note">{t.aucuneLigne}</p>
    {:else}
      <ol id="facture-lignes" class="liste-lignes lecture">
        {#each vue.lignes as l, i (i)}
          <li class="ligne-lue">
            <span class="designation-lue texte-saisi">{l.designation}</span>
            <span class="detail-fiche quantite-lue">{quantite(l.quantite)}{#if l.unite}{' '}{l.unite}{/if}</span>
            {#if l.prix_unitaire}
              <span class="detail-fiche prix-lu">{champs.prix} : {l.prix_unitaire.affiche}</span>
              {#if l.remise}<span class="detail-fiche remise-lue">{champs.remise} : {l.remise.affiche}</span>{/if}
            {:else if paysChoisi}
              <span class="detail-fiche note prix-non-renseigne">{champs.nonRenseigne}</span>
            {/if}
          </li>
        {/each}
      </ol>
    {/if}
    {#if vue.exclusions.length}
      <section id="facture-exclusions">
        <h2 class="titre-lignes">{tc.exclusions}</h2>
        <ul class="liste-lignes lecture">
          {#each vue.exclusions as e (e.prelevement + e.sorte)}<li class="ligne-lue exclusion-lue"><span>{tc.sorte(e.sorte, libelleDe(e.prelevement))}</span><span class="detail-fiche texte-saisi">{e.motif}</span></li>{/each}
        </ul>
      </section>
    {/if}
    {#if vue.montants}
      <section id="facture-montants" class="montants" aria-labelledby="titre-montants">
        <h2 id="titre-montants" class="titre-lignes">{tc.titre}</h2>
        {#if vue.indicatif}<p class="note">{t.indicatif}</p>{/if}
        <dl class="fiche">
          {#each vue.montants.lignes as m, i (i)}
            <dt>{tc.ligne(i + 1)}</dt><dd class="net-ligne">{m.affiche}</dd>
          {/each}
          <dt>{tc.totalHorsTaxe}</dt><dd id="total-hors-taxe">{vue.montants.total_hors_taxe.affiche}</dd>
          {#each vue.montants.taxes as x (x.traitement)}
            <dt class="libelle-taxe">{x.taux ? tc.taxeAuTaux(x.libelle, x.taux) : x.libelle}</dt>
            <dd class="montant-taxe">{x.taxe ? x.taxe.affiche : tc.nonCalcule}</dd>
          {/each}
          {#if vue.montants.taxes.length}
            <dt>{tc.totalToutesTaxes}</dt><dd id="total-toutes-taxes">{vue.montants.total_toutes_taxes ? vue.montants.total_toutes_taxes.affiche : tc.nonCalcule}</dd>
          {/if}
          {#each vue.montants.ajoutes_au_du as x (x.id)}
            <dt class="libelle-prelevement">{x.libelle}</dt><dd class="montant-prelevement">{x.montant.affiche}</dd>
          {/each}
          {#if vue.montants.ajoutes_au_du.length}
            <dt>{tc.totalDu}</dt><dd id="total-du">{vue.montants.total_du ? vue.montants.total_du.affiche : tc.nonCalcule}</dd>
          {/if}
          {#each vue.montants.retenues as x (x.id)}
            <dt class="libelle-retenue">{x.libelle}</dt><dd class="montant-retenue">{x.montant.affiche}</dd>
          {/each}
          {#if vue.montants.net_a_payer}
            <dt>{tc.netAPayer}</dt><dd id="net-a-payer">{vue.montants.net_a_payer.affiche}</dd>
          {/if}
        </dl>
      </section>
    {:else if vue.manquants.length}
      <section id="facture-manquants" class="information">
        <p>{tc.manquent}</p>
        <ul>{#each vue.manquants as m (m)}<li>{m}</li>{/each}</ul>
      </section>
    {/if}
    <dl class="fiche">
      <dt>{champs.validite}</dt>
      <dd id="facture-echeance" class={vue.echeance ? '' : 'note'}>{vue.echeance ? dateLongue(vue.echeance) : t.sansValidite}</dd>
      <dt>{champs.notes}</dt>
      <dd id="facture-notes" class={vue.notes ? 'texte-saisi' : 'note'}>{vue.notes ?? t.sansValeur}</dd>
      <dt>{champs.conditions}</dt>
      <dd id="facture-conditions" class={vue.conditions ? 'texte-saisi' : 'note'}>{vue.conditions ?? t.sansValeur}</dd>
    </dl>
    {#if vue.etat === 'brouillon' && vue.echeance_passee}<p id="echeance-passee" class="information">{t.echeancePassee}</p>{/if}
  {:else}
    <p class="note">{t.chargement}</p>
  {/if}
  {#if vue && ((vue.acomptes?.length ?? 0) > 0 || vue.finale)}
    <section id="factures-du-devis">
      <h2 class="titre-lignes">{ta.duMemeDevis}</h2>
      <ul class="liste-lignes lecture">
        {#each vue.acomptes ?? [] as a (a.id)}
          <li class="ligne-lue acompte-lie"><a class="lien-secondaire" href={`/app/factures/fiche/?id=${encodeURIComponent(a.id)}`}>{ta.nom}</a><span class="detail-fiche">{ta.ouvrir(etatsDeLaFacture[a.etat] ?? a.etat, a.reference)}</span></li>
        {/each}
        {#if vue.finale}
          <li class="ligne-lue finale-liee"><a class="lien-secondaire" href={`/app/factures/fiche/?id=${encodeURIComponent(vue.finale.id)}`}>{ta.finale}</a><span class="detail-fiche">{ta.ouvrir(etatsDeLaFacture[vue.finale.etat] ?? vue.finale.etat, vue.finale.reference)}</span></li>
        {/if}
      </ul>
    </section>
  {/if}
  {#if vue?.avertissement_acomptes}<p id="avertissement-acomptes" class="information texte-saisi" role="alert">{vue.avertissement_acomptes}</p>{/if}
  {#if vue}<EmissionFacture {vue} emise={(v) => (vue = v as Vue)} />{/if}
  {#if vue && vue.etat === 'brouillon'}
    <p><a id="modifier" class="bouton" href={`/app/factures/modifier/?id=${encodeURIComponent(vue.id)}`}>{t.modifier}</a></p>
    {#if conflit}
      <p id="conflit-suppression" class="erreur" role="alert">{ts.conflit}</p>
      <p><button id="relire" class="geste" type="button" onclick={relire}>{ts.relire}</button></p>
    {:else if confirmer}
      <div id="confirmer-suppression" class="information" role="alert">
        <p>{ts.question}</p>
        <p class="gestes-ligne">
          <button id="confirmer" class="bouton danger" type="button" disabled={envoi} onclick={supprimer}>{ts.confirmer}</button>
          <button id="garder" class="geste" type="button" onclick={() => (confirmer = false)}>{ts.garder}</button>
        </p>
      </div>
    {:else}
      <p><button id="supprimer" class="geste" type="button" onclick={() => (confirmer = true)}>{ts.supprimer}</button></p>
    {/if}
    <AjouterPrestation sorte="facture" devis={vue.id} version={vue.version} ajoutee={(v) => (v ? (vue = v as Vue) : lire())} />
  {/if}
  <p><a id="retour-liste" class="lien-secondaire" href="/app/factures/">{t.retour}</a></p>
  <p><a id="nouvelle-facture" class="lien-secondaire" href="/app/factures/nouvelle/">{t.nouveau}</a></p>
  <!-- Story 6.6 : les paiements d'une facture émise, sous la fiche (les gestes existants ne bougent pas). -->
  {#if vue && vue.etat !== 'brouillon'}<PaiementsFacture facture={vue.id} />{/if}
{#if vue && vue.etat !== 'brouillon'}
  <DocumentDevis facture={vue.id} />
  <RemiseDevis facture={vue.id} client={vue.client?.id ?? null} />
  <AvoirsFacture facture={vue.id} />
  <!-- Story 5.7 : le lien de consultation de la facture et de ses avoirs, en dernier. -->
  <LienFacture facture={vue.id} />
{/if}
</section>
