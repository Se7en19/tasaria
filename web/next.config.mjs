import { readFileSync } from 'node:fs';

// La versión vive solo en Cargo.toml.
const version = readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8').match(/^version = "(.*)"/m)[1];

export default {
  output: 'export', // archivos estáticos: sin servidor
  trailingSlash: true, // /en/ sale como en/index.html
  env: { VERSION: version, SITIO: process.env.TASARIA_SITIO ?? 'http://127.0.0.1:4400' },
  turbopack: { root: import.meta.dirname },
};
