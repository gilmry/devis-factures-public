// Gabarit commun des documents émis (story 5.1 ; ADR-012, décision T13). Écrit à neuf, sur le modèle
// de mise en page du gabarit commun de Carnet (adaptateurs/gabarits/commun.typ, MIT, AVIS-TIERS.md) :
// A4, texte lisible, pagination au pied. Aucune date du jour (le rendu est identique au bit près),
// aucun fichier lu : les données entrent par `sys.inputs` (texte JSON, octets de l'image figée).
// Aucun texte propre à un pays : les libellés viennent des données, tirées de l'instantané et du
// profil qu'il nomme.

#let donnees() = json(bytes(sys.inputs.donnees))

#let gabarit_document(d, corps) = {
  set document(title: d.titre + if d.reference != none { " " + d.reference } else { "" })
  set page(
    paper: "a4",
    margin: (x: 1.8cm, top: 1.8cm, bottom: 2.2cm),
    footer: context [
      #set text(size: 8.5pt)
      #if d.emetteur_nom != none { d.emetteur_nom } #h(1fr) #d.titre #if d.reference != none { d.reference } — page #counter(page).display("1 / 1", both: true)
    ],
  )
  set text(lang: "fr", size: 10pt)
  set par(justify: false, leading: 0.6em)
  corps
}

// Les lignes « libellé : valeur » d'une identité (émetteur ou client).
#let identite(nom, lignes) = {
  if nom != none { text(weight: "bold", size: 11pt, nom); linebreak() }
  for l in lignes [#l.libelle : #l.valeur \ ]
}
