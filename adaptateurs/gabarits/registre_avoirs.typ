// Gabarit du registre des avoirs (story 6.8 ; décision T13 : le moteur de 5.1). Aucun texte propre à
// un pays : les libellés des colonnes viennent du profil, les cases des instantanés ; aucune date du
// jour (le rendu est identique au bit près), aucun fichier lu.
#let d = json(bytes(sys.inputs.donnees))
#set document(title: "Registre des avoirs du " + d.du + " au " + d.au)
#set page(paper: "a4", flipped: true, margin: (x: 1.5cm, y: 1.5cm), footer: context [
  #set text(size: 8pt)
  Registre des avoirs du #d.du au #d.au #h(1fr) page #counter(page).display("1 / 1", both: true)
])
#set text(lang: "fr", size: 8.5pt)
#text(weight: "bold", size: 13pt)[Registre des avoirs]
#linebreak()
Du #d.du au #d.au — #d.lignes.len() avoir(s)
#v(0.4cm)
#table(
  columns: d.colonnes.len(),
  stroke: 0.4pt,
  inset: 4pt,
  ..d.colonnes.map(c => text(weight: "bold", c)),
  ..d.lignes.flatten(),
)
