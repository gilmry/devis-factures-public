<script lang="ts">
  // « Mon pays et mon régime » (story 2.2), bloc de la page « Mon entreprise » : le pays parmi les
  // profils livrés (le service n'en propose pas d'autre), puis le régime parmi ceux de ce profil, sous
  // leurs noms d'affichage, et les déclarations que ce profil prévoit (aucune : rien n'est affiché).
  // Aucun taux, aucune monnaie, aucune mention ne se saisit ; aucun nom de pays n'est écrit dans cet
  // écran : tout vient du profil, par le service. Le réglage a sa version : un 409 garde le choix à
  // l'écran et montre la version en ligne (forme provisoire jusqu'à S1). Sans entreprise décrite, le
  // bloc le dit. Écrit à neuf.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { nomDuRegime, reglage as t } from '../textes/reglage';

  type Profil = { code: string; nom: string; regimes: { id: string; nom: string; synonymes: string[] }[]; declarations: { id: string; libelle: string }[] };
  type Reglage = { version: number; pays?: string | null; regime?: string | null; declarations: string[] };

  let profils = $state<Profil[]>([]);
  let etat = $state<'chargement' | 'sans-entreprise' | 'saisie'>('chargement');
  let version = $state(0);
  let pays = $state('');
  let regime = $state('');
  let declarations = $state<string[]>([]);
  let enLigne = $state<Reglage | null>(null);
  let erreur = $state<string | null>(null);
  let information = $state<string | null>(null);
  let envoi = $state(false);

  const profil = $derived(profils.find((p) => p.code === pays) ?? null);

  function remplir(r: Reglage) {
    version = r.version;
    pays = r.pays ?? '';
    regime = r.regime ?? '';
    declarations = [...r.declarations];
  }

  async function lire() {
    erreur = null;
    try {
      const [p, r] = await Promise.all([client.GET('/api/v1/profils'), client.GET('/api/v1/entreprise/pays-et-regime')]);
      if (p.data) profils = p.data.profils;
      if (r.data) {
        remplir(r.data);
        etat = 'saisie';
      } else if (r.response.status === 404) etat = 'sans-entreprise';
      else if (r.response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    lire();
  });

  // Un autre pays : son régime et ses déclarations sont à choisir de nouveau.
  function changerDePays() {
    regime = '';
    declarations = [];
  }

  function cocher(id: string, oui: boolean) {
    declarations = oui ? [...declarations.filter((d) => d !== id), id] : declarations.filter((d) => d !== id);
  }

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    envoi = true;
    erreur = null;
    information = null;
    try {
      const { data, error, response } = await client.PUT('/api/v1/entreprise/pays-et-regime', { body: { version, pays, regime, declarations } });
      if (data) {
        remplir(data);
        enLigne = null;
        information = t.enregistre;
        // Story 2.4 : le bloc des identifiants se relit (ses types viennent du profil choisi).
        window.dispatchEvent(new CustomEvent('df:reglage'));
      } else if (response.status === 409) {
        const conflit = error as { en_ligne?: { version: number; donnee: Reglage } } | undefined;
        if (conflit?.en_ligne) {
          enLigne = conflit.en_ligne.donnee;
          version = conflit.en_ligne.version;
        } else erreur = commun.indisponible;
      } else if (response.status === 404) etat = 'sans-entreprise';
      else if (response.status === 400) erreur = messageErreur(error, response.status);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }

  function repartir() {
    if (enLigne) remplir(enLigne);
    enLigne = null;
  }

  const nomDuPays = (code?: string | null) => profils.find((p) => p.code === code)?.nom ?? t.aucun;
  const nomRegime = (code?: string | null, id?: string | null) => {
    const r = profils.find((p) => p.code === code)?.regimes.find((x) => x.id === id);
    return r ? nomDuRegime(r) : t.aucun;
  };
</script>

<section id="pays-et-regime" class="bloc-reglage" data-etat={etat} data-version={version || ''}>
  <h2 class="titre-section">{t.titre}</h2>
  <p class="note">{t.intro}</p>
  {#if etat === 'chargement'}
    <p class="note">{t.chargement}</p>
  {:else if etat === 'sans-entreprise'}
    <p id="reglage-sans-entreprise" class="information">{t.sansEntreprise}</p>
    <p><button id="reglage-relire" class="geste" type="button" onclick={lire}>{t.choisirMaintenant}</button></p>
  {:else}
    {#if enLigne}
      <div id="reglage-conflit" class="erreur" role="alert">
        <p>{t.conflit}</p>
        <dl class="fiche-en-ligne">
          <dt>{t.pays}</dt><dd>{nomDuPays(enLigne.pays)}</dd>
          <dt>{t.regime}</dt><dd>{nomRegime(enLigne.pays, enLigne.regime)}</dd>
        </dl>
        <button id="reglage-repartir" class="bouton" type="button" onclick={repartir}>{t.reprendre}</button>
      </div>
    {/if}
    <form class="formulaire" onsubmit={enregistrer} novalidate>
      <label for="reglage-pays">{t.pays}</label>
      <select id="reglage-pays" bind:value={pays} onchange={changerDePays}>
        <option value="">{t.choisir}</option>
        {#each profils as p (p.code)}<option value={p.code}>{p.nom}</option>{/each}
      </select>
      {#if profil}
        <label for="reglage-regime">{t.regime}</label>
        <select id="reglage-regime" bind:value={regime}>
          <option value="">{t.choisir}</option>
          {#each profil.regimes as r (r.id)}<option value={r.id}>{nomDuRegime(r)}</option>{/each}
        </select>
        {#if profil.declarations.length}
          <fieldset id="reglage-declarations" class="choix choix-colonne">
            <legend>{t.declarations}</legend>
            <p class="note">{t.declarationsIntro}</p>
            {#each profil.declarations as d (d.id)}
              <label><input type="checkbox" value={d.id} checked={declarations.includes(d.id)} onchange={(e) => cocher(d.id, e.currentTarget.checked)} /> {d.libelle}</label>
            {/each}
          </fieldset>
        {/if}
      {/if}
      <button id="reglage-enregistrer" type="submit" disabled={envoi}>{t.enregistrer}</button>
      {#if information}<p id="reglage-information" class="information" role="status">{information}</p>{/if}
      {#if erreur}<p id="reglage-erreur" class="erreur" role="alert">{erreur}</p>{/if}
    </form>
  {/if}
</section>
