'use client';
import { useState } from 'react';
import { Icono } from './Iconos';
import { useT } from '../lib/idioma';

const vistas = [
  ['inicio', 'tablero', ['Tablero', 'Dashboard'], ['Tablero de Tasaria con las contribuciones por concepto', 'Tasaria dashboard with taxes by type']],
  ['operaciones', 'operaciones', ['Operaciones', 'Operations'], ['Lista de operaciones guardadas en Tasaria', 'List of saved operations in Tasaria']],
  ['ajustes', 'ajustes', ['Ajustes', 'Settings'], ['Ajustes de Tasaria: tema, color y tamaño de letra', 'Tasaria settings: theme, color and text size']],
];

export default function Pestanas() {
  const t = useT();
  const [i, setI] = useState(0);
  const [img, , , alt] = vistas[i];
  return (
    <>
      <div className="pestanas" role="group" aria-label={t('Pantallas de la aplicación', 'App screens')}>
        {vistas.map(([id, icono, nombre], j) => <button key={id} type="button" aria-pressed={i === j} onClick={() => setI(j)}><span><Icono de={icono} t={18} /></span>{t(...nombre)}</button>)}
      </div>
      <div className="lamina" key={img}>
        {['claro', 'oscuro'].map((tema) => <img key={tema} className={`solo-${tema}`} src={`/capturas/${img}-${tema}.webp`} width="2560" height="1600" loading="lazy" decoding="async" alt={t(...alt)} />)}
      </div>
    </>
  );
}
