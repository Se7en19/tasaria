import '../app/estilo.css';
import { activo } from '../lib/activo';

const VERSION = process.env.VERSION, SITIO = process.env.SITIO; // Next los sustituye al compilar

export function metadatos(en) {
  const t = (es, ing) => (en ? ing : es);
  const ruta = t('/', '/en/');
  const alt = t('Tasaria: liquidación de ejemplo con total parcial de 301,293 pesos', 'Tasaria: sample assessment with a partial total of 301,293 pesos');
  return {
    metadataBase: new URL(SITIO),
    title: t('Tasaria: cálculo de IGI, DTA e IVA de importación en México', 'Tasaria: Mexican import duty, DTA and VAT calculator'),
    description: t('Aplicación de escritorio para calcular las contribuciones de una importación a México: IGI, cuota compensatoria, DTA e IVA, con la operación de cada renglón.', 'Desktop app to calculate the taxes on an import into Mexico: import duty, anti-dumping duty, DTA and VAT, with the math behind every line.'),
    alternates: { canonical: ruta, languages: { 'es-MX': '/', en: '/en/' } },
    icons: { icon: '/icono.svg' },
    openGraph: {
      type: 'website', locale: t('es_MX', 'en_US'), siteName: 'Tasaria', url: ruta,
      title: t('Calcula las contribuciones de tus importaciones', 'Calculate the taxes on your imports'),
      description: t('IGI, cuota compensatoria, DTA e IVA, con la operación de cada renglón. Aplicación de escritorio para Linux y Windows.', 'Import duty, anti-dumping duty, DTA and VAT, with the math behind every line. A desktop app for Linux and Windows.'),
      images: [{ url: '/social.png', width: 1200, height: 630, alt }],
    },
    twitter: { card: 'summary_large_image' },
  };
}
export const vista = {
  colorScheme: 'light dark',
  themeColor: [
    { media: '(prefers-color-scheme: light)', color: '#f5f5f5' },
    { media: '(prefers-color-scheme: dark)', color: '#000000' },
  ],
};

// Antes de pintar: el tema elegido (compartido con la documentación) y el sistema de quien visita.
const inicio = `(()=>{const r=document.documentElement,a=navigator.userAgent;r.classList.add('js');
try{const t=localStorage.getItem('starlight-theme');if(t)r.dataset.theme=t}catch{}
const so=/Android|iPhone|iPad|CrOS/.test(a)?'':/Windows/.test(a)?'windows':/Linux/.test(a)?'linux':'';if(so)r.dataset.so=so})()`;

export default function Documento({ en, children }) {
  const ficha = {
    '@context': 'https://schema.org', '@type': 'SoftwareApplication', name: 'Tasaria', url: `${SITIO}${en ? '/en/' : '/'}`, image: `${SITIO}/social.png`,
    description: en ? 'Desktop app to calculate the taxes on an import into Mexico.' : 'Aplicación de escritorio para calcular las contribuciones de una importación a México.',
    applicationCategory: 'BusinessApplication', operatingSystem: 'Linux, Windows', softwareVersion: VERSION,
    license: 'https://www.apache.org/licenses/LICENSE-2.0', inLanguage: 'es-MX', softwareHelp: `${SITIO}/documentacion/${en ? 'en/' : ''}`,
  };
  return (
    <html lang={en ? 'en' : 'es-MX'} suppressHydrationWarning>
      <head>
        {['Inter', 'IBMPlexMono-Regular'].map((letra) => <link key={letra} rel="preload" href={`/fuentes/${letra}.woff2`} as="font" type="font/woff2" crossOrigin="" />)}
        {/* La portada del primer video es el fondo de CSS: sin esto el navegador la descubre tarde. */}
        {[['light', '-claro'], ['dark', '']].map(([tema, sufijo]) => <link key={tema} rel="preload" as="image" href={activo(`/video/liquidacion${sufijo}.webp`)} media={`(prefers-color-scheme: ${tema})`} fetchPriority="high" />)}
        <script dangerouslySetInnerHTML={{ __html: inicio }} />
        <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(ficha) }} />
      </head>
      <body>{children}</body>
    </html>
  );
}
