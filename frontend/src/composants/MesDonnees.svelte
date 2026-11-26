<script lang="ts">
  // Story 1.5 (FR-005) — « Mes données », depuis « Mon compte » : récupérer une copie structurée de
  // toutes ses données, une archive ZIP que le service produit à la demande (ADR-018). La copie passe
  // par le client généré (R1) et n'est dite prête qu'une fois **reçue en entier** : une coupure du
  // réseau en cours de route le dit (« pas complète »), jamais « prête ». Rien n'est gardé ensuite.
  // Écrit à neuf.
  import { client } from '../client';
  import { commun, mesDonnees as t } from '../textes/identite';

  let etat = $state<'repos' | 'en_cours' | 'prete' | 'interrompue' | 'indisponible'>('repos');
  let nom = $state('');

  /** Le nom donné par le service (`Content-Disposition`), sinon un nom générique. */
  function nomDuFichier(r: Response): string {
    const m = /filename="([A-Za-z0-9._-]+)"/.exec(r.headers.get('content-disposition') ?? '');
    return m ? m[1] : 'copie-donnees.zip';
  }

  /** Remet l'archive au navigateur, qui l'enregistre sous son nom ; rien n'est gardé ensuite. */
  function remettre(f: File) {
    const url = URL.createObjectURL(f);
    const a = Object.assign(window.document.createElement('a'), { href: url, download: f.name });
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 30_000);
  }

  async function recuperer() {
    if (etat === 'en_cours') return;
    etat = 'en_cours';
    try {
      const { data, response } = await client.GET('/api/v1/compte/copie', { parseAs: 'blob' });
      // `data` n'existe qu'une fois le corps reçu en entier : une coupure en cours de route lève une
      // erreur (le navigateur sait la taille ou la fin attendue), jamais une copie « prête ».
      if (data && data.size > 0) {
        nom = nomDuFichier(response);
        remettre(new File([data], nom, { type: 'application/zip' }));
        etat = 'prete';
      } else if (response.ok) {
        etat = 'interrompue';
      } else {
        etat = response.status === 401 ? 'repos' : 'indisponible';
      }
    } catch {
      etat = 'interrompue';
    }
  }
</script>

<section id="mes-donnees" aria-labelledby="titre-mes-donnees">
  <h2 id="titre-mes-donnees">{t.titre}</h2>
  <p>{t.intro}</p>
  <button id="recuperer-copie" class="bouton" type="button" onclick={recuperer} disabled={etat === 'en_cours'}>{t.bouton}</button>
  {#if etat === 'en_cours'}<p id="copie-en-cours" class="information" role="status">{t.enCours}</p>{/if}
  {#if etat === 'prete'}<p id="copie-prete" class="information" role="status">{t.prete(nom)}</p>{/if}
  {#if etat === 'interrompue'}<p id="copie-interrompue" class="erreur" role="alert">{t.interrompue}</p>{/if}
  {#if etat === 'indisponible'}<p id="copie-indisponible" class="erreur" role="alert">{commun.indisponible}</p>{/if}
</section>

<style>
  /* Un titre de section sous celui de la page, à sa mesure (téléphone d'abord). */
  h2 { font-size: 1.125rem; margin: 1.5rem 0 0; }
</style>
