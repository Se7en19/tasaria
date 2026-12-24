'use client';
import { useEffect, useRef, useState } from 'react';
import { Icono } from './Iconos';
import { useT } from '../lib/idioma';

export default function Carrusel({ children, pie }) {
  const t = useT();
  const ref = useRef(null), [orilla, setOrilla] = useState({ a: true, z: false });
  const leer = () => { const c = ref.current; setOrilla({ a: c.scrollLeft < 8, z: c.scrollLeft + c.clientWidth > c.scrollWidth - 8 }); };
  useEffect(() => { leer(); addEventListener('resize', leer); return () => removeEventListener('resize', leer); }, []);
  const ir = (s) => { const c = ref.current; c.scrollBy({ left: s * (c.firstElementChild.offsetWidth + 24), behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' }); };
  return (
    <>
      <ul className="carrusel" ref={ref} onScroll={leer} tabIndex={0} aria-label={t('Catálogos', 'Catalogs')}>{children}</ul>
      <div className="mandos">
        {pie}
        <button className="cuadro" type="button" aria-label={t('Catálogos anteriores', 'Previous catalogs')} disabled={orilla.a} onClick={() => ir(-1)}><Icono de="izquierda" /></button>
        <button className="cuadro" type="button" aria-label={t('Catálogos siguientes', 'Next catalogs')} disabled={orilla.z} onClick={() => ir(1)}><Icono de="derecha" /></button>
      </div>
    </>
  );
}
