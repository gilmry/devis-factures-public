// Mise en forme des rapports du plancher (S0.2). Lit les sorties brutes des outils dans
// <dossier>/brut/ et écrit, dans <dossier>/ :
//   - sbom-rust.cdx.json, sbom-npm.cdx.json : inventaires CycloneDX, rendus reproductibles (date =
//     date du commit, numéro de série tiré du commit et de l'écosystème) et signés du commit ;
//   - dependances.json : analyse des dépendances (cargo-audit, npm audit), commit, date, outils ;
//   - licences.json : licence de chaque composant, tirée des deux inventaires ;
//   - secrets.json : résultat du détecteur (valeurs masquées par l'outil).
// Usage : node rapports.mjs <dossier> <commit> <date ISO> <arbre modifié: oui|non>
// Aucun rapport ne recopie une valeur de secret : le détecteur masque (--redact) avant nous.
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { join } from 'node:path';

const [dossier, commit, date, modifie] = process.argv.slice(2);
if (!dossier || !commit || !date) {
  console.error('usage : node rapports.mjs <dossier> <commit> <date> <oui|non>');
  process.exit(2);
}
const brut = (f) => join(dossier, 'brut', f);
const lire = (f) => JSON.parse(readFileSync(brut(f), 'utf8'));
// Un rapport brut absent ou vide (outil en échec : le plancher le signale déjà) se lit comme absent.
const lireSiPresent = (f) => { try { return lire(f); } catch { return null; } };
const ecrire = (f, objet) => writeFileSync(join(dossier, f), JSON.stringify(objet, null, 2) + '\n');
const versions = JSON.parse(readFileSync(brut('versions.json'), 'utf8'));
const entete = { commit, date, arbre_modifie: modifie === 'oui' };

// Numéro de série stable : un UUID tiré du commit et de l'écosystème (même commit → même série).
function serie(ecosysteme) {
  const h = createHash('sha256').update(`${commit}:${ecosysteme}`).digest('hex');
  return `urn:uuid:${h.slice(0, 8)}-${h.slice(8, 12)}-5${h.slice(13, 16)}-8${h.slice(17, 20)}-${h.slice(20, 32)}`;
}

function sbom(ecosysteme, fichier, outil) {
  let doc;
  if (existsSync(brut(fichier))) {
    doc = lire(fichier);
  } else {
    // Aucune dépendance dans cet écosystème (encore) : l'inventaire existe quand même, vide.
    doc = { bomFormat: 'CycloneDX', specVersion: '1.6', version: 1, metadata: {}, components: [] };
  }
  doc.serialNumber = serie(ecosysteme);
  doc.metadata = doc.metadata ?? {};
  doc.metadata.timestamp = date;
  const proprietes = (doc.metadata.properties ?? []).filter((p) => !String(p.name).startsWith('devis-factures:'));
  proprietes.push(
    { name: 'devis-factures:commit', value: commit },
    { name: 'devis-factures:date', value: date },
    { name: 'devis-factures:arbre-modifie', value: entete.arbre_modifie ? 'oui' : 'non' },
    { name: 'devis-factures:outil', value: `${outil} ${versions[outil] ?? 'inconnue'}` },
  );
  doc.metadata.properties = proprietes;
  doc.components = (doc.components ?? []).slice().sort((a, b) =>
    `${a.name}@${a.version}`.localeCompare(`${b.name}@${b.version}`));
  ecrire(`sbom-${ecosysteme}.cdx.json`, doc);
  return doc;
}

const rust = sbom('rust', 'sbom-rust.cdx.json', 'cargo-cyclonedx');
const npm = sbom('npm', 'sbom-npm.cdx.json', 'cyclonedx-npm');

// Licences : l'expression ou les identifiants déclarés par chaque composant.
function licence(c) {
  const l = (c.licenses ?? []).map((x) => x.expression ?? x.license?.id ?? x.license?.name).filter(Boolean);
  return l.length ? l.join(' OR ') : null;
}
const composants = [
  ...rust.components.map((c) => ({ ecosysteme: 'rust', nom: c.name, version: c.version, licence: licence(c) })),
  ...npm.components.map((c) => ({ ecosysteme: 'npm', nom: c.group ? `${c.group}/${c.name}` : c.name, version: c.version, licence: licence(c) })),
];
const parLicence = {};
for (const c of composants) parLicence[c.licence ?? 'non déclarée'] = (parLicence[c.licence ?? 'non déclarée'] ?? 0) + 1;
ecrire('licences.json', {
  ...entete,
  outils: { 'cargo-cyclonedx': versions['cargo-cyclonedx'], 'cyclonedx-npm': versions['cyclonedx-npm'] },
  source: 'inventaires CycloneDX de ce même passage (sbom-rust.cdx.json, sbom-npm.cdx.json)',
  par_licence: Object.fromEntries(Object.entries(parLicence).sort()),
  sans_licence_declaree: composants.filter((c) => !c.licence).map((c) => `${c.ecosysteme}:${c.nom}@${c.version}`),
  composants,
});

// Dépendances : avis connus, par écosystème. Un avis est un constat à trier en revue de jalon,
// pas un échec du plancher.
const audit = lireSiPresent('cargo-audit.json');
const npmAudit = lireSiPresent('npm-audit.json');
const avisRust = (audit?.vulnerabilities?.list ?? []).map((v) => ({
  id: v.advisory?.id, paquet: v.package?.name, version: v.package?.version, titre: v.advisory?.title,
}));
const avertRust = Object.entries(audit?.warnings ?? {}).flatMap(([genre, liste]) =>
  (liste ?? []).map((w) => ({ genre, id: w.advisory?.id ?? null, paquet: w.package?.name, version: w.package?.version })));
const avisNpm = Object.values(npmAudit?.vulnerabilities ?? {}).map((v) => ({
  paquet: v.name, gravite: v.severity, plage: v.range,
}));
ecrire('dependances.json', {
  ...entete,
  outils: { 'cargo-audit': versions['cargo-audit'], npm: versions['npm'] },
  base_rustsec: audit?.database ?? null,
  rust: { dependances: audit?.lockfile?.['dependency-count'] ?? null, avis: avisRust, avertissements: avertRust },
  npm: { present: npmAudit !== null, avis: avisNpm },
});

// Secrets : rapport du détecteur, valeurs déjà masquées. On ne garde que le lieu et la règle.
const constats = [...(lireSiPresent('secrets-arbre.json') ?? []), ...(lireSiPresent('secrets-historique.json') ?? [])];
ecrire('secrets.json', {
  ...entete,
  outils: { gitleaks: versions['gitleaks'] },
  portee: "arbre de travail (fichiers suivis et nouveaux, hors prototype/ et fichiers ignorés) et tout l'historique git",
  constats: constats.map((c) => ({ fichier: c.File, ligne: c.StartLine, regle: c.RuleID, commit: c.Commit || null })),
});

console.log(`rapports : ${rust.components.length} composants Rust, ${npm.components.length} npm, `
  + `${avisRust.length + avisNpm.length} avis de sécurité, ${constats.length} secret(s)`);
