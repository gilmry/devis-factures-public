//! Avoirs (stories 6.5, 6.4), SQL écrit à la main (ADR-006) : aucune table nouvelle. Un avoir est un
//! document émis (`document_emis`, type `avoir`) qui cite sa facture (`document_origine`, migration
//! 0300) ; l'index de la migration 1100 les retrouve. La facture et ses avoirs sont relus de leurs
//! instantanés (G4 : rien n'est recalculé). L'émission : **une** transaction du propriétaire (S0.9),
//! la facture verrouillée (`brouillon_facture … FOR UPDATE`, le verrou que prend aussi un paiement),
//! ses avoirs relus sous ce verrou et donnés au cœur, puis le corps de l'émission de S0.19
//! (`emission::emettre_dans`) dans la même transaction.
use coeur::calcul::{ExclusionDeclaree, Parties, SorteExclusion};
use coeur::commun::{DateCalendaire, Identifiant, QuantiteExacte};
use coeur::emission::{ArrondiScelle, ClientEmis, PrelevementScelle, TaxeScellee, TypeDocument};
use domaine::avoirs::{AvoirLu, DepotAvoirs, FactureACorriger, FactureOrigine, FacturePourAvoir, IssueAvoir, LigneCreditee, LigneOrigine, MontantsScelles};
use domaine::emission::{DocumentEmis, RefusEmission};
use domaine::factures::EtatDeLaFacture;
use domaine::logo::Logo;
use domaine::RepoError;
use serde_json::Value;
use sqlx::{PgConnection, PgPool};

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

pub struct DepotAvoirsSqlx {
    pool: PgPool,
}

impl DepotAvoirsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn uuid(s: &str) -> Option<String> {
    uuid::Uuid::parse_str(s).ok().map(|u| u.to_string())
}

fn texte(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}

fn prelevements(v: &Value) -> Option<Vec<PrelevementScelle>> {
    v.as_array()?
        .iter()
        .map(|p| Some(PrelevementScelle { id: texte(&p["id"])?, libelle: texte(&p["libelle"])?, assiette: p["assiette"].as_i64()?, taux: texte(&p["taux"]), montant: p["montant"].as_i64()? }))
        .collect()
}

/// Le bloc `montants` d'un instantané, relu tel quel.
pub fn montants_de(m: &Value) -> Option<MontantsScelles> {
    Some(MontantsScelles {
        monnaie: texte(&m["monnaie"])?,
        decimales: u8::try_from(m["decimales"].as_i64()?).ok()?,
        nets: m["nets"].as_array()?.iter().map(Value::as_i64).collect::<Option<_>>()?,
        total_hors_taxe: m["total_hors_taxe"].as_i64()?,
        taxes: m["taxes"]
            .as_array()?
            .iter()
            .map(|t| Some(TaxeScellee { traitement: texte(&t["traitement"])?, base: t["base"].as_i64()?, taux: texte(&t["taux"]), taxe: t["taxe"].as_i64() }))
            .collect::<Option<_>>()?,
        total_toutes_taxes: m["total_toutes_taxes"].as_i64(),
        ajoutes_au_du: prelevements(&m["ajoutes_au_du"])?,
        total_du: m["total_du"].as_i64(),
        retenues: prelevements(&m["retenues"])?,
        net_a_payer: m["net_a_payer"].as_i64(),
        arrondi_especes: m["arrondi_especes"].as_i64()?,
        arrondi: m["arrondi"]
            .as_array()?
            .iter()
            .map(|e| Some(ArrondiScelle { element: texte(&e["element"])?, valeur: texte(&e["valeur"])?, provenance: texte(&e["provenance"])? }))
            .collect::<Option<_>>()?,
        non_calcule: m["non_calcule"].as_array()?.iter().map(texte).collect::<Option<_>>()?,
    })
}

fn champs(v: &Value) -> Option<Vec<(String, String)>> {
    v.as_array()?.iter().map(|c| Some((texte(&c[0])?, texte(&c[1])?))).collect()
}

fn textes(v: &Value) -> Vec<String> {
    v.as_array().map(|l| l.iter().filter_map(texte).collect()).unwrap_or_default()
}

/// La référence visible d'un instantané (préfixe et rang) ; sans numéro : `None`.
pub fn reference_de(i: &Value) -> Option<String> {
    let n = &i["numero"];
    texte(&n["reference"]).or_else(|| Some(crate::envoi::reference(n["serie"].as_str()?, u64::try_from(n["rang"].as_i64()?).ok()?)))
}

