<script lang="ts">
  // Zone « numérotation » de « Mon entreprise » (story 2.3, FR-012) : comment les documents seront
  // numérotés, sous le profil du pays de l'entreprise, et, **si le profil le permet**, un préfixe par
  // type de document. L'écran ne choisit jamais un numéro ni un rang : il n'envoie que des préfixes,
  // et c'est le service qui décide (un réglage refusé est dit, rien n'est écrit). Sans pays choisi,
  // la zone le dit. Le réglage a sa version : un 409 garde la saisie et montre la version en ligne.
  // Écrit à neuf.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { numerotation as t, types } from '../textes/numerotation';

  type Serie = { type: string; prefixe?: string | null; exemples: string[] };
  type Vue = { version: number; pays_choisi: boolean; reglable: boolean; series: Serie[] };

  let vue = $state<Vue | null>(null);
  let saisie = $state<Record<string, string>>({});
  let enLigne = $state<Vue | null>(null);
  let erreur = $state<string | null>(null);
  let information = $state<string | null>(null);
  let envoi = $state(false);

  function remplir(v: Vue) {
    vue = v;
    saisie = Object.fromEntries(v.series.map((s) => [s.type, s.prefixe ?? '']));
  }

  async function lire() {
    erreur = null;
    try {
      const { data, response } = await client.GET('/api/v1/entreprise/numerotation');
      if (data) remplir(data);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
  }

  onMount(() => {
    lire();
  });

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi || !vue) return;
    envoi = true;
    erreur = null;
    information = null;
    const prefixes = Object.entries(saisie)
      .map(([type, prefixe]) => ({ type, prefixe: prefixe.trim() }))
      .filter((p) => p.prefixe !== '');
    try {
      const { data, error, response } = await client.PUT('/api/v1/entreprise/numerotation', { body: { version: vue.version, prefixes } });
      if (data) {
        remplir(data);
        enLigne = null;
        information = t.enregistre;
      } else if (response.status === 409) {
        const conflit = error as { en_ligne?: { version: number; donnee: Vue } } | undefined;
        if (conflit?.en_ligne) enLigne = conflit.en_ligne.donnee;
        else erreur = commun.indisponible;
      } else if (response.status === 400) erreur = messageErreur(error, response.status);
      else if (response.status === 404) await lire();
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

  const etat = $derived(vue === null ? 'chargement' : !vue.pays_choisi ? 'sans-pays' : vue.reglable ? 'reglable' : 'fixe');
  const nom = (type: string) => types[type] ?? type;
  const premiers = (s: Serie) => `${s.exemples.join(', ')}${t.suite}`;
</script>

<section id="numerotation" class="bloc-reglage" data-etat={etat} data-version={vue?.version ?? ''}>
  <h2 class="titre-section">{t.titre}</h2>
  <p class="note">{t.intro}</p>
  {#if etat === 'chargement'}
    {#if erreur}<p id="numerotation-erreur" class="erreur" role="alert">{erreur}</p>{:else}<p class="note">{t.chargement}</p>{/if}
  {:else if etat === 'sans-pays'}
    <p id="numerotation-sans-pays" class="information">{t.sansPays}</p>
  {:else if vue && etat === 'fixe'}
    <p id="numerotation-fixe" class="information">{t.fixe}</p>
    <dl class="fiche">
      {#each vue.series as s (s.type)}
        <dt>{nom(s.type)}</dt><dd data-type={s.type}>{premiers(s)}</dd>
      {/each}
    </dl>
  {:else if vue}
    <p class="note">{t.reglable}</p>
    {#if enLigne}
      <div id="numerotation-conflit" class="erreur" role="alert">
        <p>{t.conflit}</p>
        <dl class="fiche-en-ligne">
          {#each enLigne.series as s (s.type)}<dt>{nom(s.type)}</dt><dd>{premiers(s)}</dd>{/each}
        </dl>
        <button id="numerotation-repartir" class="bouton" type="button" onclick={repartir}>{t.reprendre}</button>
      </div>
    {/if}
    <form class="formulaire" onsubmit={enregistrer} novalidate>
      {#each vue.series as s (s.type)}
        <label for={`prefixe-${s.type}`}>{nom(s.type)} · {t.prefixe}</label>
        <input id={`prefixe-${s.type}`} data-type={s.type} bind:value={saisie[s.type]} maxlength="8" autocomplete="off" autocapitalize="characters" />
        <p class="note" data-type={s.type}>{t.exemples} : {premiers(s)}</p>
      {/each}
      <p class="note">{t.prefixeAide}</p>
      <button id="numerotation-enregistrer" type="submit" disabled={envoi}>{t.enregistrer}</button>
      {#if information}<p id="numerotation-information" class="information" role="status">{information}</p>{/if}
      {#if erreur}<p id="numerotation-erreur" class="erreur" role="alert">{erreur}</p>{/if}
    </form>
  {/if}
</section>
