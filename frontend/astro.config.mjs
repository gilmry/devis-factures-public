// Astro, sortie statique servie par le programme Rust sur la même origine que l'API (ADR-008).
// Reprise de Carnet (frontend/astro.config.mjs, commit 0599224c, licence MIT, AVIS-TIERS.md),
// adaptée : pages construites dans ../public/app (servies sous /app), sans adresse de site réelle.
import { defineConfig } from 'astro/config';
import svelte from '@astrojs/svelte';
import { createHash } from 'node:crypto';
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

// Story S6 (ADR-009, point 1) : la coquille hors réseau. Après la construction, la liste des fichiers
// des pages (adresses servies sous /app) et une version tirée de leur contenu sont posées dans le
// service worker (modèle : coquille/travailleur.js) ; une page ou un fichier qui change change la
// version, et l'appareil remplace ses pages gardées. Ordre et contenu fixes : même entrée, même sortie.
function coquille() {
  return {
    name: 'coquille-hors-reseau',
    hooks: {
      'astro:build:done': ({ dir }) => {
        const racine = fileURLToPath(dir);
        const fichiers = [];
        const parcourir = (d) => {
          for (const nom of readdirSync(d).sort()) {
            const chemin = join(d, nom);
            if (statSync(chemin).isDirectory()) parcourir(chemin);
            else if (relative(racine, chemin) !== 'sw.js') fichiers.push(relative(racine, chemin).split('\\').join('/'));
          }
        };
        parcourir(racine);
        const modele = readFileSync(fileURLToPath(new URL('./coquille/travailleur.js', import.meta.url)), 'utf8');
        const empreinte = createHash('sha256').update(modele).update('\0');
        for (const f of fichiers) empreinte.update(`${f}\0`).update(readFileSync(join(racine, f))).update('\0');
        const adresse = (f) => `/app/${f === 'index.html' ? '' : f.endsWith('/index.html') ? f.slice(0, -'index.html'.length) : f}`;
        const sortie = modele
          .replace("'__VERSION__'", `'${empreinte.digest('hex').slice(0, 16)}'`)
          .replace('__PAGES__', JSON.stringify(fichiers.map(adresse), null, 2));
        writeFileSync(join(racine, 'sw.js'), sortie);
      },
    },
  };
}

export default defineConfig({
  integrations: [svelte(), coquille()],
  output: 'static',
  site: 'https://devis-factures.invalid',
  base: '/app',
  outDir: '../public/app',
  trailingSlash: 'ignore',
  build: { assets: 'assets', format: 'directory' },
  // CSP par empreintes (balise meta) : seuls les scripts et styles produits par le build s'exécutent ;
  // rien d'un autre site (ADR-008 : default-src 'self'). L'interdiction d'affichage dans un cadre ne
  // peut pas tenir dans une balise : le serveur la pose (X-Frame-Options).
  security: {
    csp: {
      directives: ["default-src 'self'", "base-uri 'self'", "form-action 'self'", "object-src 'none'", "img-src 'self' data:"],
    },
  },
});