/// La facture d'origine relue de son instantané.
pub fn origine_de(id: &str, i: &Value) -> Option<FactureOrigine> {
    let p = &i["parties"];
    let parties = Parties {
        regime: texte(&p["regime"])?,
        declarations_emetteur: textes(&p["declarations_emetteur"]),
        qualites_client: textes(&p["qualites_client"]),
        identifiants_client: textes(&p["identifiants_client"]),
        exclusions: p["exclusions"]
            .as_array()
            .map(|l| l.iter().map(|e| Some(ExclusionDeclaree { prelevement: texte(&e["prelevement"])?, sorte: SorteExclusion::depuis_cle(e["sorte"].as_str()?)? })).collect::<Option<Vec<_>>>())
            .unwrap_or(Some(Vec::new()))?,
    };
    let client = match &p["client"] {
        Value::Null => None,
        c => Some(ClientEmis { id: Identifiant::analyser(c["id"].as_str()?).ok()?, champs: champs(&c["champs"])? }),
    };
    let lignes = i["lignes"]
        .as_array()?
        .iter()
        .map(|l| {
            Some(LigneOrigine {
                designation: texte(&l["designation"])?,
                prix_unitaire: l["prix_unitaire"].as_i64()?,
                quantite: QuantiteExacte::analyser(l["quantite"].as_str()?).ok()?,
                unite: texte(&l["unite"]),
                remise: l["remise"].as_i64(),
                traitement: texte(&l["traitement"])?,
                operation: texte(&l["operation"]),
            })
        })
        .collect::<Option<_>>()?;
    Some(FactureOrigine {
        id: Identifiant::analyser(id).ok()?,
        reference: reference_de(i).unwrap_or_default(),
        type_document: TypeDocument::lire(i["type"].as_str()?)?,
        emise_le: DateCalendaire::analyser(i["emission"]["date"].as_str()?).ok()?,
        parties,
        emetteur: champs(&p["emetteur"])?,
        client,
        lignes,
        montants: montants_de(&i["montants"])?,
    })
}

/// Un avoir relu de son instantané.
pub fn avoir_de(id: &str, i: &Value) -> Option<AvoirLu> {
    let a = &i["avoir"];
    let lignes = a["lignes_origine"]
        .as_array()?
        .iter()
        .zip(i["lignes"].as_array()?)
        .map(|(o, l)| Some(LigneCreditee { ligne: usize::try_from(o.as_i64()?).ok()?, quantite: QuantiteExacte::analyser(l["quantite"].as_str()?).ok()? }))
        .collect::<Option<_>>()?;
    Some(AvoirLu {
        id: id.to_string(),
        reference: reference_de(i),
        emis_le: texte(&i["emission"]["date"])?,
        motif: texte(&a["motif"]),
        solde: a["solde"].as_bool()?,
        lignes,
        montants: montants_de(&i["montants"])?,
    })
}

fn illisible() -> RepoError {
    RepoError("instantané illisible".into())
}

/// La facture et ses avoirs, lus dans la transaction (`verrou` : la facture `FOR UPDATE`).
async fn lire(tx: &mut PgConnection, c: &str, id: &str, verrou: bool) -> Result<Option<FacturePourAvoir>, RepoError> {
    let sql = format!(
        "SELECT f.etat, f.document_id::text, e.instantane, e.profil_code FROM brouillon_facture f \
         LEFT JOIN document_emis e ON e.compte_id = f.compte_id AND e.id = f.document_id \
         WHERE f.compte_id = $1::uuid AND f.id = $2::uuid{}",
        if verrou { " FOR UPDATE OF f" } else { "" }
    );
    let lu: Option<(String, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(&sql).bind(c).bind(id).fetch_optional(&mut *tx).await.map_err(erreur_depot)?;
    let Some((etat, document, instantane, profil)) = lu else { return Ok(None) };
    let etat = EtatDeLaFacture::lire(&etat).ok_or_else(|| RepoError("état de facture inconnu".into()))?;
    let (document, instantane, profil) = match (etat, document, instantane, profil) {
        (EtatDeLaFacture::Brouillon, _, _, _) => return Ok(Some(FacturePourAvoir::Brouillon)),
        (_, Some(d), Some(i), Some(p)) => (d, i, p),
        _ => return Err(RepoError("facture émise sans document".into())),
    };
    let i: Value = serde_json::from_str(&instantane).map_err(|_| illisible())?;
    let origine = origine_de(&document, &i).ok_or_else(illisible)?;
    let lus: Vec<(String, String)> = sqlx::query_as(
        "SELECT id::text, instantane FROM document_emis WHERE compte_id = $1::uuid AND document_origine = $2::uuid AND type_document = 'avoir' ORDER BY emis_le, rang, id",
    )
    .bind(c)
    .bind(&document)
    .fetch_all(&mut *tx)
    .await
    .map_err(erreur_depot)?;
    let avoirs = lus
        .into_iter()
        .map(|(a, i)| serde_json::from_str::<Value>(&i).ok().and_then(|v| avoir_de(&a, &v)).ok_or_else(illisible))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(FacturePourAvoir::Emise(Box::new(FactureACorriger { document_id: document, profil, etat, origine, avoirs }))))
}

