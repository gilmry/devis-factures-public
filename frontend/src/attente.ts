// L'attente sur l'appareil (stories 4.3, S2 et 4.10 ; ADR-009, points 2 à 6) : les créations faites
// sans réseau (brouillon de devis, fiche client), gardées sur ce téléphone (IndexedDB) jusqu'au retour
// du réseau, puis **rejouées par l'appareil** par le client unique (`client.ts`) : aucune autre voie
// vers le service. Écrit à neuf : ni le kit ni Carnet n'en ont.
//
// - Chaque élément porte le compte qui l'a créé (une empreinte de son adresse, jamais l'adresse), son
//   propre identifiant (tiré par l'appareil : la création est rejouable, une coupure pendant l'envoi
//   ne fait jamais de doublon) et son état : « pas encore en ligne » ou « refusé », avec le motif.
// - Le compte courant est celui de la dernière session lue en ligne (`retenirLeCompte`, appelé par la
//   garde) ; un élément d'un autre compte n'est ni montré ni envoyé.
// - Rien de ce qui est en ligne n'est gardé ici : ni liste de clients, ni monnaie, ni montant. Un prix
//   saisi sans réseau est gardé tel que tapé ; la monnaie du compte est lue au rejeu (le service la
//   donne), jamais supposée.
// - Un refus du service (saisie, conflit, client archivé) laisse l'élément sur l'appareil, avec son motif ; une session
//   échue ou un réseau absent le laisse en attente (il part après reconnexion, au retour du réseau).
import { client, messageErreur } from './client';
import type { components } from './genere/api';
import { attente as t } from './textes/attente';

export type Sorte = 'devis' | 'client';
export type Element = {
  id: string;
  compte: string;
  sorte: Sorte;
  /** La création, sans son identifiant : rejouée telle quelle. */
  corps: Record<string, unknown>;
  /** Ce qui le nomme à l'écran (nom du client, première désignation). */
  resume: string;
  etat: 'attente' | 'refuse';
  motif?: string;
};

const BASE = 'df-attente';
const TABLE = 'elements';
const CLE_COMPTE = 'df-compte';
const CLE_DECONNEXION = 'df-deconnexion-due';
const EVENEMENT = 'df-attente';

function ouvrir(): Promise<IDBDatabase> {
  return new Promise((ok, ko) => {
    const r = indexedDB.open(BASE, 1);
    r.onupgradeneeded = () => r.result.createObjectStore(TABLE, { keyPath: 'id' });
    r.onsuccess = () => ok(r.result);
    r.onerror = () => ko(r.error);
  });
}

async function operation<T>(mode: IDBTransactionMode, faire: (s: IDBObjectStore) => IDBRequest<T> | null): Promise<T | undefined> {
  const db = await ouvrir();
  try {
    return await new Promise<T | undefined>((ok, ko) => {
      const tx = db.transaction(TABLE, mode);
      const r = faire(tx.objectStore(TABLE));
      tx.oncomplete = () => ok(r?.result);
      tx.onerror = () => ko(tx.error);
      tx.onabort = () => ko(tx.error ?? new Error('transaction abandonnée'));
    });
  } finally {
    db.close();
  }
}

const prevenir = () => window.dispatchEvent(new Event(EVENEMENT));

/** S'abonner aux changements de l'attente (un élément gardé, parti, refusé, effacé). */
export function suivre(rappel: () => void): () => void {
  window.addEventListener(EVENEMENT, rappel);
  return () => window.removeEventListener(EVENEMENT, rappel);
}

/** Le compte courant de ce téléphone (empreinte), ou rien après une déconnexion. */
export function compteCourant(): string | null {
  try {
    return localStorage.getItem(CLE_COMPTE);
  } catch {
    return null;
  }
}

/** Retenir le compte de la session lue en ligne (la garde) : l'empreinte de son adresse. */
export async function retenirLeCompte(adresse: string): Promise<string> {
  const octets = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(adresse.trim().toLowerCase())));
  const empreinte = Array.from(octets, (o) => o.toString(16).padStart(2, '0')).join('');
  try {
    if (localStorage.getItem(CLE_COMPTE) !== empreinte) {
      localStorage.setItem(CLE_COMPTE, empreinte);
      prevenir();
    }
  } catch {
    // Stockage refusé : rien ne se garde sur ce téléphone, rien n'est montré.
  }
  return empreinte;
}

/** Les éléments du compte courant (aucun sans compte connu). */
export async function elements(sorte?: Sorte): Promise<Element[]> {
  const compte = compteCourant();
  if (!compte) return [];
  try {
    const tous = (await operation<Element[]>('readonly', (s) => s.getAll())) ?? [];
    return tous.filter((e) => e.compte === compte && (!sorte || e.sorte === sorte));
  } catch {
    return [];
  }
}

/** Garder une création sur ce téléphone, pour le compte courant. Échoue (mémoire pleine, stockage
 *  refusé, compte inconnu) : l'appelant le dit aussitôt, rien n'est donné pour gardé. */
export async function garder(sorte: Sorte, id: string, corps: Record<string, unknown>, resume: string): Promise<void> {
  const compte = compteCourant();
  if (!compte) throw new Error('compte inconnu sur ce téléphone');
  const element: Element = { id, compte, sorte, corps, resume, etat: 'attente' };
  await operation('readwrite', (s) => s.put(element));
  // Le navigateur peut vider son stockage (ADR-009, « Limite du navigateur ») : on demande qu'il le
  // garde ; un refus n'empêche rien.
  navigator.storage?.persist?.().catch(() => false);
  prevenir();
}

