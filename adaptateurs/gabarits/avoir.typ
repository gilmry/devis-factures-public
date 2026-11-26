// Gabarit de l'avoir (story 6.5), sur le modèle de celui de la facture (6.11). Le contenu vient de
// l'instantané de l'avoir, et de lui seul : la facture qu'il corrige (référence, date), le motif, les
// lignes créditées, ses montants (positifs : le document est inverse). Tant que le dispositif du
// profil est « requis, non raccordé », il porte en clair la mention du profil, comme la facture.
#import "commun.typ": donnees, gabarit_document, identite

#let d = donnees()
#show: gabarit_document.with(d)

#grid(
  columns: (1fr, auto),
  gutter: 1em,
  identite(d.emetteur_nom, d.emetteur),
  if d.logo != none { image(sys.inputs.logo, format: d.logo, height: 2.2cm) },
)

#v(0.8em)
#text(size: 16pt, weight: "bold")[#d.titre #if d.reference != none { d.reference }]
#if d.non_raccorde != none {
  linebreak()
  text(size: 12pt, weight: "bold")[#d.non_raccorde]
}
#linebreak()
#if d.emis_le != none [Émis le #d.emis_le]
#if d.origine != none {
  linebreak()
  [Corrige la facture #if d.origine.reference != none { d.origine.reference }#if d.origine.emise_le != none [ du #d.origine.emise_le]]
  if d.origine.motif != none {
    linebreak()
    [Motif : #d.origine.motif]
  }
}

#v(0.6em)
#block(inset: 8pt, stroke: 0.5pt + luma(150), width: 60%)[
  #text(size: 8.5pt)[Client] \
  #identite(d.client_nom, d.client)
]

#v(0.8em)
#let entetes = if d.avec_remise {
  ([Désignation], [Quantité], [Prix unitaire], [Remise], [Montant])
} else {
  ([Désignation], [Quantité], [Prix unitaire], [Montant])
}
#table(
  columns: if d.avec_remise { (1fr, auto, auto, auto, auto) } else { (1fr, auto, auto, auto) },
  align: (x, y) => if x == 0 { left } else { right },
  stroke: (x, y) => if y == 0 { (bottom: 0.7pt) } else { (bottom: 0.3pt + luma(200)) },
  table.header(..entetes.map(e => text(weight: "bold", e))),
  ..d.lignes.map(l => {
    let c = (l.designation, l.quantite, l.prix_unitaire)
    if d.avec_remise { c.push(if l.remise != none { l.remise } else { "" }) }
    c.push(l.net)
    c
  }).flatten(),
)

#v(0.6em)
#align(right, table(
  columns: (auto, auto),
  stroke: none,
  align: (left, right),
  ..d.totaux.map(t => {
    let s = if t.fort { strong } else { x => x }
    (s(t.libelle), s(t.montant))
  }).flatten(),
))

#if d.mentions.len() > 0 {
  v(0.8em)
  set text(size: 8.5pt)
  for m in d.mentions [#m \ ]
}
#if d.conditions != none {
  v(0.6em)
  [*Conditions* \ #d.conditions]
}
#if d.notes != none {
  v(0.6em)
  [*Notes* \ #d.notes]
}
