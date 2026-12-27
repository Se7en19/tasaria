import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';

// La versión vive solo en Cargo.toml.
const version = readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8').match(/^version = "(.*)"/m)[1];

// Capturas, videos y tux.svg conservan su nombre: la huella en ?v= permite guardarlos un año en caché.
const huella = createHash('sha1');
for (const ruta of ['capturas', 'video', 'tux.svg'].flatMap((n) => (n.includes('.') ? [n] : readdirSync(new URL(`../landing/${n}`, import.meta.url)).sort().map((a) => `${n}/${a}`))))
  huella.update(ruta).update(readFileSync(new URL(`../landing/${ruta}`, import.meta.url)));

export default {
  output: 'export', // archivos estáticos: sin servidor
  trailingSlash: true, // /en/ sale como en/index.html
  experimental: { inlineCss: true }, // sin hoja aparte que bloquee el primer pintado
  env: { HUELLA: huella.digest('hex').slice(0, 8), VERSION: version, SITIO: process.env.TASARIA_SITIO ?? 'http://127.0.0.1:4400' },
  // Next añade parches para navegadores que ya no admite; lib/parches.js deja solo el que falta en Safari 16.
  turbopack: { root: import.meta.dirname, resolveAlias: { '../build/polyfills/polyfill-module': './lib/parches.js' } },
};
