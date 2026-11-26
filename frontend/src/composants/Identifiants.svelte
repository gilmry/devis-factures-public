<script lang="ts">
  // « Mes identifiants » (story 2.4), bloc de la page « Mon entreprise », sous le pays et le régime :
  // les types d'identifiants du profil du compte (nom, documents sur lesquels ils sont obligatoires,
  // forme quand le profil la donne), et les références bancaires quand le profil les demande au
  // régime, sinon aucune zone. Un identifiant obligatoire peut rester vide : le service le compte
  // parmi ce qui manque pour émettre, et l'écran le dit. Aucun nom d'identifiant d'un pays n'est
  // écrit ici : tout vient du profil, par le service. Les identifiants ont leur version : un 409
  // garde la saisie et montre la version en ligne (forme provisoire, écart S4V1-E8). Le bloc ne
  // paraît qu'une fois l'entreprise décrite et le pays choisi (les types en viennent) ; il se relit
  // quand le pays est choisi (événement `df:reglage` du bloc du réglage). Écrit à neuf.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { identifiants as t, nomDuDocument } from '../textes/identifiants';

  type Forme = { caracteres?: string | null; longueur_min?: number | null; longueur_max?: number | null };
  type Type = { id: string; nom: string; obligatoire_sur: string[]; forme?: Forme | null };
  type Vue = {
    version: number;
    pays_choisi: boolean;
    types: Type[];
    identifiants: { type: string; valeur: string }[];
    references_demandees: boolean;
    references_bancaires: string;
    manquants: { document: string; type: string; nom: string }[];
  };
  type EnLigne = { identifiants: { type: string; valeur: string }[]; references_bancaires: string };

  let etat = $state<'chargement' | 'absent' | 'saisie'>('chargement');
  let vue = $state<Vue | null>(null);
  let valeurs = $state<Record<string, string>>({});
  let references = $state('');
  let version = $state(0);
  let enLigne = $state<EnLigne | null>(null);
  let erreur = $state<string | null>(null);
  let information = $state<string | null>(null);
  let envoi = $state(false);

  function remplir(v: Vue) {
    vue = v;
    version = v.version;
    valeurs = Object.fromEntries(v.types.map((x) => [x.id, v.identifiants.find((i) => i.type === x.id)?.valeur ?? '']));
    references = v.references_bancaires;
  }

  async function lire() {
    try {
      const { data, response } = await client.GET('/api/v1/entreprise/identifiants');
      if (data) {
        remplir(data);
        etat = 'saisie';
      } else if (response.status === 404) etat = 'absent';
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    lire();
    const relire = () => lire();
    window.addEventListener('df:reglage', relire);
    return () => window.removeEventListener('df:reglage', relire);
  });

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi || !vue) return;
    envoi = true;
    erreur = null;
    information = null;
    const declares = vue.types.filter((x) => (valeurs[x.id] ?? '').trim() !== '').map((x) => ({ type: x.id, valeur: valeurs[x.id] }));
    try {
      const { data, error, response } = await client.PUT('/api/v1/entreprise/identifiants', {
        body: { version, identifiants: declares, references_bancaires: vue.references_demandees ? references : '' },
      });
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
      } else if (response.status === 404) etat = 'absent';
      else if (response.status === 400) erreur = messageErreur(error, response.status);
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
    references = l.references_bancaires;
    enLigne = null;
  }

  const indication = (f?: Forme | null) =>
    f ? [f.caracteres === 'chiffres' ? t.chiffres : f.caracteres === 'lettres_et_chiffres' ? t.lettresEtChiffres : '', t.longueur(f.longueur_min, f.longueur_max)].filter(Boolean).join(' ') : '';
  const aide = (x: Type) =>
    [x.obligatoire_sur.length ? `${t.obligatoireSur} ${x.obligatoire_sur.map(nomDuDocument).join(', ')}.` : t.facultatif, indication(x.forme)].filter(Boolean).join(' ');
  const nomDuType = (id: string) => vue?.types.find((x) => x.id === id)?.nom ?? id;
</script>

{#if etat === 'saisie' && vue && vue.pays_choisi}
  <section id="identifiants" class="bloc-reglage" data-etat="saisie" data-version={version || ''}>
    <h2 class="titre-section">{t.titre}</h2>
    <p class="note">{t.intro}</p>
    {#if enLigne}
        <div id="identifiants-conflit" class="erreur" role="alert">
          <p>{t.conflit}</p>
          <dl class="fiche-en-ligne">
            {#each enLigne.identifiants as i (i.type)}<dt>{nomDuType(i.type)}</dt><dd>{i.valeur}</dd>{/each}
            {#if !enLigne.identifiants.length}<dt>{t.titre}</dt><dd>{t.aucun}</dd>{/if}
            {#if vue.references_demandees}<dt>{t.references}</dt><dd>{enLigne.references_bancaires || t.aucun}</dd>{/if}
          </dl>
          <button id="identifiants-repartir" class="bouton" type="button" onclick={repartir}>{t.reprendre}</button>
        </div>
      {/if}
      {#if vue.manquants.length}
        <div id="identifiants-manquants" class="information">
          <p>{t.manquants}</p>
          <ul>{#each vue.manquants as m (m.document + m.type)}<li>{m.nom} ({nomDuDocument(m.document)})</li>{/each}</ul>
        </div>
      {/if}
      <form class="formulaire" onsubmit={enregistrer} novalidate>
        {#if !vue.types.length}<p class="note">{t.aucunType}</p>{/if}
        {#each vue.types as x (x.id)}
          <label for={`identifiant-${x.id}`}>{x.nom}</label>
          <input id={`identifiant-${x.id}`} class="identifiant" bind:value={valeurs[x.id]} autocomplete="off" />
          <p class="note">{aide(x)}</p>
        {/each}
        {#if vue.references_demandees}
          <label for="identifiants-references">{t.references}</label>
          <p class="note">{t.referencesIntro}</p>
          <textarea id="identifiants-references" rows="3" bind:value={references}></textarea>
        {/if}
        <button id="identifiants-enregistrer" type="submit" disabled={envoi}>{t.enregistrer}</button>
        {#if information}<p id="identifiants-information" class="information" role="status">{information}</p>{/if}
        {#if erreur}<p id="identifiants-erreur" class="erreur" role="alert">{erreur}</p>{/if}
      </form>
  </section>
{/if}
