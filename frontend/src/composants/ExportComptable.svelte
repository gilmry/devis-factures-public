<script lang="ts">
  // Story 7.5 (FR-063, ADR-020) — la page « Export pour le comptable » (`/app/factures/export-comptable/`) :
  // choisir une période, recevoir l'archive que le service produit à la demande (tableau et fichiers
  // PDF). L'écran ne calcule rien et ne lit pas l'archive : il la remet au navigateur, et ne la dit
  // prête qu'une fois **reçue en entier** (comme la copie des données, 1.5). Une période refusée est
  // dite avec les mots du service. Par défaut : le mois précédent, entier.
  import { client, messageErreur } from '../client';
  import { exportComptable as t } from '../textes/factures';

  const deux = (n: number) => String(n).padStart(2, '0');
  const iso = (d: Date) => `${d.getFullYear()}-${deux(d.getMonth() + 1)}-${deux(d.getDate())}`;
  const ici = new Date();
  let du = $state(iso(new Date(ici.getFullYear(), ici.getMonth() - 1, 1)));
  let au = $state(iso(new Date(ici.getFullYear(), ici.getMonth(), 0)));
  let etat = $state<'repos' | 'en_cours' | 'pret' | 'interrompu' | 'erreur'>('repos');
  let nom = $state('');
  let erreur = $state<string | null>(null);

  /** Le nom donné par le service (`Content-Disposition`), sinon celui que la période donne. */
  function nomDuFichier(r: Response): string {
    const m = /filename="([A-Za-z0-9._-]+)"/.exec(r.headers.get('content-disposition') ?? '');
    return m ? m[1] : `export-comptable-${du}-${au}.zip`;
  }

  /** Remet l'archive au navigateur, qui l'enregistre sous son nom ; rien n'est gardé ensuite. */
  function remettre(f: File) {
    const url = URL.createObjectURL(f);
    const a = Object.assign(window.document.createElement('a'), { href: url, download: f.name });
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 30_000);
  }

  async function exporter(e: SubmitEvent) {
    e.preventDefault();
    if (etat === 'en_cours') return;
    etat = 'en_cours';
    erreur = null;
    try {
      const { data, error, response } = await client.GET('/api/v1/export-comptable', { params: { query: { du, au } }, parseAs: 'blob' });
      if (data && response.ok && (data as Blob).size > 0) {
        nom = nomDuFichier(response);
        remettre(new File([data as Blob], nom, { type: 'application/zip' }));
        etat = 'pret';
      } else if (response.ok) {
        etat = 'interrompu';
      } else if (response.status === 401) {
        etat = 'repos';
      } else {
        erreur = messageErreur(error, response.status);
        etat = 'erreur';
      }
    } catch {
      etat = 'interrompu';
    }
  }
</script>

<section id="export-comptable" data-etat={etat}>
  <p class="note">{t.explication}</p>
  <form class="formulaire" onsubmit={exporter} novalidate>
    <label for="export-du">{t.du}</label>
    <input id="export-du" type="date" bind:value={du} required />
    <label for="export-au">{t.au}</label>
    <input id="export-au" type="date" bind:value={au} required />
    <p class="note">{t.regle}</p>
    <button id="exporter-periode" class="bouton" type="submit" disabled={etat === 'en_cours'}>{t.bouton}</button>
  </form>
  {#if etat === 'en_cours'}<p id="export-en-cours" class="information" role="status">{t.enCours}</p>{/if}
  {#if etat === 'pret'}<p id="export-pret" class="information" role="status">{t.pret(nom)}</p>{/if}
  {#if etat === 'interrompu'}<p id="export-interrompu" class="erreur" role="alert">{t.interrompu}</p>{/if}
  {#if etat === 'erreur' && erreur}<p id="export-erreur" class="erreur" role="alert">{erreur}</p>{/if}
  <p><a id="retour-liste" class="lien-secondaire" href="/app/factures/">{t.retour}</a></p>
</section>
