//! Story 6.8 — le registre des avoirs, SQL écrit à la main (ADR-006) : les avoirs émis du compte
//! (`document_emis`, type `avoir`), lus de leurs **instantanés seuls**, dans la transaction du
//! propriétaire (S0.9) ; le rendu imprimable par le moteur de 5.1 (décision T13), gabarit générique.
use coeur::commun::DateCalendaire;
use domaine::registre_avoirs::{AvoirDuRegistre, DepotRegistreAvoirs, Registre, RenduRegistre};
use domaine::rendu::ErreurRendu;
use domaine::RepoError;
use serde_json::{json, Value};
use sqlx::PgPool;

use crate::proprietaire::transaction_proprietaire;
use crate::sonde::erreur_depot;

pub struct DepotRegistreAvoirsSqlx {
    pool: PgPool,
}

impl DepotRegistreAvoirsSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

/// Un avoir du registre, depuis son instantané (`None` : illisible).
pub fn avoir_du_registre(i: &Value) -> Option<AvoirDuRegistre> {
    let a = &i["avoir"];
    let o = &a["origine"];
    let client = i["parties"]["client"]["champs"]
        .as_array()
        .map(|l| l.iter().filter_map(|c| Some((c[0].as_str()?.to_string(), c[1].as_str()?.to_string()))).collect())
        .unwrap_or_default();
    Some(AvoirDuRegistre {
        reference: crate::avoirs::reference_de(i),
        emis_le: i["emission"]["date"].as_str()?.into(),
        motif: a["motif"].as_str().map(str::to_string),
        origine_reference: o["reference"].as_str()?.into(),
        origine_emise_le: o["emise_le"].as_str()?.into(),
        client,
    })
}

impl DepotRegistreAvoirs for DepotRegistreAvoirsSqlx {
    async fn avoirs(&self, compte: &str, du: DateCalendaire, au: DateCalendaire) -> Result<Vec<AvoirDuRegistre>, RepoError> {
        let c = crate::compte::uuid(compte)?;
        let mut tx = transaction_proprietaire(&self.pool, compte).await?;
        let lus: Vec<String> = sqlx::query_scalar(
            "SELECT instantane FROM document_emis WHERE compte_id = $1::uuid AND type_document = 'avoir' \
             AND emis_le >= $2::date AND emis_le <= $3::date ORDER BY emis_le, serie NULLS LAST, rang NULLS LAST, id",
        )
        .bind(&c)
        .bind(du.to_string())
        .bind(au.to_string())
        .fetch_all(&mut *tx)
        .await
        .map_err(erreur_depot)?;
        tx.commit().await.map_err(erreur_depot)?;
        lus.iter()
            .map(|t| serde_json::from_str::<Value>(t).ok().as_ref().and_then(avoir_du_registre).ok_or_else(|| RepoError("instantané d'avoir illisible".into())))
            .collect()
    }
}

/// Les données du gabarit du registre : rien d'autre que le registre affiché.
pub fn donnees(r: &Registre) -> Value {
    json!({"du": r.du, "au": r.au, "colonnes": r.colonnes, "lignes": r.lignes})
}

impl RenduRegistre for crate::rendu::RenduTypst {
    async fn rendre_registre(&self, r: &Registre) -> Result<Vec<u8>, ErreurRendu> {
        let d = donnees(r).to_string();
        tokio::task::spawn_blocking(move || crate::rendu::compiler(include_str!("../gabarits/registre_avoirs.typ"), &d, None))
            .await
            .map_err(|_| ErreurRendu("rendu interrompu".into()))?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domaine::registre_avoirs::{registre, ColonneRegistre, SorteColonne, NON_COLLECTEE};

    fn instantane() -> Value {
        json!({
            "numero": {"reference": "A-1"},
            "emission": {"date": "2026-11-21"},
            "avoir": {"origine": {"reference": "F-3", "emise_le": "2026-11-20"}, "motif": "Erreur"},
            "parties": {"client": {"champs": [["nom", "Awa Essai"], ["telephone", "000"]]}}
        })
    }

    #[test] // @happy — un avoir lu de son instantané seul ; le registre rendu est un vrai PDF
    fn happy_lu_et_rendu() {
        let a = avoir_du_registre(&instantane()).unwrap();
        assert_eq!((a.reference.as_deref(), a.origine_reference.as_str(), a.client.len()), (Some("A-1"), "F-3", 2));
        let cols = vec![ColonneRegistre { libelle: "Dates".into(), sorte: SorteColonne::DatesEtReferences }, ColonneRegistre { libelle: "Pièces".into(), sorte: SorteColonne::Pieces }];
        let r = registre("2026-11-01", "2026-11-30", &cols, &[a]);
        assert_eq!(r.lignes[0][1], NON_COLLECTEE);
        let pdf = crate::rendu::compiler(include_str!("../gabarits/registre_avoirs.typ"), &donnees(&r).to_string(), None).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        let vide = registre("2026-11-01", "2026-11-30", &cols, &[]);
        assert!(crate::rendu::compiler(include_str!("../gabarits/registre_avoirs.typ"), &donnees(&vide).to_string(), None).is_ok(), "registre vide");
    }

    #[test] // @negative @security — instantané incomplet : illisible ; un texte piégé reste du texte
    fn negative_illisible_et_piege() {
        assert!(avoir_du_registre(&json!({"avoir": {}})).is_none());
        let mut i = instantane();
        i["avoir"]["motif"] = json!("#panic(\"x\") ]) [");
        let a = avoir_du_registre(&i).unwrap();
        let cols = vec![ColonneRegistre { libelle: "Motif".into(), sorte: SorteColonne::Motif }];
        assert!(crate::rendu::compiler(include_str!("../gabarits/registre_avoirs.typ"), &donnees(&registre("2026-11-01", "2026-11-30", &cols, &[a])).to_string(), None).is_ok());
    }
}
