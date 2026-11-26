// Seul point d'accès réseau des écrans : client typé généré depuis openapi/api.json (ADR-007).
// Aucune adresse d'API écrite à la main ailleurs ; le contrôle R1 de `verify` refuse tout autre
// appel réseau (`fetch(`, `XMLHttpRequest`) dans les écrans.
//
// Repris de Carnet (`frontend/src/client.ts`, commit 0599224c, licence MIT, AVIS-TIERS.md),
// réduit : sans le jeton de service en mémoire de page (ADR-015, point 3) ; la double soumission
// anti-falsification reste (cookie lisible recopié dans un en-tête sur toute écriture, S0.8) ;
// noms du cookie et de l'en-tête propres au projet.
import createClient, { type Middleware } from 'openapi-fetch';
import type { paths } from './genere/api';

export const client = createClient<paths>({ baseUrl: '/' });

function lireCookie(nom: string): string | null {
  const ligne = document.cookie.split('; ').find((c) => c.startsWith(`${nom}=`));
  return ligne ? decodeURIComponent(ligne.slice(nom.length + 1)) : null;
}

const antiFalsification: Middleware = {
  async onRequest({ request }) {
    if (!['GET', 'HEAD', 'OPTIONS'].includes(request.method)) {
      const jeton = lireCookie('df_csrf');
      if (jeton) request.headers.set('X-DF-CSRF', jeton);
    }
    return request;
  },
};

// Story 1.2 : une session qui prend fin pendant l'usage d'une page protégée (vérifiée à son ouverture,
// `data-session="ouverte"`) renvoie à la connexion, qui le dit ; rien n'a été enregistré à moitié.
const sessionClose: Middleware = {
  async onResponse({ response }) {
    if (response.status === 401 && document.body.dataset.session === 'ouverte') {
      window.location.replace('/app/connexion/?fin=session');
    }
    return response;
  },
};

client.use(antiFalsification);
client.use(sessionClose);

/** Message à montrer pour une erreur du service : ses détails, sinon son message (enveloppe unique, S0.5). */
export function messageErreur(erreur: unknown, statut?: number): string {
  const e = erreur as { message?: string; details?: string[] } | null | undefined;
  if (Array.isArray(e?.details) && e.details.length) return e.details.join(' ');
  return e?.message ?? (statut ? `HTTP ${statut}` : 'Erreur');
}
