// Scénario k6 du banc de montée en charge (harness/charge/charge.sh, qui seul le lance).
// Deux modes (DF_CHARGE_MODE) :
//   - preparer : chaque compte fictif décrit son entreprise et choisit pays et régime (premier
//     profil livré, premier régime sous lequel une ligne porte un traitement : lus de l'API, aucun
//     pays écrit ici). Hors mesure.
//   - charge   : DF_CHARGE_VUS utilisateurs simultanés, un compte chacun ; chaque itération est UNE
//     VISITE d'un utilisateur : connexion, accueil, liste des clients, nouveau client, nouveau devis
//     chiffré relu avec ses montants, envoi (émission), suivi, fichier PDF du devis émis, déconnexion.
//     Entre deux écrans, l'utilisateur réfléchit (DF_CHARGE_PENSEE_MIN à _MAX secondes).
// Critère (seuils, écrits d'avance dans charge.sh) : p95 hors PDF, p95 du PDF, taux d'erreur.
import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate } from 'k6/metrics';
import exec from 'k6/execution';

const BASE = 'http://127.0.0.1:8080/api/v1';
const MODE = __ENV.DF_CHARGE_MODE;
const VUS = parseInt(__ENV.DF_CHARGE_VUS, 10);
const MDP = __ENV.DF_CHARGE_MDP;
const PENSEE_MIN = parseFloat(__ENV.DF_CHARGE_PENSEE_MIN || '2');
const PENSEE_MAX = parseFloat(__ENV.DF_CHARGE_PENSEE_MAX || '5');
const COMPTES = open('/sortie/comptes.txt').split('\n').filter((l) => l.endsWith('@parcours.invalid'));
const ETAPES = ['connexion', 'accueil', 'clients', 'client_creer', 'devis_creer', 'devis_lire', 'envoi', 'suivi', 'pdf', 'deconnexion'];

// Une erreur = une réponse au code inattendu, ou un PDF qui n'en est pas un.
const erreurs = new Rate('erreurs');

const seuils = {
  'http_req_duration{type:courant}': [`p(95)<${__ENV.DF_CHARGE_P95_COURANT_MS}`],
  'http_req_duration{type:pdf}': [`p(95)<${__ENV.DF_CHARGE_P95_PDF_MS}`],
  erreurs: [`rate<${__ENV.DF_CHARGE_ERREURS_MAX}`],
};
// Un seuil par étape, toujours tenu : il fait seulement paraître l'étape dans le résumé.
for (const e of ETAPES) seuils[`http_req_duration{etape:${e}}`] = ['max>=0'];
for (const e of ETAPES) seuils[`erreurs{etape:${e}}`] = ['rate>=0'];

export const options = MODE === 'preparer'
  ? { scenarios: { preparer: { executor: 'shared-iterations', vus: Math.min(10, VUS), iterations: VUS, maxDuration: '10m' } }, summaryTrendStats: ['med', 'p(95)', 'max'] }
  : {
      scenarios: {
        charge: {
          executor: 'ramping-vus', startVUs: 0, gracefulRampDown: '30s',
          stages: [{ duration: __ENV.DF_CHARGE_MONTEE, target: VUS }, { duration: __ENV.DF_CHARGE_DUREE, target: VUS }],
        },
      },
      thresholds: seuils,
      summaryTrendStats: ['avg', 'med', 'p(95)', 'p(99)', 'max', 'count'],
      setupTimeout: '60s',
    };

function uuid() {
  // Identifiant au format UUID v4, tiré au hasard (les identifiants sont choisis par le client).
  const h = '0123456789abcdef';
  let s = '';
  for (let i = 0; i < 32; i++) s += h[Math.floor(Math.random() * 16)];
  return `${s.slice(0, 8)}-${s.slice(8, 12)}-4${s.slice(13, 16)}-${h[8 + Math.floor(Math.random() * 4)]}${s.slice(17, 20)}-${s.slice(20, 32)}`;
}
function penser() { sleep(PENSEE_MIN + Math.random() * (PENSEE_MAX - PENSEE_MIN)); }
function csrf() {
  const c = http.cookieJar().cookiesForURL(BASE).df_csrf;
  return c && c.length ? c[0] : '';
}
function ecrire(methode, chemin, corps, etape) {
  return http.request(methode, BASE + chemin, corps === null ? null : JSON.stringify(corps), {
    headers: { 'Content-Type': 'application/json', 'X-DF-CSRF': csrf() },
    tags: { etape, type: etape === 'pdf' ? 'pdf' : 'courant', name: etape },
  });
}
function lire(chemin, etape) {
  return http.get(BASE + chemin, { tags: { etape, type: etape === 'pdf' ? 'pdf' : 'courant', name: etape } });
}
function attendu(r, code, etape, extra) {
  const ok = r.status === code && (extra ? extra(r) : true);
  check(r, { [`${etape} ${code}`]: () => ok }, { etape });
  erreurs.add(!ok, { etape });
  return ok;
}
function connecter(adresse, etape) {
  http.cookieJar().clear(BASE);
  const r = ecrire('POST', '/session', { adresse, mot_de_passe: MDP }, etape);
  return attendu(r, 200, etape);
}

