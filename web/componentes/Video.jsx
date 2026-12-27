'use client';
import { useEffect, useRef, useState } from 'react';
import { activo } from '../lib/activo';
import { useT } from '../lib/idioma';

const esClaro = () => (document.documentElement.dataset.theme || (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')) === 'light';

// `nombre`: archivo de /video, en oscuro; con «-claro» es el del tema claro. El CSS elige la portada.
// En bucle. Se detiene al mantenerlo presionado, fuera de la pantalla o con el botón.
// Sin JavaScript usa los controles del navegador.
export default function Video({ refVideo, nombre, alt, entero, ahora, ...r }) {
  const t = useT();
  const propio = useRef(null), ref = refVideo ?? propio;
  const [js, setJs] = useState(false), [quiere, setQuiere] = useState(true);
  const [visible, setVisible] = useState(false), [sostenido, setSostenido] = useState(false);
  const [claro, setClaro] = useState(false);
  // La portada se pinta desde el HTML. Los demás pósteres llegan al acercarse, así no pesan al abrir la página.
  const [cerca, setCerca] = useState(!!ahora);
  const src = activo(`/video/${nombre}${claro ? '-claro' : ''}.mp4`);
  const [local, setLocal] = useState({}), fuente = local[src] ?? src;

  useEffect(() => {
    const quieto = matchMedia('(prefers-reduced-motion: reduce)');
    const leer = () => setQuiere(!quieto.matches);
    leer(); setJs(true);
    quieto.addEventListener('change', leer);
    const vista = new IntersectionObserver(([e]) => setVisible(e.isIntersecting), { threshold: 0.2 });
    vista.observe(ref.current);
    const pronto = new IntersectionObserver(([e]) => e.isIntersecting && setCerca(true), { rootMargin: '1200px 0px' });
    pronto.observe(ref.current);
    return () => { quieto.removeEventListener('change', leer); vista.disconnect(); pronto.disconnect(); };
  }, [ref]);

  useEffect(() => {
    const sistema = matchMedia('(prefers-color-scheme: dark)'), leer = () => setClaro(esClaro());
    const tema = new MutationObserver(leer);
    leer();
    tema.observe(document.documentElement, { attributeFilter: ['data-theme'] });
    sistema.addEventListener('change', leer);
    return () => { tema.disconnect(); sistema.removeEventListener('change', leer); };
  }, []);

  // Para saltar entre partes hace falta el archivo entero: no todos los servidores aceptan rangos.
  useEffect(() => {
    if (!entero || !visible || fuente !== src) return;
    let vivo = true;
    fetch(src).then((x) => x.blob()).then((b) => vivo && setLocal((l) => ({ ...l, [src]: URL.createObjectURL(b) }))).catch(() => {});
    return () => { vivo = false; };
  }, [entero, visible, fuente, src]);

  useEffect(() => {
    const v = ref.current;
    if (!js) return;
    if (!quiere || !visible || sostenido) return v.pause();
    v.play().catch((e) => { if (e.name === 'NotAllowedError') setQuiere(false); });
  }, [js, quiere, visible, sostenido, fuente, ref]);

  const soltar = () => setSostenido(false);
  return (
    <>
      <video ref={ref} src={fuente} data-poster={nombre} controls={!js} muted loop playsInline preload="none" aria-label={alt}
        style={cerca ? { '--oscuro': `url(${activo(`/video/${nombre}.webp`)})`, '--claro': `url(${activo(`/video/${nombre}-claro.webp`)})` } : undefined}
        onPointerDown={(e) => { if (e.button === 0) { e.currentTarget.setPointerCapture(e.pointerId); setSostenido(true); } }}
        onPointerUp={soltar} onPointerCancel={soltar} onLostPointerCapture={soltar}
        onContextMenu={(e) => sostenido && e.preventDefault()} {...r}>
        {/* Sin JavaScript no hay observador: el póster llega por esta hoja de estilo. */}
        <noscript><style>{`video[data-poster="${nombre}"]{--oscuro:url(${activo(`/video/${nombre}.webp`)});--claro:url(${activo(`/video/${nombre}-claro.webp`)})}`}</style></noscript>
      </video>
      {js && (
        <button className="pausa" type="button" aria-label={`${quiere ? t('Pausar', 'Pause') : t('Reproducir', 'Play')}: ${alt}`} onClick={() => setQuiere(!quiere)}>
          <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor" aria-hidden="true"><path d={quiere ? 'M7 5h3.5v14H7zM13.5 5H17v14h-3.5z' : 'M8 5v14l11-7z'} /></svg>
        </button>
      )}
    </>
  );
}
