'use client';
import { Windows } from './Iconos';
import { useT } from '../lib/idioma';
import { activo } from '../lib/activo';

// El CSS muestra solo la descarga del sistema de quien visita (data-so en <html>).
// En otros sistemas, o sin JavaScript, se ven las dos.
const V = process.env.VERSION;
const cambiar = () => { const r = document.documentElement; r.dataset.so = r.dataset.so === 'linux' ? 'windows' : 'linux'; };

export default function Descarga({ notas, children }) {
  const t = useT();
  return (
    <div className="descarga">
      <div className="acciones">
        <a className="boton" data-so="linux" href={`/descargas/tasaria-${V}-linux-x86_64.tar.gz`} download><img src={activo('/tux.svg')} alt="" width="18" height="21" />{t('Descargar para Linux', 'Download for Linux')}</a>
        <a className="boton" data-so="windows" href={`/descargas/Tasaria-Setup-${V}.exe`} download><Windows />{t('Descargar para Windows', 'Download for Windows')}</a>
        {children}
      </div>
      {notas && <p data-so="linux">{t(<>Paquete de 64 bits. Descomprímelo y ejecuta <code>instalar.sh</code> para agregar la aplicación a tu menú. No requiere <code>sudo</code>.</>, <>64-bit package. Unpack it and run <code>instalar.sh</code> to add the app to your menu. No <code>sudo</code> needed.</>)}</p>}
      {notas && <p data-so="windows">{t('Instalador en español, sin permisos de administrador.', 'Spanish-language installer, no administrator rights needed.')}<sup className="ref">8</sup></p>}
      {notas && <p className="apunte" data-so="windows"><sup>8</sup> {t('Aún no tiene firma digital, así que Windows puede mostrar una advertencia. Falta validarlo en un equipo con Windows.', 'It is not digitally signed yet, so Windows may show a warning. It has not been tested on a Windows computer.')}</p>}
      <p className="chica">{t('Versión', 'Version')} {V} <button className="otro" type="button" onClick={cambiar}><span data-so="linux">{t('Ver versión para Windows', 'Get the Windows version')}</span><span data-so="windows">{t('Ver versión para Linux', 'Get the Linux version')}</span></button></p>
    </div>
  );
}