/// Les avoirs émis sur le document `document` du compte (lecture, hors d'une facture) : leur total
/// dû et leur net à payer, colonnes figées de `document_emis` (N12, 6.4).
pub async fn totaux_des_avoirs(tx: &mut PgConnection, c: &str, document: &str) -> Result<Vec<(Option<i64>, Option<i64>)>, RepoError> {
    sqlx::query_as("SELECT total_du, net_a_payer FROM document_emis WHERE compte_id = $1::uuid AND document_origine = $2::uuid AND type_document = 'avoir'")
        .bind(c)
        .bind(document)
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)
}

impl DepotAvoirs for DepotAvoirsSqlx {
    async fn facture(&self, compte: &str, id: &str) -> Result<Option<FacturePourAvoir>, RepoError> {
        let Some(id) = uuid(id) else { return Ok(None) };
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let f = lire(&mut tx, &c, &id, false).await?;
        tx.commit().await.map_err(erreur_depot)?;
        Ok(f)
    }

    async fn emettre<F>(&self, compte: &str, id: &str, avoir: &str, serie: &str, logo: Option<&Logo>, sceller: F) -> Result<IssueAvoir, RepoError>
    where
        F: FnOnce(u64, &FactureACorriger) -> Result<DocumentEmis, RefusEmission>,
    {
        let Some(id) = uuid(id) else { return Ok(IssueAvoir::Absent) };
        let avoir = uuid(avoir).ok_or_else(|| RepoError("identifiant d'avoir illisible".into()))?;
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let f = match lire(&mut tx, &c, &id, true).await? {
            None => {
                tx.rollback().await.map_err(erreur_depot)?;
                return Ok(IssueAvoir::Absent);
            }
            Some(FacturePourAvoir::Brouillon) => {
                tx.rollback().await.map_err(erreur_depot)?;
                return Ok(IssueAvoir::Brouillon);
            }
            Some(FacturePourAvoir::Emise(f)) => f,
        };
        // Rejouée : l'identifiant porte déjà un avoir de cette facture ; un autre document : pris.
        let pris: Option<(Option<String>, String, String)> = sqlx::query_as("SELECT document_origine::text, type_document, instantane FROM document_emis WHERE compte_id = $1::uuid AND id = $2::uuid")
            .bind(&c)
            .bind(&avoir)
            .fetch_optional(&mut *tx)
            .await
            .map_err(erreur_depot)?;
        if let Some((origine, type_document, instantane)) = pris {
            tx.rollback().await.map_err(erreur_depot)?;
            if origine.as_deref() == Some(f.document_id.as_str()) && type_document == "avoir" {
                let i: Value = serde_json::from_str(&instantane).map_err(|_| illisible())?;
                return Ok(IssueAvoir::Rejoue(avoir_de(&avoir, &i).ok_or_else(illisible)?));
            }
            return Ok(IssueAvoir::IdentifiantPris);
        }
        let doc = match crate::emission::emettre_dans(&mut tx, compte, serie, logo, |rang| sceller(rang, &f)).await? {
            Ok(d) => d,
            Err(refus) => {
                tx.rollback().await.map_err(erreur_depot)?;
                return Ok(IssueAvoir::Refuse(refus));
            }
        };
        if doc.document_origine().map(Identifiant::as_str) != Some(f.document_id.as_str()) {
            return Err(RepoError("l'avoir ne cite pas la facture verrouillée : rien n'est écrit".into()));
        }
        tx.commit().await.map_err(erreur_depot)?;
        Ok(IssueAvoir::Emis(doc))
    }
}
