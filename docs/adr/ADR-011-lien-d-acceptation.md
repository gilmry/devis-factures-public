# ADR-011 — Lien d'acceptation avec code

- **Statut** : en deux parts
  - **Cadre : accepté.** Décidé par Gilles Maury le 2026-11-18 (registre, lignes Q5 et N3).
  - **Mécanisme : proposé** par l'Architecte le 2026-11-18. À valider par Gilles Maury avant la fabrication de la story 5.5.
- **Questions liées** : O4, O5
- **Fabrication** : après les stories de chiffrage et d'envoi d'un devis (amendements ci-dessous). *(Première rédaction : « après le comptable, le lien porte sur un devis envoyé, qui attend les points C7 à C9 » ; ces points s'appellent désormais M1 à M9 et ne sont plus en attente.)*
- **Amendée le 2026-11-18 (3)**, avec l'ADR-019 (lien de consultation d'une facture, FR-045) : le mécanisme de cette fiche sert aussi au lien de consultation, **sans le code**. La table est nommée : **`lien_document`**, créée par 5.5 avec une colonne `usage` (`acceptation`, `consultation`), un lien par document et par usage ; elle est **globale** (lue par l'empreinte avant de connaître le compte, comme `session` et `jeton_lien`), exception PRO1 avec cette raison. Les routes `/api/public/…` ne sont plus celles du seul lien d'acceptation : ce sont celles des deux liens. Le lien d'acceptation n'entre pas dans le message de remise d'un devis tant que la question de produit N14 (PRD § 12) n'est pas tranchée ; si elle l'était, le message ne pourrait porter qu'un lien **tiré à l'envoi**, qui remplacerait celui que le professionnel aurait déjà transmis (seule l'empreinte est gardée).
- **Amendée le 2026-11-18 (2)**, après le rapport de validation (point S9) : **redemander le lien d'un devis en tire un nouveau ; l'ancien cesse de valoir.** Seule l'empreinte du jeton est gardée : le service ne peut pas redonner le même lien. Le contenu que voit le client vient de l'instantané et du profil (ADR-016), plus d'un comptable. À la fermeture du compte, le lien cesse de valoir (ADR-017).
- **Amendée le 2026-11-18** : deux précisions venues de la reprise de Carnet (ADR-015), sans changer la proposition. (1) Carnet garde l'empreinte SHA-256 simple de ses secrets, ce qui suffit pour 32 octets tirés au hasard ; **un code à 6 chiffres n'a pas cette protection** : son empreinte doit être à clé ou lente, ou le code gardé avec son compteur d'essais seulement. À fixer à la fabrication de 5.5. (2) Le code part par la boîte d'envoi (ADR-010 amendée), avec tentative immédiate. Depuis O3, l'adresse du professionnel est toujours confirmée.
- **Amendée le 2026-11-18 (ADR-016, socle et profils par pays)** : la fabrication n'attend plus un comptable : elle dépend du profil du pays. Ce que voit le client est l'instantané du devis émis ; « après le comptable » se lit « après les stories de chiffrage et d'envoi ».

## Contexte

**Ce que le PO a décidé** : le client reçoit un **lien** ; il saisit un **code reçu par courriel** avant d'**accepter ou de refuser** le devis.

Le client n'a pas de compte. C'est le seul endroit du service ouvert à quelqu'un qui ne s'est pas identifié : il doit ne rien montrer d'autre que ce devis, et résister aux essais au hasard.

Cette fiche est écrite maintenant pour que la première tranche ne ferme aucune porte ; rien n'en est fabriqué avant le comptable.

## Décision proposée (mécanisme)

- **Le lien** porte un jeton de 32 octets tiré au hasard, placé **après le `#`** de l'adresse : il n'est pas envoyé au serveur avec la page, n'apparaît dans aucun journal et n'est pas transmis à un autre site. L'îlot de la page le lit et l'envoie dans le corps d'une requête. Seule son **empreinte** est en base.
- **Le code** : 6 chiffres, envoyé à l'adresse électronique du client **telle que le devis l'a figée à l'envoi** ; valable quelques minutes ; nombre d'essais limité, compté en base ; gardé sous forme d'empreinte. Trop d'essais : il faut redemander un code ; les demandes de code sont elles-mêmes comptées.
- **La réponse** est une transition du devis, appliquée une seule fois par une écriture conditionnelle : « envoyé → accepté » ou « envoyé → refusé ». Si le client et le professionnel répondent au même instant, une seule réponse est retenue ; l'autre voit l'état.
- Le module `remise` vérifie le lien et le code ; le module `devis` reste seul maître de ses transitions.
- Le client ne voit que **l'instantané de ce devis**. Les routes du lien (`/api/public/…`) ne renvoient aucun identifiant d'autre chose et ont leurs propres limites.
- **Trace gardée** : moment, voie (lien), adresse à laquelle le code a été envoyé, sens de la réponse.
- Le lien cesse de fonctionner quand le devis n'est plus « envoyé », et quand le professionnel le retire.
- La page du lien est une page statique légère, dans la langue du service, avec la même CSP.

## Alternatives écartées

- **Lien seul, sans code** : écartée par le PO (N3) ; quiconque reçoit le lien transféré pourrait répondre.
- **Compte pour le client** : hors périmètre ; trop lourd pour une seule réponse.
- **Code par SMS** : un prestataire, un coût par message et un flux externe de plus ; hors de la décision du PO. Voir la question O4.
- **Jeton dans le chemin ou les paramètres de l'adresse** : il finirait dans les journaux et l'historique.
- **Signature électronique** : sans décision sur la valeur attendue de l'acceptation (question O5, aussi pour le comptable), rien ne la justifie.

## Conséquences

- **Question O4** : un client **sans adresse électronique** ne peut pas répondre par le lien. Le professionnel note alors lui-même la réponse (FR-037). À confirmer par le porteur du projet pour le Niger.
- **Question O5**, ouverte, sans effet sur la première tranche : le client voit-il le devis avant de saisir le code ; jusqu'à quand le lien fonctionne ; quelle valeur a une acceptation donnée ainsi.
- Dépend d'ADR-010 (envoi du code) : même prestataire, même garde-fou d'adresse confirmée.
- Le contenu de ce que voit le client (sommes, mentions) vient de l'instantané du devis et du profil du pays (ADR-016) ; la page n'en dessine pas d'autre.
- La story 5.5 perd l'étiquette `[ATTEND PO : N3]` et reste en attente du comptable.
