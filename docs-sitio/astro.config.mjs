import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

// Sitio local. Sin dominio, sin analítica y sin despliegue.
export default defineConfig({
	base: '/documentacion',
	integrations: [
		starlight({
			title: 'Tasaria',
			description: 'Documentación de Tasaria, app de escritorio para calcular contribuciones de importación en México.',
			logo: { light: './src/assets/simbolo.svg', dark: './src/assets/simbolo-claro.svg' },
			favicon: '/favicon.svg',
			locales: { root: { label: 'Español', lang: 'es-MX' } },
			customCss: ['./src/styles/marca.css'],
			sidebar: [
				{ label: 'Empezar', items: ['index', 'instalar', 'primera-operacion'] },
				{ label: 'Usar la app', items: ['tarifa', 'operaciones', 'exportar', 'atajos'] },
				{ label: 'Referencia', items: ['calculo', 'datos', 'privacidad', 'limites'] },
				{ label: 'Desarrollo', items: ['desarrollo'] },
			],
		}),
	],
});
