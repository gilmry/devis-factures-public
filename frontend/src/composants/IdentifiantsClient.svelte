<script lang="ts">
  // « Identifiants et qualités du client » (story 3.4), bloc de la page de modification d'une fiche,
  // sous le formulaire : les types d'identifiants que le profil du compte prévoit pour ce type de
  // client (nom, documents sur lesquels ils sont obligatoires, forme quand le profil la donne), et ses
  // qualités, à cocher (le service ne les déduit jamais). Aucun nom d'identifiant ni de qualité d'un
  // pays n'est écrit ici : tout vient du profil, par le service. Version propre au bloc ; un 409 garde
  // la saisie et montre la version en ligne (forme provisoire, écart S4V1-E8). Le bloc ne paraît
  // que le pays choisi. Écrit à neuf.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { identifiants as ti, identifiantsClient as t, nomDuDocument } from '../textes/identifiants';

  type Forme = { caracteres?: string | null; longueur_min?: number | null; longueur_max?: number | null };
  type Type = { id: string; nom: string; obligatoire_sur: string[]; forme?: Forme | null };
  type Vue = {
    version: number;
    pays_choisi: boolean;
    types: Type[];
    qualites_offertes: { id: string; libelle: string }[];
    identifiants: { type: string; valeur: string }[];
    qualites: string[];
  };
  type EnLigne = { identifiants: { type: string; valeur: string }[]; qualites: string[] };

  let id = $state('');
  let vue = $state<Vue | null>(null);
  let valeurs = $state<Record<string, string>>({});
  let qualites = $state<string[]>([]);
  let version = $state(0);
  let enLigne = $state<EnLigne | null>(null);
  let erreur = $state<string | null>(null);
  let information = $state<string | null>(null);
  let envoi = $state(false);

  function remplir(v: Vue) {
    vue = v;
    version = v.version;
    valeurs = Object.fromEntries(v.types.map((x) => [x.id, v.identifiants.find((i) => i.type === x.id)?.valeur ?? '']));
    qualites = [...v.qualites];
  }

  onMount(async () => {
    id = new URLSearchParams(window.location.search).get('id') ?? '';
    if (!id) return;
    try {
      const { data } = await client.GET('/api/v1/clients/{id}/identifiants', { params: { path: { id } } });
      if (data) remplir(data);
    } catch {
      erreur = commun.reseau;
    }
  });

  function cocher(q: string, oui: boolean) {
    qualites = oui ? [...qualites.filter((x) => x !== q), q] : qualites.filter((x) => x !== q);
  }

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi || !vue) return;
    envoi = true;
    erreur = null;
    information = null;
    const declares = vue.types.filter((x) => (valeurs[x.id] ?? '').trim() !== '').map((x) => ({ type: x.id, valeur: valeurs[x.id] }));
    try {
      const { data, error, response } = await client.PUT('/api/v1/clients/{id}/identifiants', { params: { path: { id } }, body: { version, identifiants: declares, qualites } });
      if (data) {
        remplir(data);
        enLigne = null;
        information = t.enregistre;
      } else if (response.status === 409) {
        const conflit = error as { en_ligne?: { version: number; donnee: EnLigne } } | undefined;
        if (conflit?.en_ligne) {
          enLigne = conflit.en_ligne.donnee;
          version = conflit.en_ligne.version;
        } else erreur = commun.indisponible;
      } else if (response.status === 400 || response.status === 422) erreur = messageErreur(error, response.status); // 422 (3.7) : fiche archivée
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }

  function repartir() {
    if (!enLigne || !vue) return;
    const l = enLigne;
    valeurs = Object.fromEntries(vue.types.map((x) => [x.id, l.identifiants.find((i) => i.type === x.id)?.valeur ?? '']));
    qualites = [...l.qualites];
    enLigne = null;
  }

  const indication = (f?: Forme | null) =>
    f ? [f.caracteres === 'chiffres' ? ti.chiffres : f.caracteres === 'lettres_et_chiffres' ? ti.lettresEtChiffres : '', ti.longueur(f.longueur_min, f.longueur_max)].filter(Boolean).join(' ') : '';
  const aide = (x: Type) =>
    [x.obligatoire_sur.length ? `${ti.obligatoireSur} ${x.obligatoire_sur.map(nomDuDocument).join(', ')}.` : ti.facultatif, indication(x.forme)].filter(Boolean).join(' ');
  const nomDuType = (tid: string) => vue?.types.find((x) => x.id === tid)?.nom ?? tid;
  const libelle = (q: string) => vue?.qualites_offertes.find((x) => x.id === q)?.libelle ?? q;
</script>

{#if vue && vue.pays_choisi}
  <section id="identifiants-client" class="bloc-reglage" data-etat="saisie" data-version={version || ''}>
    <h2 class="titre-section">{t.titre}</h2>
    <p class="note">{t.intro}</p>
    {#if enLigne}
      <div id="identifiants-client-conflit" class="erreur" role="alert">
        <p>{t.conflit}</p>
        <dl class="fiche-en-ligne">
          {#each enLigne.identifiants as i (i.type)}<dt>{nomDuType(i.type)}</dt><dd>{i.valeur}</dd>{/each}
          <dt>{t.qualites}</dt><dd>{enLigne.qualites.length ? enLigne.qualites.map(libelle).join(', ') : t.aucune}</dd>
        </dl>
        <button id="identifiants-client-repartir" class="bouton" type="button" onclick={repartir}>{t.reprendre}</button>
      </div>
    {/if}
    <form class="formulaire" onsubmit={enregistrer} novalidate>
      {#if !vue.types.length}<p class="note">{t.aucunType}</p>{/if}
      {#each vue.types as x (x.id)}
        <label for={`identifiant-client-${x.id}`}>{x.nom}</label>
        <input id={`identifiant-client-${x.id}`} class="identifiant" bind:value={valeurs[x.id]} autocomplete="off" />
        <p class="note">{aide(x)}</p>
      {/each}
      {#if vue.qualites_offertes.length}
        <fieldset id="qualites-client" class="choix choix-colonne">
          <legend>{t.qualites}</legend>
          <p class="note">{t.qualitesIntro}</p>
          {#each vue.qualites_offertes as q (q.id)}
            <label><input type="checkbox" value={q.id} checked={qualites.includes(q.id)} onchange={(e) => cocher(q.id, e.currentTarget.checked)} /> {q.libelle}</label>
          {/each}
        </fieldset>
      {/if}
      <button id="identifiants-client-enregistrer" type="submit" disabled={envoi}>{t.enregistrer}</button>
      {#if information}<p id="identifiants-client-information" class="information" role="status">{information}</p>{/if}
      {#if erreur}<p id="identifiants-client-erreur" class="erreur" role="alert">{erreur}</p>{/if}
    </form>
  </section>
{/if}
