'use client';
import { useEffect } from 'react';
import { GitHub, Icono, Marca } from './Iconos';
import { useT } from '../lib/idioma';

const enlaces = [['#cuenta', 'Cálculo', 'Math'], ['#demo', 'Demostración', 'Demo'], ['#catalogos', 'Catálogos', 'Catalogs'], ['#privacidad', 'Privacidad', 'Privacy']];

const sistema = () => (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
function elegir(tema) {
  const raiz = document.documentElement;
  if (tema) raiz.dataset.theme = tema; else delete raiz.dataset.theme;
  // La barra del navegador en el celular sigue al tema elegido.
  document.querySelectorAll('meta[name="theme-color"]').forEach((m) => {
    m.content = (tema || (m.media.includes('dark') ? 'dark' : 'light')) === 'dark' ? '#000000' : '#f5f5f5';
  });
}
// Comparte la elección con la documentación. Si coincide con el sistema no se guarda y vuelve a seguirlo.
function alternar() {
  const nuevo = (document.documentElement.dataset.theme || sistema()) === 'dark' ? 'light' : 'dark';
  const guardar = nuevo === sistema() ? '' : nuevo;
  elegir(guardar);
  try { localStorage.setItem('starlight-theme', guardar); } catch {}
}

export default function Cabecera() {
  const t = useT();
  const otro = { href: t('/en/', '/'), hrefLang: t('en', 'es-MX'), lang: t('en', 'es-MX') };
  const Enlaces = () => [...enlaces, [t('/documentacion/', '/documentacion/en/'), 'Documentación', 'Docs']].map(([a, es, en]) => <a key={a} href={a}>{t(es, en)}</a>);
  useEffect(() => {
    elegir(document.documentElement.dataset.theme);
    const otra = (e) => { if (e.key === 'starlight-theme') elegir(e.newValue); };
    addEventListener('storage', otra);
    return () => removeEventListener('storage', otra);
  }, []);
  return (
    <header className="cabecera">
      <a className="marca" translate="no" href="#contenido" aria-label={t('Tasaria, inicio', 'Tasaria, home')}><Marca />Tasaria</a>
      <nav className="enlaces" aria-label={t('Principal', 'Main')}><Enlaces /></nav>
      <div className="accesos">
        <a className="cuadro idioma" {...otro} aria-label={t('English version', 'Versión en español')}>{t('EN', 'ES')}</a>
        <a className="cuadro github" aria-label={t('Código en GitHub', 'Code on GitHub')} href="https://github.com/Se7en19/tasaria"><GitHub /></a>
        <button className="cuadro tema" type="button" aria-label={t('Cambiar entre tema claro y oscuro', 'Switch between light and dark theme')} onClick={alternar}><Icono de="luna" className="i-luna" /><Icono de="sol" className="i-sol" /></button>
        <a className="boton chico" href="#descargar">{t('Descargar', 'Download')}</a>
        <button className="cuadro abrir" type="button" popoverTarget="menu" aria-label={t('Menú', 'Menu')}><Icono de="menu" /></button>
      </div>
      <nav id="menu" popover="auto" aria-label={t('Menú', 'Menu')} onClick={(e) => e.target.closest('a') && e.currentTarget.hidePopover()}>
        <Enlaces /><a {...otro}>{t('English', 'Español')}</a><a href="https://github.com/Se7en19/tasaria">{t('Código en GitHub', 'Code on GitHub')}</a>
      </nav>
    </header>
  );
}
