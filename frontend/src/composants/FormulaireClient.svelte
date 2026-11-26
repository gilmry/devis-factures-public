<script lang="ts">
  // Formulaire d'une fiche client (stories 3.1 et 3.3) : nom et type obligatoires, le reste
  // facultatif (le téléphone aussi : minimisation, NF-13). Écrit à neuf.
  //
  // Créer (3.1) : l'identifiant de la fiche est tiré **une fois par formulaire**, à l'ouverture ;
  // l'envoi rejoué (réponse perdue, double appui) porte le même et ne crée qu'une fiche.
  // Modifier (3.3) : la fiche est lue avec sa version ; l'enregistrement dit de quelle version il
  // part. Si la fiche a changé ailleurs (409), rien n'est écrasé : l'écran montre les deux versions
  // entières (story S1) ; garder la mienne l'enregistre depuis la version en ligne, garder celle en
  // ligne abandonne ma saisie sans rien changer en ligne, revenir à ma saisie n'enregistre rien.
  // Un refus de saisie est dit par le service, champ par champ ; le nom vide est dit avant l'envoi.
  // Story S2 (décision N1, ADR-009) : sans réseau, une **nouvelle** fiche est gardée sur l'appareil
  // (« pas encore en ligne »), sous l'identifiant tiré à l'ouverture, et part toute seule au retour du
  // réseau ; une création dont l'envoi échoue faute de réseau est gardée de même (même identifiant :
  // si elle était partie, le rejeu ne crée rien de plus). Modifier une fiche reste en ligne (N1).
  import { onMount } from 'svelte';
  import { client, messageErreur } from '../client';
  import { commun } from '../textes/identite';
  import { champs, fiche as tf, modification as tm, nouveau as tn, types } from '../textes/clients';
  import DeuxVersions from './DeuxVersions.svelte';
  import EnAttente from './EnAttente.svelte';
  import { compteCourant, garder, rejouer } from '../attente';
  import { attente as ta, sansReseau as tsr } from '../textes/attente';

  let { mode }: { mode: 'creer' | 'modifier' } = $props();
  // Une création dont l'identifiant porte déjà une fiche (réponse perdue, puis saisie changée) passe
  // en modification de cette fiche, depuis sa version en ligne : rien n'est créé deux fois.
  let ecriture = $state<'creer' | 'modifier'>('creer');

  type Type = 'particulier' | 'entreprise';
  type Vue = { id: string; version: number; nom: string; type: Type; adresse?: string | null; ville?: string | null; telephone?: string | null; adresse_electronique?: string | null; notes?: string | null };

  let id = $state('');
  let version = $state(0);
  let nom = $state('');
  let type = $state<Type>('particulier');
  let adresse = $state('');
  let ville = $state('');
  let telephone = $state('');
  let adresseElectronique = $state('');
  let notes = $state('');
  let erreur = $state<string | null>(null);
  let enLigne = $state<Vue | null>(null);
  let versionEnLigne = $state(0);
  let introuvable = $state(false);
  let pret = $state(false);
  let envoi = $state(false);
  let garde = $state(false);

  function remplir(v: Vue) {
    id = v.id;
    version = v.version;
    nom = v.nom;
    type = v.type;
    adresse = v.adresse ?? '';
    ville = v.ville ?? '';
    telephone = v.telephone ?? '';
    adresseElectronique = v.adresse_electronique ?? '';
    notes = v.notes ?? '';
  }

  onMount(async () => {
    ecriture = mode;
    if (mode === 'creer') {
      id = crypto.randomUUID();
      pret = true;
      return;
    }
    const demande = new URLSearchParams(window.location.search).get('id') ?? '';
    try {
      const { data, response } = await client.GET('/api/v1/clients/{id}', { params: { path: { id: demande } } });
      if (data) remplir(data);
      else if (response.status === 404) introuvable = true;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    pret = true;
  });

  const facultatif = (v: string) => (v.trim() ? v : null);

  // Story S2 : garder la fiche sur l'appareil, pour le compte courant ; un échec est dit aussitôt.
  async function garderSurLAppareil(corps: Record<string, unknown>) {
    if (!compteCourant()) {
      erreur = ta.compteInconnu;
      return;
    }
    try {
      await garder('client', id, corps, nom.trim());
      garde = true;
      if (navigator.onLine) rejouer();
    } catch {
      erreur = ta.impossible;
    }
  }

  async function enregistrer(e: SubmitEvent) {
    e.preventDefault();
    if (envoi) return;
    erreur = null;
    if (!nom.trim()) {
      erreur = tn.nomObligatoire;
      return;
    }
    envoi = true;
    const saisie = { nom, type, adresse: facultatif(adresse), ville: facultatif(ville), telephone: facultatif(telephone), adresse_electronique: facultatif(adresseElectronique), notes: facultatif(notes) };
    if (ecriture === 'creer' && !navigator.onLine) {
      await garderSurLAppareil({ ...saisie });
      envoi = false;
      return;
    }
    try {
      const { data, error, response } =
        ecriture === 'creer'
          ? await client.POST('/api/v1/clients', { body: { id, ...saisie } })
          : await client.PUT('/api/v1/clients/{id}', { params: { path: { id } }, body: { version, ...saisie } });
      if (data) {
        window.location.assign(`/app/clients/fiche/?id=${encodeURIComponent(data.id)}`);
        return;
      }
      if (response.status === 409) {
        const conflit = error as { en_ligne?: { version: number; donnee: Vue } } | undefined;
        if (conflit?.en_ligne) {
          enLigne = conflit.en_ligne.donnee;
          versionEnLigne = conflit.en_ligne.version;
          ecriture = 'modifier';
        } else erreur = commun.indisponible;
      } else if (response.status === 404) introuvable = true;
      // Story 3.7 : 422, la fiche est archivée (en lecture seule) ; le message du service le dit.
      else if (response.status !== 401) erreur = response.status === 400 || response.status === 422 ? messageErreur(error, response.status) : commun.indisponible;
    } catch {
      if (ecriture === 'creer') await garderSurLAppareil({ ...saisie });
      else erreur = commun.reseau;
    }
    envoi = false;
  }

  // Les deux versions entières, champ par champ, dans le même ordre (S1).
  const lignesDe = (v: { nom: string; type: Type; telephone?: string | null; adresse_electronique?: string | null; adresse?: string | null; ville?: string | null; notes?: string | null }) => [
    { libelle: champs.nom, valeur: v.nom },
    { libelle: champs.type, valeur: types[v.type] },
    { libelle: champs.telephone, valeur: v.telephone ?? '' },
    { libelle: champs.adresseElectronique, valeur: v.adresse_electronique ?? '' },
    { libelle: champs.adresse, valeur: v.adresse ?? '' },
    { libelle: champs.ville, valeur: v.ville ?? '' },
    { libelle: champs.notes, valeur: v.notes ?? '' },
  ];
  const mienne = $derived(lignesDe({ nom, type, telephone, adresse_electronique: adresseElectronique, adresse, ville, notes }));

  // Garder ma version : enregistrée à partir de la version en ligne (un nouveau conflit la repropose).
  function garderLaMienne() {
    version = versionEnLigne;
    enLigne = null;
    document.querySelector<HTMLFormElement>('#formulaire-client form')?.requestSubmit();
  }
  // Garder celle en ligne : ma saisie est abandonnée, rien ne change en ligne.
  function garderEnLigne() {
    if (enLigne) window.location.assign(`/app/clients/fiche/?id=${encodeURIComponent(enLigne.id)}`);
  }
  // Revenir à ma saisie : rien n'est enregistré, la saisie reste (un nouvel envoi repropose le choix).
  function revenir() {
    enLigne = null;
  }

  const retour = $derived(mode === 'creer' || !id ? '/app/clients/' : `/app/clients/fiche/?id=${encodeURIComponent(id)}`);
</script>

<section id="formulaire-client" data-etat={!pret ? 'chargement' : introuvable ? 'introuvable' : garde ? 'garde' : enLigne ? 'conflit' : 'saisie'} data-id={id}>
  {#if garde}
    <p id="garde" class="information" role="status">{tsr.gardeClient}</p>
    <EnAttente sorte="client" />
    <p><a id="autre-client" class="bouton" href="/app/clients/nouveau/">{tsr.autreClient}</a></p>
  {:else if introuvable}
    <p id="introuvable" class="erreur" role="alert">{mode === 'creer' ? tf.introuvable : tm.introuvable}</p>
    <p><a class="lien-secondaire" href="/app/clients/">{tf.retour}</a></p>
  {:else if pret}
    {#if enLigne}
      <div id="conflit">
        <DeuxVersions {mienne} enLigne={lignesDe(enLigne)} envoi={envoi} {garderLaMienne} {garderEnLigne} {revenir} />
      </div>
    {/if}
    <form class="formulaire" onsubmit={enregistrer} novalidate>
      <label for="nom">{champs.nom}</label>
      <input id="nom" type="text" bind:value={nom} autocomplete="off" maxlength="100" />
      <fieldset class="choix">
        <legend>{champs.type}</legend>
        <label><input type="radio" name="type" value="particulier" bind:group={type} /> {types.particulier}</label>
        <label><input type="radio" name="type" value="entreprise" bind:group={type} /> {types.entreprise}</label>
      </fieldset>
      <label for="telephone">{champs.telephone} <span class="note">{champs.facultatif}</span></label>
      <input id="telephone" type="tel" bind:value={telephone} autocomplete="off" inputmode="tel" maxlength="30" />
      <label for="adresse-electronique">{champs.adresseElectronique} <span class="note">{champs.facultatif}</span></label>
      <input id="adresse-electronique" type="email" bind:value={adresseElectronique} autocomplete="off" inputmode="email" maxlength="254" />
      <label for="adresse">{champs.adresse} <span class="note">{champs.facultatif}</span></label>
      <textarea id="adresse" bind:value={adresse} rows="2" maxlength="200"></textarea>
      <label for="ville">{champs.ville} <span class="note">{champs.facultatif}</span></label>
      <input id="ville" type="text" bind:value={ville} autocomplete="off" maxlength="100" />
      <label for="notes">{champs.notes} <span class="note">{champs.facultatif}</span></label>
      <textarea id="notes" bind:value={notes} rows="3" maxlength="2000"></textarea>
      <button id="enregistrer" type="submit" disabled={envoi}>{mode === 'creer' ? tn.enregistrer : tm.enregistrer}</button>
      {#if erreur}<p id="erreur" class="erreur" role="alert">{erreur}</p>{/if}
    </form>
    <p><a id="abandonner" class="lien-secondaire" href={retour}>{mode === 'creer' ? tn.annuler : tm.annuler}</a></p>
  {/if}
</section>