/** Retirer un élément de ce téléphone (refusé que le professionnel abandonne). */
export async function retirer(id: string): Promise<void> {
  const compte = compteCourant();
  await operation('readwrite', (s) => {
    const r = s.get(id);
    r.onsuccess = () => { if (r.result && r.result.compte === compte) s.delete(id); };
    return null;
  });
  prevenir();
}

/** Story 4.10 : effacer de ce téléphone tous les éléments du compte courant, puis l'oublier. */
export async function effacerLeCompte(): Promise<void> {
  const compte = compteCourant();
  if (compte) {
    await operation('readwrite', (s) => {
      const r = s.getAll();
      r.onsuccess = () => { for (const e of r.result as Element[]) if (e.compte === compte) s.delete(e.id); };
      return null;
    });
  }
  oublierLeCompte();
}

/** Oublier le compte courant (déconnexion) : ses éléments restent, ni montrés ni envoyés. */
export function oublierLeCompte(): void {
  try {
    localStorage.removeItem(CLE_COMPTE);
  } catch {
    // rien à oublier
  }
  prevenir();
}

/** Story 4.10 : une déconnexion confirmée sans réseau ; la session se ferme au retour du réseau. */
export function deconnexionDue(): boolean {
  try {
    return localStorage.getItem(CLE_DECONNEXION) === '1';
  } catch {
    return false;
  }
}
export function marquerDeconnexion(due: boolean): void {
  try {
    if (due) localStorage.setItem(CLE_DECONNEXION, '1');
    else localStorage.removeItem(CLE_DECONNEXION);
  } catch {
    // stockage refusé : la session se ferme par « Mon compte », en ligne
  }
}

async function marquer(e: Element, motif: string): Promise<void> {
  await operation('readwrite', (s) => s.put({ ...e, etat: 'refuse', motif }));
}

async function supprimer(id: string): Promise<void> {
  await operation('readwrite', (s) => s.delete(id));
}

type Ligne = { prix_unitaire?: { montant: string; monnaie?: string } | null; remise?: { montant: string; monnaie?: string } | null } & Record<string, unknown>;

/** La monnaie du compte, lue au service (jamais gardée) : posée sur les prix saisis sans réseau. */
async function avecLaMonnaie(corps: Record<string, unknown>): Promise<Record<string, unknown> | string> {
  const lignes = (corps.lignes as Ligne[] | undefined) ?? [];
  const sansMonnaie = lignes.some((l) => (l.prix_unitaire && !l.prix_unitaire.monnaie) || (l.remise && !l.remise.monnaie));
  if (!sansMonnaie) return corps;
  const { data } = await client.GET('/api/v1/entreprise/regle-des-lignes');
  const code = data?.monnaie?.code;
  if (!code) return t.sansPays;
  const poser = (m: Ligne['prix_unitaire']) => (m ? { montant: m.montant, monnaie: m.monnaie ?? code } : null);
  return { ...corps, lignes: lignes.map((l) => ({ ...l, prix_unitaire: poser(l.prix_unitaire), remise: poser(l.remise) })) };
}

let enCours: Promise<void> | null = null;

/** Rejouer l'attente du compte courant (le réseau est là, la session lue). Un seul rejeu à la fois ;
 *  chaque élément part une fois, dans n'importe quel ordre (rien ne cite rien). */
export function rejouer(): Promise<void> {
  enCours ??= (async () => {
    try {
      for (const e of await elements()) {
        if (e.etat !== 'attente') continue;
        let reponse: Response;
        let erreur: unknown;
        try {
          if (e.sorte === 'client') {
            ({ response: reponse, error: erreur } = await client.POST('/api/v1/clients', { body: { ...(e.corps as Omit<components['schemas']['ClientCreer'], 'id'>), id: e.id } }));
          } else {
            const corps = await avecLaMonnaie(e.corps);
            if (typeof corps === 'string') {
              await marquer(e, corps);
              continue;
            }
            ({ response: reponse, error: erreur } = await client.POST('/api/v1/devis', { body: { ...(corps as Omit<components['schemas']['BrouillonCreer'], 'id'>), id: e.id } }));
          }
        } catch {
          // Plus de réseau, ou une réponse perdue en chemin : la suite partira au prochain retour du
          // réseau ; s'il est toujours là, l'appareil réessaie un peu plus tard (même corps, même
          // identifiant : rien ne se crée deux fois).
          if (navigator.onLine) setTimeout(() => void rejouer(), 3000);
          return;
        }
        if (reponse.ok) await supprimer(e.id);
        // 422 (story 3.7) : le client du brouillon a été archivé depuis ; le service dit pourquoi.
        else if (reponse.status === 400 || reponse.status === 422) await marquer(e, messageErreur(erreur, reponse.status));
        else if (reponse.status === 409) await marquer(e, e.sorte === 'devis' ? t.dejaLaDevis : t.dejaLaClient);
        else if (reponse.status === 404) await marquer(e, t.clientIntrouvable);
        else {
          // Session échue (401) : l'élément attend la reconnexion. Service indisponible : réessai.
          if (reponse.status !== 401 && navigator.onLine) setTimeout(() => void rejouer(), 3000);
          return;
        }
      }
    } finally {
      enCours = null;
      prevenir();
    }
  })();
  return enCours;
}
