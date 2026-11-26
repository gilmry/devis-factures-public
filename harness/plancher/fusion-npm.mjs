// Fusion des inventaires et analyses npm des paquets livrés (S0.7) : un inventaire CycloneDX par
// paquet (sbom-npm-<paquet>.cdx.json) et une analyse par paquet (npm-audit-<paquet>.json), dans le
// dossier donné, deviennent sbom-npm.cdx.json (composants uniques, triés) et npm-audit.json.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const dossier = process.argv[2];
const lire = (motif) => readdirSync(dossier).filter((f) => motif.test(f)).sort().map((f) => JSON.parse(readFileSync(join(dossier, f), 'utf8')));
const sboms = lire(/^sbom-npm-.+\.cdx\.json$/);
if (sboms.length === 0) process.exit(0);
const tete = sboms[0];
// Les composants de tous les inventaires sont lus AVANT de vider la tête (qui en est un) : sans
// cela, l'inventaire du premier paquet était perdu, et avec un seul paquet l'inventaire npm
// fusionné était vide (E77).
const tous = sboms.flatMap((s) => s.components ?? []);
const vus = new Set();
tete.components = [];
for (const c of tous) {
  const cle = c.purl ?? c['bom-ref'] ?? `${c.name}@${c.version}`;
  if (!vus.has(cle)) { vus.add(cle); tete.components.push(c); }
}
tete.components.sort((a, b) => (a.purl ?? a.name).localeCompare(b.purl ?? b.name));
delete tete.dependencies; // le graphe par paquet n'a plus de sens une fois fusionné
writeFileSync(join(dossier, 'sbom-npm.cdx.json'), JSON.stringify(tete, null, 2));
const audits = lire(/^npm-audit-.+\.json$/);
const vulnerabilities = Object.assign({}, ...audits.map((a) => a.vulnerabilities ?? {}));
writeFileSync(join(dossier, 'npm-audit.json'), JSON.stringify({ auditReportVersion: 2, vulnerabilities }, null, 2));
console.log(`npm : ${sboms.length} paquet(s), ${tete.components.length} composant(s)`);
