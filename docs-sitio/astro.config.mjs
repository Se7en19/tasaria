import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// Sin dominio, sin analítica y sin despliegue.
// TASARIA_SITIO pone la dirección en los vínculos canónicos, el mapa del sitio y las vistas previas.
const sitio = process.env.TASARIA_SITIO ?? 'http://127.0.0.1:4400';

export default defineConfig({
	site: sitio,
	base: '/documentacion',
	integrations: [
		starlight({
			title: 'Tasaria',
			description: 'Documentación de Tasaria, aplicación de escritorio para calcular contribuciones de importación en México.',
			favicon: '/favicon.svg',
			locales: { root: { label: 'Español', lang: 'es-MX' }, en: { label: 'English', lang: 'en' } },
			routeMiddleware: './src/idioma.ts',
			customCss: ['./src/styles/marca.css'],
			expressiveCode: { defaultProps: { frame: 'none' }, styleOverrides: { borderRadius: '1rem' } },
			head: [
				{ tag: 'meta', attrs: { property: 'og:image', content: `${sitio}/social.png` } },
				{ tag: 'meta', attrs: { property: 'og:image:width', content: '1200' } },
				{ tag: 'meta', attrs: { property: 'og:image:height', content: '630' } },
				{ tag: 'meta', attrs: { property: 'og:image:alt', content: 'Tasaria: liquidación de ejemplo con total parcial de 301,293 pesos' } },
				// Starlight escribe es-MX; Open Graph usa guion bajo.
				{ tag: 'meta', attrs: { property: 'og:locale', content: 'es_MX' } },
				{ tag: 'meta', attrs: { name: 'theme-color', media: '(prefers-color-scheme: light)', content: '#f5f5f5' } },
				{ tag: 'meta', attrs: { name: 'theme-color', media: '(prefers-color-scheme: dark)', content: '#0a0a0a' } },
			],
			components: {
				Header: './src/components/Cabecera.astro',
				ThemeSelect: './src/components/Tema.astro',
				MobileMenuFooter: './src/components/PieMenu.astro',
				Hero: './src/components/Portada.astro',
				PageTitle: './src/components/Titulo.astro',
				Footer: './src/components/Pie.astro',
			},
			sidebar: [
				{ label: 'Empezar', translations: { en: 'Get started' }, items: [{ slug: 'index', label: 'Inicio', translations: { en: 'Home' } }, 'instalar', 'primera-operacion'] },
				{ label: 'Guías de uso', translations: { en: 'Guides' }, items: ['resolver-faltantes', 'monedas', 'incoterms', 'factura', 'tarifa', 'operaciones', 'exportar', 'pedimento', 'ajustes', 'atajos', 'problemas'] },
				{ label: 'Referencia', translations: { en: 'Reference' }, items: ['calculo', 'glosario', 'datos', 'privacidad', 'limites', 'desarrollo'] },
				{ label: 'Legal', translations: { en: 'Legal' }, items: ['terminos', 'aviso-de-privacidad'] },
			],
		}),
	],
});
