'use client';
import { useRef, useState } from 'react';
import { Icono } from './Iconos';
import Video from './Video';
import { useT } from '../lib/idioma';

// `desde`: segundo de recorrido.mp4 en que empieza cada parte (herramientas/videos_sitio.sh).
const partes = [
  { id: 'captura', desde: 0, nombre: ['Captura', 'Entry'], fuerte: ['Captura de la mercancía.', 'Enter the goods.'], texto: ['Registra la fracción, el país y el valor. El campo te avisa si una fecha tiene un formato incorrecto.', 'Record the tariff item, country and value. The field warns you if a date is in the wrong format.'] },
  { id: 'liquidacion', desde: 8.6, nombre: ['Liquidación', 'Assessment'], fuerte: ['Liquidación en tiempo real.', 'Real-time assessment.'], texto: ['Los nueve renglones se completan conforme capturas. El que no tiene dato muestra «Falta».', 'All nine lines fill in as you type. A line without data shows "Falta" (missing).'] },
  { id: 'operaciones', desde: 25.6, nombre: ['Operaciones', 'Operations'], fuerte: ['Operaciones organizadas.', 'Organized operations.'], texto: ['Filtra por completas, parciales o sin total, y ordena la lista según tus necesidades.', 'Filter by complete, partial or no total, and sort the list the way you need.'] },
  { id: 'tarifa', desde: 32.2, nombre: ['Tarifa', 'Tariff'], fuerte: ['Búsqueda en la tarifa.', 'Tariff search.'], texto: ['Cada resultado incluye su partida y subpartida, incluso si la descripción solo dice «Los demás».', 'Every result includes its heading and subheading, even when the description only says "Los demás" (others).'] },
];

export default function Demo() {
  const t = useT();
  const video = useRef(null), [activa, setActiva] = useState(0);
  const parte = partes[activa];
  return (
    <div className="demo">
      <div className="pantalla">
        <div className="ventana">
          <Video refVideo={video} entero nombre="recorrido" width={2196} height={1372}
            alt={t('Recorrido por Tasaria: captura, liquidación, operaciones guardadas y tarifa', 'Tour of Tasaria: entry, assessment, saved operations and tariff')}
            onTimeUpdate={(e) => { const s = e.currentTarget.currentTime; setActiva(partes.findLastIndex((p) => s >= p.desde - 0.05)); }} />
        </div>
        <div className="muelle" role="group" aria-label={t('Partes del recorrido', 'Parts of the tour')}>
          {partes.map((p, i) => (
            <button key={p.id} type="button" aria-pressed={i === activa} onClick={() => { video.current.currentTime = p.desde; setActiva(i); }}>
              <Icono de={p.id} t={22} /><span>{t(...p.nombre)}</span>
            </button>
          ))}
        </div>
      </div>
      <p className="leyenda" key={parte.id}><strong>{t(...parte.fuerte)}</strong> {t(...parte.texto)}</p>
    </div>
  );
}
