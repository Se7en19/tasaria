'use client';
import { useState } from 'react';
import { Icono } from './Iconos';
import { activo } from '../lib/activo';
import { useT } from '../lib/idioma';

// Cada vista: captura, icono, nombre, texto alternativo y, si hace falta, una explicación con su vínculo.
const grupos = {
  aplicacion: [
    { img: 'inicio', icono: 'tablero', nombre: ['Tablero', 'Dashboard'], alt: ['Tablero de Tasaria con las contribuciones por concepto', 'Tasaria dashboard with taxes by type'] },
    { img: 'operaciones', icono: 'operaciones', nombre: ['Operaciones', 'Operations'], alt: ['Lista de operaciones guardadas en Tasaria', 'List of saved operations in Tasaria'] },
    { img: 'ajustes', icono: 'ajustes', nombre: ['Ajustes', 'Settings'], alt: ['Ajustes de Tasaria: tema, color y tamaño de letra', 'Tasaria settings: theme, color and text size'] },
  ],
  cambios: [
    { img: 'rectificacion', icono: 'comparar', nombre: ['Comparar', 'Compare'], alt: ['Dos operaciones comparadas en una tabla con las columnas Antes, Después y Qué pasó', 'Two operations compared in a table with before, after and what happened columns'], texto: ['Pon la operación original junto a la corregida antes de rectificar. La tabla dice qué subió, qué bajó y cuánto cambió el total.', 'Put the original operation next to the corrected one before you amend. The table says what went up, what went down and how much the total changed.'], ancla: ['operaciones/#comparar', 'operaciones/#compare'] },
    { img: 'simulacion', icono: 'balanza', nombre: ['Simular', 'Simulate'], alt: ['Una simulación en Tasaria con el total que resulta y el total guardado', 'A simulation in Tasaria with the resulting total and the saved total'], texto: ['Prueba otro tipo de cambio, Incoterm o tratado y mira cómo cambia el total. La operación guardada queda igual.', 'Try another exchange rate, Incoterm or trade agreement and see how the total changes. The saved operation stays the same.'], ancla: ['operaciones/#simular-cambios', 'operaciones/#simulate-changes'] },
    { img: 'bitacora', icono: 'historial', nombre: ['Historial', 'History'], alt: ['El historial de una operación con los datos que cambiaron al guardarla', 'The history of an operation with the values that changed when it was saved'], texto: ['Cada vez que guardas un cambio, la versión anterior se conserva en tu archivo cifrado.', 'Each time you save a change, the previous version is kept in your encrypted file.'], ancla: ['operaciones/#cambios-guardados', 'operaciones/#saved-changes'] },
    { img: 'partidas', icono: 'archivo', nombre: ['Factura', 'Invoice'], alt: ['La lista de líneas de una factura para elegir una', 'The list of invoice lines to choose from'], texto: ['Abre un CFDI, un Excel (.xlsx) o un CSV y elige una línea. Tasaria llena la cantidad, la unidad, el precio y la moneda para que los revises.', 'Open a CFDI, an Excel file (.xlsx) or a CSV and choose a line. Tasaria fills in the quantity, unit, price and currency for you to review.'], ancla: ['factura/', 'factura/'] },
  ],
};

export default function Pestanas({ grupo = 'aplicacion' }) {
  const t = useT();
  const vistas = grupos[grupo];
  const [i, setI] = useState(0);
  const { img, alt, texto, ancla } = vistas[i];
  return (
    <>
      <div className={`pestanas de-${vistas.length}`} role="group" aria-label={t('Pantallas de la aplicación', 'App screens')}>
        {vistas.map(({ img: id, icono, nombre }, j) => <button key={id} type="button" aria-pressed={i === j} onClick={() => setI(j)}><span><Icono de={icono} t={18} /></span>{t(...nombre)}</button>)}
      </div>
      {texto && <p className="explica" aria-live="polite">{t(...texto)} <a href={`${t('/documentacion/', '/documentacion/en/')}${t(...ancla)}`}>{t('Cómo funciona', 'How it works')}</a></p>}
      <div className="lamina" key={img}>
        {['claro', 'oscuro'].map((tema) => <img key={tema} className={`solo-${tema}`} src={activo(`/capturas/${img}-${tema}.webp`)} srcSet={`${activo(`/capturas/${img}-${tema}-1280.webp`)} 1280w, ${activo(`/capturas/${img}-${tema}.webp`)} 2560w`} sizes="(max-width: 1280px) 100vw, 1194px" width="2560" height="1600" loading="lazy" decoding="async" alt={t(...alt)} />)}
      </div>
    </>
  );
}