// Règle des lignes du profil choisi à la préparation (la même pour tous les comptes) : monnaie et
// traitement d'une ligne, lus de l'API.
export function setup() {
  if (MODE !== 'charge') return {};
  if (COMPTES.length < VUS) throw new Error(`comptes fictifs : ${COMPTES.length} pour ${VUS} utilisateurs`);
  if (!connecter(COMPTES[0], 'preparation')) throw new Error('connexion du compte 0 refusée');
  const regle = lire('/entreprise/regle-des-lignes', 'preparation').json();
  ecrire('DELETE', '/session', null, 'preparation');
  return { monnaie: regle.monnaie.code, traitement: regle.impose ? null : regle.traitements[0].id };
}

function preparer() {
  // shared-iterations : numéro d'itération dans le passage, de 0 à VUS-1.
  const adresse = COMPTES[exec.scenario.iterationInTest];
  if (!connecter(adresse, 'preparation')) throw new Error(`connexion refusée : ${adresse}`);
  attendu(ecrire('PUT', '/entreprise', { nom: 'Atelier du banc de charge', ville: 'Ville d’essai' }, 'preparation'), 200, 'preparation');
  const profil = lire('/profils', 'preparation').json().profils[0];
  let version = lire('/entreprise/pays-et-regime', 'preparation').json().version || 1;
  for (const regime of profil.regimes) {
    const r = ecrire('PUT', '/entreprise/pays-et-regime', { version, pays: profil.code, regime: regime.id, declarations: [] }, 'preparation');
    if (!attendu(r, 200, 'preparation')) throw new Error(`réglage refusé (${r.status}) : ${r.body}`);
    version = r.json().version;
    const regle = lire('/entreprise/regle-des-lignes', 'preparation').json();
    if (regle.impose || regle.traitements.length) break;
  }
  ecrire('DELETE', '/session', null, 'preparation');
}

function visite(regle) {
  const adresse = COMPTES[(__VU - 1) % COMPTES.length];
  if (!connecter(adresse, 'connexion')) { penser(); return; }
  penser();
  attendu(lire('/accueil', 'accueil'), 200, 'accueil');
  penser();
  attendu(lire('/clients', 'clients'), 200, 'clients');
  penser();
  const client = uuid();
  attendu(ecrire('POST', '/clients', { id: client, nom: `Client ${client.slice(0, 8)}`, type: 'particulier', telephone: '00 11 22 33' }, 'client_creer'), 201, 'client_creer');
  penser();
  const devis = uuid();
  const prix = (montant) => ({ montant, monnaie: regle.monnaie });
  const lignes = [
    { designation: 'Pose de carrelage', quantite: '12,5', unite: 'm²', prix_unitaire: prix('1500'), traitement: regle.traitement },
    { designation: 'Fourniture', quantite: '3', prix_unitaire: prix('8000'), traitement: regle.traitement },
  ];
  const cree = attendu(ecrire('POST', '/devis', { id: devis, client_id: client, validite: '2099-12-31', lignes }, 'devis_creer'), 201, 'devis_creer');
  // Le devis relu, avec ses montants calculés par le service.
  attendu(lire(`/devis/${devis}`, 'devis_lire'), 200, 'devis_lire', (r) => r.json().montants !== null);
  penser();
  const envoye = cree && attendu(ecrire('POST', `/devis/${devis}/envoi`, { version: 1 }, 'envoi'), 200, 'envoi');
  penser();
  attendu(lire('/documents', 'suivi'), 200, 'suivi');
  penser();
  if (envoye) {
    attendu(lire(`/devis/${devis}/fichier`, 'pdf'), 200, 'pdf', (r) => r.body && r.body.length > 4 && String(r.body).startsWith('%PDF'));
    penser();
  }
  attendu(ecrire('DELETE', '/session', null, 'deconnexion'), 204, 'deconnexion');
  penser();
}

export default function (regle) {
  if (MODE === 'preparer') preparer();
  else visite(regle);
}

export function handleSummary(data) {
  return __ENV.DF_CHARGE_RESUME ? { [__ENV.DF_CHARGE_RESUME]: JSON.stringify(data) } : {};
}
