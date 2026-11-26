<script lang="ts">
  // Story 5.1 — sur un devis envoyé : obtenir le document présentable, le fichier PDF que le service
  // fabrique depuis le contenu figé à l'envoi (une seule source de rendu, ADR-012). Le fichier passe
  // par le client généré (R1), est remis au navigateur pour l'enregistrer sous son nom, et n'est
  // gardé que le temps de le remettre. Écrit à neuf.
  // Story 5.2 — imprimer : le même fichier, ouvert seul dans un nouvel onglet (sans les menus ni les
  // boutons du service), d'où il s'imprime. L'onglet est ouvert au geste, avant la demande, pour que
  // le navigateur ne le prenne pas pour une fenêtre surgissante.
  // Story 5.3 — partager : le même fichier, remis au partage du téléphone (messagerie déjà utilisée
  // avec le client) ; un navigateur qui ne sait pas partager un fichier l'enregistre, et le dit.
  // Story 6.11 — les mêmes voies pour une facture émise (défaut N10) : `facture` au lieu de `devis`.
  import { client } from '../client';
  import { commun } from '../textes/identite';
  import { document as td, documentFacture } from '../textes/document';

  let { devis = '', facture = '' }: { devis?: string; facture?: string } = $props();
  const t = $derived(facture ? { ...td, ...documentFacture } : td);
  let erreur = $state<string | null>(null);
  let pret = $state<string | null>(null);
  let enCours = $state(false);
  let partage = $state(false);
  let enregistreFaute = $state<string | null>(null);

  /** Le nom donné par le service (`Content-Disposition`), sinon un nom générique. */
  function nomDuFichier(r: Response): string {
    const m = /filename="([A-Za-z0-9._-]+)"/.exec(r.headers.get('content-disposition') ?? '');
    return m ? m[1] : facture ? 'facture.pdf' : 'devis.pdf';
  }

  /** Le fichier du devis, ou `null` (l'erreur est dite). */
  async function fichier(): Promise<File | null> {
    try {
      const { data, error, response } = facture
        ? await client.GET('/api/v1/factures/{id}/fichier', { params: { path: { id: facture } }, parseAs: 'blob' })
        : await client.GET('/api/v1/devis/{id}/fichier', { params: { path: { id: devis } }, parseAs: 'blob' });
      if (data) return new File([data], nomDuFichier(response), { type: 'application/pdf' });
      if (response.status === 409) erreur = t.brouillon;
      else if (response.status === 422) erreur = (error as { message?: string } | undefined)?.message ?? t.trop;
      else if (response.status !== 401) erreur = commun.indisponible;
    } catch {
      erreur = commun.reseau;
    }
    return null;
  }

  /** Remet le fichier au navigateur, qui l'enregistre sous son nom ; rien n'est gardé ensuite. */
  function remettre(f: File) {
    const url = URL.createObjectURL(f);
    const a = Object.assign(window.document.createElement('a'), { href: url, download: f.name });
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 30_000);
  }

  async function imprimer() {
    if (enCours) return;
    const onglet = window.open('', '_blank');
    if (!onglet) {
      erreur = t.ouvertureBloquee;
      return;
    }
    enCours = true;
    erreur = null;
    pret = null;
    const f = await fichier();
    if (f) {
      const url = URL.createObjectURL(f);
      onglet.location.href = url;
      setTimeout(() => URL.revokeObjectURL(url), 60_000);
    } else onglet.close();
    enCours = false;
  }

  async function partager() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    pret = null;
    partage = false;
    const f = await fichier();
    if (f) {
      if (navigator.canShare?.({ files: [f] })) {
        try {
          await navigator.share({ files: [f], title: f.name });
          partage = true;
        } catch {
          // Partage refermé par le professionnel : rien à dire.
        }
      } else {
        remettre(f);
        enregistreFaute = f.name;
      }
    }
    enCours = false;
  }

  async function obtenir() {
    if (enCours) return;
    enCours = true;
    erreur = null;
    pret = null;
    enregistreFaute = null;
    const f = await fichier();
    if (f) {
      remettre(f);
      pret = f.name;
    }
    enCours = false;
  }
</script>

<section id="document-devis" aria-labelledby="titre-document">
  <h2 id="titre-document" class="titre-lignes">{t.titre}</h2>
  <p class="note">{t.explication}</p>
  {#if erreur}<p id="erreur-document" class="erreur" role="alert">{erreur}</p>{/if}
  {#if pret}<p id="document-pret" role="status">{t.obtenu(pret)}</p>{/if}
  {#if partage}<p id="document-partage" role="status">{t.partage}</p>{/if}
  {#if enregistreFaute}<p id="document-enregistre" class="information" role="status">{t.enregistre(enregistreFaute)}</p>{/if}
  <p class="gestes-ligne">
    <button id="obtenir-document" class="bouton" type="button" disabled={enCours} onclick={obtenir}>{enCours ? t.enCours : t.obtenir}</button>
    <button id="imprimer-document" class="geste" type="button" disabled={enCours} onclick={imprimer}>{t.imprimer}</button>
    <button id="partager-document" class="geste" type="button" disabled={enCours} onclick={partager}>{t.partager}</button>
  </p>
  <p class="note">{t.imprimerAide}</p>
</section>
