<script lang="ts">
  // Garde d'une page protégée (story 1.2) : la page ne se montre qu'à une session vivante ; sans
  // elle, renvoi à la connexion. Une page rendue par le retour en arrière du navigateur (cache de
  // pages) est cachée puis revérifiée : après une déconnexion, elle ne montre rien. Écrit à neuf.
  //
  // Stories 4.3, S2 et 4.10 (ADR-009, points 2 à 6) : la session lue en ligne fait du compte le compte
  // courant de ce téléphone (l'attente sur l'appareil ne montre et n'envoie que ses éléments), puis
  // l'appareil rejoue ce qui attend ; il le rejoue aussi au retour du réseau. Une déconnexion
  // confirmée sans réseau ferme la session dès que le réseau revient.
  import { onMount } from 'svelte';
  import { client } from '../client';
  import { deconnexionDue, marquerDeconnexion, rejouer, retenirLeCompte } from '../attente';

  // `auRetour` : la revérification au retour du réseau d'une page déjà affichée ; si le réseau
  // repart entre-temps, la page reste telle quelle (S6 : « la page déjà affichée reste »).
  async function verifier(auRetour = false) {
    try {
      const { data, response } = await client.GET('/api/v1/session');
      if (response.status === 401) {
        window.location.replace('/app/connexion/');
        return;
      }
      if (deconnexionDue()) {
        const { response: fin } = await client.DELETE('/api/v1/session');
        if (fin.status === 204 || fin.status === 401) marquerDeconnexion(false);
        window.location.replace('/app/connexion/');
        return;
      }
      delete document.body.dataset.ouverture;
      if (data?.adresse) {
        await retenirLeCompte(data.adresse);
        rejouer();
      }
    } catch {
      if (auRetour) return;
      // Sans réseau (story S6) : la coquille s'ouvre (ADR-009), sans aucune donnée. Le cookie
      // anti-falsification est posé avec la session et effacé à la déconnexion : sans lui, aucune
      // session n'est ouverte sur ce téléphone, et seule la page de connexion se montre. Sinon, la
      // page dit qu'il faut du réseau, et se relit d'elle-même quand il revient ; une page qui sert
      // sans réseau (4.3, S2, 4.10) se montre, et garde sa saisie au retour du réseau.
      if (deconnexionDue() || !document.cookie.split('; ').some((c) => c.startsWith('df_csrf='))) {
        window.location.replace('/app/connexion/');
        return;
      }
      document.body.dataset.ouverture = 'sansReseau' in document.body.dataset ? 'sans-reseau' : 'hors-reseau';
    }
    document.body.dataset.session = 'ouverte';
  }

  onMount(() => {
    verifier();
    const surRetour = (e: PageTransitionEvent) => {
      if (!e.persisted) return;
      delete document.body.dataset.session;
      verifier();
    };
    // Retour du réseau : une page ouverte sans réseau qui ne sert pas sans lui se relit ; toute autre
    // revérifie la session (sa saisie reste) et rejoue l'attente.
    const surReseau = () => (document.body.dataset.ouverture === 'hors-reseau' ? window.location.reload() : verifier(true));
    window.addEventListener('pageshow', surRetour);
    window.addEventListener('online', surReseau);
    return () => {
      window.removeEventListener('pageshow', surRetour);
      window.removeEventListener('online', surReseau);
    };
  });
</script>
