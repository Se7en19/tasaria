// La documentación en inglés vive en /documentacion/en/.
import { defineRouteMiddleware } from '@astrojs/starlight/route-data';

export function idioma(ruta: { locale?: string; id: string }) {
	const en = ruta.locale === 'en';
	const pagina = ruta.id.replace(/^en(\/|$)/, '');
	return {
		en,
		t: <T>(es: T, ing: T): T => (en ? ing : es),
		sitio: en ? '/en/' : '/',
		inicio: pagina === '',
		// Con barra final: Starlight da la de inglés sin ella.
		docs: `/documentacion/${en ? 'en/' : ''}`,
		// La misma página en el otro idioma.
		otro: `/documentacion/${en ? '' : 'en/'}${pagina && pagina !== '404' ? `${pagina}/` : ''}`,
	};
}

// La configuración pone las etiquetas Open Graph en español; en las páginas en inglés se cambian.
const ingles: Record<string, string> = {
	'og:locale': 'en_US',
	'og:image:alt': 'Tasaria: sample assessment with a partial total of 301,293 pesos',
};
export const onRequest = defineRouteMiddleware(({ locals }) => {
	const { locale, head } = locals.starlightRoute;
	if (locale !== 'en') return;
	head.forEach((e, i) => {
		const content = ingles[String(e.attrs?.property)];
		if (content) head[i] = { ...e, attrs: { ...e.attrs, content } };
	});
});
