<script lang="ts">
  // Panneau « nouveau client » du brouillon de devis (story 3.6, FR-026) : **aucun mécanisme neuf**.
  // La fiche se remplit dans un panneau du même îlot que le brouillon (pas de changement de page : la
  // saisie du brouillon reste en mémoire). À l'enregistrement : `CreerClient` (3.1) sous un identifiant
  // tiré une fois à l'ouverture du panneau (rejouable : un double appui, ou un envoi repris après une
  // coupure du réseau, ne crée qu'une fiche) ; le brouillon rattache ensuite ce client, avec toute sa
  // saisie, en une écriture (îlot du brouillon). En ligne seulement (N1, O1). Écrit à neuf.
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { champs, nouveau as tn, types } from '../textes/clients';
  import { panneau as t } from '../textes/devis';

  type Type = 'particulier' | 'entreprise';
  let { nomInitial = '', onCree, onAbandon }: { nomInitial?: string; onCree: (c: { id: string; nom: string }) => void; onAbandon: () => void } = $props();

  let id = '';
  let nom = $state('');
  let type = $state<Type>('particulier');
  let telephone = $state('');
  let adresseElectronique = $state('');
  let erreur = $state<string | null>(null);
  let envoi = $state(false);

  onMount(() => {
    id = crypto.randomUUID();
    nom = nomInitial;
  });

  const facultatif = (v: string) => (v.trim() ? v : null);

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    if (!nom.trim()) {
      erreur = tn.nomObligatoire;
      return;
    }
    envoi = true;
    try {
      const { data, error, response } = await client.POST('/api/v1/clients', {
        body: { id, nom, type, telephone: facultatif(telephone), adresse_electronique: facultatif(adresseElectronique) },
      });
      if (data) {
        onCree({ id: data.id, nom: data.nom });
        return;
      }
      if (response.status === 409) {
        // L'identifiant porte déjà une fiche (réponse perdue, puis saisie changée) : c'est la mienne.
        const enLigne = (error as { en_ligne?: { donnee?: { id: string; nom: string } } } | undefined)?.en_ligne?.donnee;
        if (enLigne) {
          onCree({ id: enLigne.id, nom: enLigne.nom });
          return;
        }
        erreur = commun.indisponible;
      } else if (response.status === 400) erreur = messageErreur(error, response.status);
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    envoi = false;
  }
</script>

<section id="panneau-client" class="panneau" aria-labelledby="titre-panneau">
  <h2 id="titre-panneau" class="titre-section">{t.titre}</h2>
  <p class="note">{t.intro}</p>
  <form class="formulaire" onsubmit={enregistrer} novalidate>
    <label for="panneau-nom">{champs.nom}</label>
    <input id="panneau-nom" type="text" bind:value={nom} autocomplete="off" />
    <fieldset class="choix">
      <legend>{champs.type}</legend>
      <label><input type="radio" name="panneau-type" value="particulier" bind:group={type} /> {types.particulier}</label>
      <label><input type="radio" name="panneau-type" value="entreprise" bind:group={type} /> {types.entreprise}</label>
    </fieldset>
    <label for="panneau-telephone">{champs.telephone} <span class="note">{champs.facultatif}</span></label>
    <input id="panneau-telephone" type="tel" bind:value={telephone} autocomplete="off" inputmode="tel" />
    <label for="panneau-adresse-electronique">{champs.adresseElectronique} <span class="note">{champs.facultatif}</span></label>
    <input id="panneau-adresse-electronique" type="email" bind:value={adresseElectronique} autocomplete="off" inputmode="email" />
    <button id="panneau-enregistrer" type="submit" disabled={envoi}>{t.enregistrer}</button>
    {#if erreur}<p id="panneau-erreur" class="erreur" role="alert">{erreur}</p>{/if}
  </form>
  <p><button id="panneau-abandonner" class="geste" type="button" onclick={onAbandon}>{t.abandonner}</button></p>
</section>
