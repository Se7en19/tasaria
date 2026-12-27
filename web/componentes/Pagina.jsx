import Cabecera from './Cabecera';
import Carrusel from './Carrusel';
import Demo from './Demo';
import Descarga from './Descarga';
import Fondo from './Fondo';
import { activo } from '../lib/activo';
import { GitHub, Icono, Marca } from './Iconos';
import Liquidacion from './Liquidacion';
import Pestanas from './Pestanas';
import Video from './Video';

// Composición adaptada de resend.com, a petición del cliente. No copia su marca, textos, imágenes ni letras.
const REPO = 'https://github.com/Se7en19/tasaria';
// Aclaraciones: el número pequeño del texto lleva a la nota que está al pie de su sección.
const R = ({ n }) => <sup className="ref"><a href={`#nota-${n}`} aria-label={`Nota ${n}`}>{n}</a></sup>;
const Apunte = ({ n, children }) => <p className="apunte" id={`nota-${n}`}><sup>{n}</sup> {children}</p>;
// Pie de tarjeta: icono, título, frase y vínculo a la documentación.
const Dice = ({ icono, titulo, texto, href, enlace }) => <div className="dice"><Icono de={icono} /><h3>{titulo}</h3><p>{texto}</p><a href={href}>{enlace}</a></div>;
const Lista = ({ filas }) => <dl className="muestra">{filas.map(([a, b]) => <div key={a}><dt>{a}</dt><dd>{b}</dd></div>)}</dl>;

export default function Pagina({ en }) {
  const t = (es, ing) => (en ? ing : es);
  const D = t('/documentacion/', '/documentacion/en/');
  return (
    <>
      <a className="saltar" href="#contenido">{t('Ir al contenido', 'Skip to content')}</a>
      <Cabecera />
      <main id="contenido">
        <Portada t={t} D={D} />
        <Fuentes t={t} D={D} />
        <Cuenta t={t} />
        <Diario t={t} D={D} />
        <Demostracion t={t} />
        <Cambios t={t} />
        <Trabajo t={t} D={D} />
        <Pedimento t={t} D={D} />
        <Funciones t={t} />
        <Faltante t={t} D={D} />
        <Visibilidad t={t} />
        <Privacidad t={t} D={D} />
        <Catalogos t={t} D={D} />
        <Limites t={t} D={D} />
        <Cierre t={t} />
      </main>
      <Pie t={t} D={D} />
    </>
  );
}

function Portada({ t, D }) {
  return (
    <section className="portada">
      <Fondo />
      <div className="ancho heroe">
        <div className="entrada">
          <a className="anuncio" href={`${REPO}/blob/main/CHANGELOG.md`}>{t('Novedades de la versión', 'What is new in version')} {process.env.VERSION}<Icono de="derecha" t={14} /></a>
          <h1>{t('Calcula las contribuciones de tus importaciones', 'Calculate the taxes on your imports')}<R n={1} /></h1>
          <p>{t('IGI, cuota compensatoria, DTA e IVA, con la operación de cada renglón. En tu equipo y sin conexión.', 'Import duty, anti-dumping duty, DTA and VAT, with the math behind every line. On your computer, offline.')}</p>
          <Descarga><a className="boton secundario" href={D}>{t('Ver documentación', 'Read the docs')}</a></Descarga>
          <Apunte n={1}>{t('Herramienta de apoyo para México. No sustituye al agente aduanal ni a la autoridad.', 'A support tool for imports into Mexico. It does not replace a customs broker or the authority. The app interface is in Spanish.')}</Apunte>
        </div>
        <div className="marco muestra-app">
          <Video ahora nombre="liquidacion" width={836} height={1328} alt={t('La liquidación de Tasaria se completa renglón por renglón', 'The Tasaria assessment fills in line by line')} />
        </div>
      </div>
    </section>
  );
}

function Fuentes({ t, D }) {
  const fuentes = [
    ['Diario Oficial de la Federación', t('Tratados e IEPS', 'Trade agreements and IEPS')],
    ['SNICE', t('Tarifa LIGIE con NICO', 'LIGIE tariff with NICO')],
    [t('Secretaría de Economía', 'Ministry of Economy'), t('Cuotas y regulaciones', 'Duties and regulations')],
    [t('Cámara de Diputados', 'Chamber of Deputies'), t('Textos de la ley', 'Text of the law')],
  ];
  return (
    <section className="ancho fuentes">
      <p>{t('Construida con datos de fuentes oficiales', 'Built on data from official sources')}<R n={2} />. {t('Cada catálogo indica su fecha de corte.', 'Every catalog shows its cut-off date.')}</p>
      <ul>{fuentes.map(([a, b]) => <li key={a}><strong>{a}</strong><span>{b}</span></li>)}</ul>
      <Apunte n={2}>{t('Tasaria es un proyecto independiente, sin afiliación con estas instituciones.', 'Tasaria is an independent project, not affiliated with these institutions.')} <a href={`${D}datos/`}>{t('Consultar catálogos', 'See the catalogs')}</a></Apunte>
    </section>
  );
}

function Cuenta({ t }) {
  return (
    <section id="cuenta" className="ancho">
      <div className="centro"><h2>{t('Cálculo', 'Transparent')} <span>{t('transparente', 'math')}</span></h2><p>{t('Modifica los datos y observa el resultado. Este ejemplo se calcula en tu navegador con las mismas reglas que la aplicación.', 'Change the values and watch the result. This example runs in your browser with the same rules as the app.')}<R n={3} /></p></div>
      <Liquidacion />
      <Apunte n={3}>{t('Ejemplo con datos ficticios. Ningún agente aduanal ha validado el cálculo.', 'Sample data. No customs broker has validated the calculation.')}</Apunte>
    </section>
  );
}

function Diario({ t, D }) {
  const avisos = [
    [t('Falta', 'Missing'), t('Cuota compensatoria', 'Anti-dumping duty'), t('La fracción aparece en el listado de la SE. Captura el importe.', 'The tariff item is on the Ministry of Economy list. Enter the amount.')],
    [t('Falta', 'Missing'), 'IEPS', t('Indica el bien gravado, o captura 0 si no aplica.', 'Choose the taxed good, or enter 0 if it does not apply.')],
    [t('Parcial', 'Partial'), 'Total: $301,293', t('Aún no incluye la cuota compensatoria.', 'Does not include the anti-dumping duty yet.')],
  ];
  const rastro = [
    ['3', t('Valor en aduana', 'Customs value'), '522,523.50'],
    ['4', 'IGI 35 %', '182,883.23'],
    ['7', t('DTA 8 al millar', 'DTA 0.8 %'), '4,180.00'],
    ['8', t('IVA 16 %', 'VAT 16 %'), '113,533.88'],
    ['9', t('PRV y CNT', 'PRV and CNT'), '696.00'],
  ];
  return (
    <section className="ancho">
      <div className="titular"><h2>{t('Diseñada para', 'Designed for')}<br /><span>{t('el trabajo diario', 'daily work')}</span></h2><p>{t('Cada importe se puede verificar y cada dato ausente queda visible, para que lo revises antes de declarar.', 'You can verify every amount, and every missing value stays visible so you can review it before filing.')}</p></div>
      <div className="pareja">
        <article className="tarjeta">
          <ol className="vista linea">{avisos.map(([tipo, a, b]) => <li key={a}><span className="sello">{tipo}</span><strong>{a}</strong><span>{b}</span></li>)}</ol>
          <Dice icono="alerta" titulo={t('Datos faltantes, siempre visibles', 'Missing data is always visible')} texto={t('La aplicación no sustituye un dato ausente por cero. El total permanece parcial hasta que lo completas.', 'The app never replaces a missing value with zero. The total stays partial until you complete it.')} href={`${D}resolver-faltantes/`} enlace={t('Resolver datos faltantes', 'Resolve missing data')} />
        </article>
        <article className="tarjeta">
          <ol className="vista rastro">{rastro.map(([n, a, b]) => <li key={n}><span>({n})</span><span>{a}</span><strong>{b}</strong></li>)}</ol>
          <Dice icono="operaciones" titulo={t('Trazabilidad por renglón', 'Line by line traceability')} texto={t('Cada importe conserva su operación, su tasa y la fuente con fecha.', 'Every amount keeps its formula, its rate and a dated source.')} href={`${D}calculo/`} enlace={t('Ver el método de cálculo', 'See how it is calculated')} />
        </article>
      </div>
    </section>
  );
}

function Demostracion({ t }) {
  return (
    <section id="demo" className="ancho">
      <div className="centro"><h2>{t('De la fracción', 'From tariff item')} <span>{t('a la operación guardada', 'to saved operation')}</span></h2><p>{t('Captura, calcula y consulta en una sola ventana.', 'Enter, calculate and look things up in a single window.')}</p></div>
      <Demo />
    </section>
  );
}

function Cambios({ t }) {
  return (
    <section id="cambios" className="ancho">
      <div className="centro"><h2>{t('Revisa cada cambio', 'Review every change')} <span>{t('antes de declarar', 'before filing')}</span></h2><p>{t('Compara operaciones, simula otros datos, consulta versiones anteriores y toma los datos de una factura.', 'Compare operations, simulate other values, look at earlier versions and take the data from an invoice.')}<R n={4} /></p></div>
      <Pestanas grupo="cambios" />
      <Apunte n={4}>{t('Pantallas con datos inventados. La comparación no calcula actualizaciones ni recargos y no genera el pedimento de rectificación.', 'Screens with made-up data. The comparison does not calculate inflation adjustments or surcharges, and it does not generate the amended pedimento.')}</Apunte>
    </section>
  );
}

function Trabajo({ t, D }) {
  return (
    <section className="ancho amplio">
      <div className="titular"><h2>{t('Administra tu trabajo', 'Manage your work')}</h2><p>{t('Conserva tus operaciones y consulta la tarifa sin salir de la aplicación.', 'Keep your operations and search the tariff without leaving the app.')}</p></div>
      <div className="pareja">
        <article className="tarjeta">
          <div className="foto"><Video nombre="operaciones" width={1380} height={908} alt={t('Lista de operaciones guardadas en Tasaria', 'List of saved operations in Tasaria')} /></div>
          <Dice icono="comparar" titulo={t('Operaciones guardadas', 'Saved operations')} texto={t('Compara hasta tres operaciones y consulta la diferencia en cada importe.', 'Compare up to three operations and see the difference in every amount.')} href={`${D}operaciones/#${t('comparar', 'compare')}`} enlace={t('Cómo comparar', 'How to compare')} />
        </article>
        <article className="tarjeta">
          <div className="foto"><Video nombre="tarifa" width={1424} height={890} alt={t('Búsqueda en la tarifa dentro de Tasaria', 'Tariff search inside Tasaria')} /></div>
          <Dice icono="tarifa" titulo={t('Tarifa y fracciones favoritas', 'Tariff and favorites')} texto={t('Busca en 11,556 registros con NICO y guarda las fracciones que más usas.', 'Search 11,556 records with NICO and save the tariff items you use most.')} href={`${D}tarifa/`} enlace={t('Cómo buscar', 'How to search')} />
        </article>
      </div>
    </section>
  );
}

function Pedimento({ t, D }) {
  const archivos = [
    ['1 Pedimento borrador.pdf', t('Los campos en el orden del formato oficial.', 'The fields in the order of the official form.')],
    ['2 Valor en aduana.pdf', t('Los datos para la manifestación de valor.', 'The data for the value declaration.')],
    ['3 Revisión y documentos.pdf', t('Lo que falta y los documentos que pide la ley.', 'What is missing and the documents the law requires.')],
    ['4 Datos del pedimento.csv', t('Cada campo con su valor, para una hoja de cálculo.', 'Every field and its value, for a spreadsheet.')],
  ];
  return (
    <section className="ancho">
      <div className="centro"><h2>{t('Borrador de pedimento', 'Draft pedimento')} <span>{t('a partir de tu operación', 'from your operation')}</span></h2>
        <p>{t('Completa los datos y genera tres PDF y un CSV con los campos del Anexo 22, más un borrador del archivo M3.', 'Fill in the details and generate three PDFs and a CSV with the Annex 22 fields, plus a draft M3 file.')}<R n={5} /></p>
        <div className="acciones"><a className="boton secundario chico" href={`${D}pedimento/`}>{t('Documentación del pedimento', 'Pedimento docs')}</a><a className="boton secundario chico" href={`${D}exportar/`}>{t('Exportación a CSV', 'CSV export')}</a></div>
      </div>
      <div className="marco recorte"><Video nombre="pedimento" width={2388} height={1492} alt={t('En Tasaria se llenan los datos del pedimento y se generan los cinco archivos', 'In Tasaria the pedimento details are filled in and the five files are generated')} /></div>
      <div className="entrega">
        <ol className="archivos">{archivos.map(([a, b]) => <li key={a}><Icono de="archivo" t={20} /><strong translate="no">{a}</strong><span>{b}</span></li>)}</ol>
        <figure>{['claro', 'oscuro'].map((tema) => <a key={tema} className={`solo-${tema}`} href={activo(`/capturas/pedimento-hoja-${tema}-2x.webp`)} target="_blank" rel="noreferrer"><img src={activo(`/capturas/pedimento-hoja-${tema}.webp`)} srcSet={`${activo(`/capturas/pedimento-hoja-${tema}.webp`)} 1x, ${activo(`/capturas/pedimento-hoja-${tema}-2x.webp`)} 2x`} width="600" height="776" loading="lazy" decoding="async" alt={t('Primera hoja del borrador de pedimento que genera Tasaria', 'First page of the draft pedimento generated by Tasaria')} /></a>)}<figcaption>{t('La primera hoja que genera la aplicación. Selecciónala para verla completa.', 'The first page the app generates. Select it to view it full size.')}</figcaption></figure>
      </div>
      <Apunte n={5}>{t('Borrador sin validez ante la aduana, mostrado con datos inventados. Revísalo con tu agente aduanal antes de usarlo.', 'A draft with no legal validity before customs, shown with made-up data. Review it with your customs broker before using it.')}</Apunte>
    </section>
  );
}

function Funciones({ t }) {
  const funciones = [
    ['sinred', t('Operación sin conexión', 'Works offline'), t('Capturas, calculas y exportas sin internet.', 'Enter, calculate and export without internet.')],
    ['persona', t('Sin cuentas', 'No accounts'), t('No requiere registro ni inicio de sesión.', 'No sign up and no log in.')],
    ['candado', t('Cifrado local', 'Local encryption'), t('Tus datos se guardan cifrados en tu equipo.', 'Your data is stored encrypted on your computer.')],
    ['codigo', t('Código abierto', 'Open source'), t('Publicado con licencia Apache 2.0.', 'Released under the Apache 2.0 license.')],
    ['tratado', t('Tratados comerciales', 'Trade agreements'), t('Tasas del T-MEC, el TLCUEM y el TIPAT. Tú eliges el trato, porque requiere certificación de origen.', 'USMCA, EU-Mexico and CPTPP rates. You choose the treatment, since it requires a certificate of origin.')],
    ['balanza', t('Cuotas compensatorias', 'Anti-dumping duties'), t('Consulta por fracción, país o mercancía, con su fuente.', 'Search by tariff item, country or goods, with the source.')],
    ['libro', t('Incoterms y aduanas', 'Incoterms and customs offices'), t('Revisa qué paga cada parte sin salir de la captura.', 'Check what each party pays without leaving the form.')],
    ['tablero', t('Tablero de resumen', 'Summary dashboard'), t('Contribuciones por concepto, países de origen y pendientes de revisión.', 'Taxes by type, countries of origin and items to review.')],
    ['ajustes', t('Personalización', 'Customization'), t('Cinco colores, tema claro u oscuro y tamaño de letra ajustable.', 'Five colors, light or dark theme and adjustable text size.')],
  ];
  return (
    <section className="ancho">
      <div className="titular"><h2>{t('Todo lo necesario,', 'Everything you need,')}<br /><span>{t('en tu equipo', 'on your computer')}</span></h2></div>
      <ul className="rejilla">{funciones.map(([icono, a, b]) => <li key={a}><Icono de={icono} /><h3>{a}</h3><p>{b}</p></li>)}</ul>
    </section>
  );
}

function Faltante({ t, D }) {
  const pasos = [
    t('El total dice «Total parcial» y nombra lo que falta.', 'The total reads "Total parcial" and names what is missing.'),
    t('Capturas la cuota compensatoria en su renglón.', 'You enter the anti-dumping duty on its line.'),
    t('Si el IEPS no aplica, capturas 0.', 'If IEPS does not apply, you enter 0.'),
    t('El total deja de ser parcial.', 'The total is no longer partial.'),
  ];
  return (
    <section className="ancho faltante">
      <div className="lado">
        <h2>{t('Un dato faltante', 'Missing data')} <span>{t('no es un cero', 'is not a zero')}</span></h2>
        <p>{t('Así se completa una liquidación parcial', 'This is how you complete a partial assessment')}<R n={6} />:</p>
        <ol className="pasos">{pasos.map((p) => <li key={p}>{p}</li>)}</ol>
        <a href={`${D}resolver-faltantes/`}>{t('Resolver datos faltantes', 'Resolve missing data')}</a>
        <Apunte n={6}>{t('Importe ilustrativo. La cuota depende de la mercancía exacta: confírmala en el Diario Oficial.', 'Illustrative amount. The duty depends on the exact goods: check it in the Official Gazette.')}</Apunte>
      </div>
      <div className="marco muestra-app"><Video nombre="faltante" width={836} height={1328} alt={t('Se captura la cuota y el IEPS, y el total deja de ser parcial', 'The duty and IEPS are entered, and the total is no longer partial')} /></div>
    </section>
  );
}

function Visibilidad({ t }) {
  return (
    <section className="ancho">
      <div className="centro"><h2>{t('Visibilidad sobre', 'Visibility into')} <span>{t('cada operación', 'every operation')}</span></h2><p>{t('El tablero, las operaciones guardadas y los ajustes viven en la misma aplicación.', 'The dashboard, saved operations and settings live in the same app.')}</p></div>
      <Pestanas />
    </section>
  );
}

function Privacidad({ t, D }) {
  return (
    <section id="privacidad" className="plano-sec">
      <div className="plano">
        <div className="celda titulo"><h2>{t('Tus operaciones permanecen en un archivo de tu equipo.', 'Your operations stay in a file on your computer.')}</h2></div>
        <div className="celda figura">
          <svg viewBox="0 0 660 590" role="img" aria-label={t('Tres capas: la aplicación, la llave y el archivo cifrado', 'Three layers: the app, the key and the encrypted file')}>
            <Capa y={310} clase="base"><path className="marca-capa" d="M130 135 250 75 370 135 250 195Z" /></Capa>
            <Capa y={170} clase="media"><path className="marca-capa" d="M196 206a38 19 0 1 0 76 0a38 19 0 1 0-76 0M264 195l122-61M352 151l20 10M376 139l20 10" /></Capa>
            <Capa y={30} clase="tapa"><path className="marca-capa" d="M96 97 326 212M250 72 158 118M286 90l-92 46M322 108l-92 46M358 126l-92 46M394 144l-92 46" /></Capa>
            <g className="rotulos" aria-hidden="true"><text x="510" y="170">Tasaria</text><text x="510" y="310">{t('La llave, en tu llavero', 'The key, in your keyring')}</text><text x="510" y="450">operaciones.json</text><path d="M484 165h18M484 305h18M484 445h18" /></g>
          </svg>
          <p className="capas-texto">{t('De arriba abajo: la aplicación, la llave en tu llavero y el archivo cifrado.', 'Top to bottom: the app, the key in your keyring and the encrypted file.')}</p>
        </div>
        <div className="celda nota"><p>{t('No hay cuentas ni telemetría, y tus datos no salen de tu equipo. El archivo se cifra y tú conservas el código que lo recupera.', 'No accounts, no telemetry, and your data does not leave your computer. The file is encrypted and you keep the code that recovers it.')}<R n={7} /></p><a href={`${D}privacidad/#${t('cifrado', 'encryption')}`}>{t('Alcance de la protección', 'What it protects')}</a><Apunte n={7}>{t('Ningún especialista independiente ha auditado el cifrado.', 'No independent specialist has audited the encryption.')}</Apunte></div>
        <div className="celda filme"><Video nombre="archivos" width={1506} height={1030} alt={t('En Tasaria se abre Ajustes, luego Archivos y el puntero selecciona Abrir carpeta', 'In Tasaria, Settings opens, then Files, and the pointer selects Open folder')} /></div>
        <div className="celda texto"><h3>{t('Localiza tu archivo', 'Find your file')}</h3><p>{t(<>Abre <strong>Ajustes</strong>, entra a <strong>Archivos</strong> y selecciona <strong>Abrir carpeta</strong>.</>, <>Open <strong>Ajustes</strong>, go to <strong>Archivos</strong> and select <strong>Abrir carpeta</strong>.</>)}</p></div>
        <div className="celda conexion"><h3>{t('Funciona sin internet', 'Works without internet')}</h3><p>{t('La aplicación tiene una sola conexión: preguntar a GitHub si hay una versión nueva. Está apagada al instalar y tú decides si la enciendes. No envía tus operaciones ni tus ajustes, y nosotros no recibimos ni guardamos nada. GitHub ve tu dirección IP, como cualquier sitio que visitas.', 'The app has a single connection: asking GitHub whether there is a new version. It is off when you install, and you decide whether to turn it on. It does not send your operations or settings, and we do not receive or store anything. GitHub sees your IP address, like any site you visit.')}</p><a href={`${D}privacidad/#${t('conexión-a-internet', 'internet-connection')}`}>{t('Qué envía y cómo se protege', 'What it sends and how it is protected')}</a></div>
        <div className="celda tercio"><h3>{t('Respaldo', 'Backup')}</h3><p>{t('Guarda una copia y restáurala en este equipo o en otro.', 'Save a copy and restore it on this computer or another.')}</p></div>
        <div className="celda tercio"><h3>{t('Portabilidad', 'Portability')}</h3><p>{t('Exporta a CSV o imprime una liquidación cuando lo necesites.', 'Export to CSV or print an assessment whenever you need it.')}</p></div>
        <div className="celda tercio"><h3>{t('Código auditable', 'Auditable code')}</h3><p>{t('Está disponible en', 'Available on')} <a href={REPO}>GitHub</a>, {t('con licencia Apache 2.0.', 'under the Apache 2.0 license.')}</p></div>
      </div>
    </section>
  );
}

function Catalogos({ t, D }) {
  // Las muestras salen de datos/*.json. Si cambia un corte o un conteo, cambia aquí.
  const catalogos = [
    { nombre: t('Tarifa LIGIE con NICO', 'LIGIE tariff with NICO'), total: '11,556', corte: '14/10/2026', vista: <Lista filas={[['7304.19.01', '35 %'], ['2203.00.01', '20 %'], ['8471.30.01', '0 %'], ['4011.10.10', '35 %'], ['6911.10.01', '15 %']]} /> },
    { nombre: t('Textos de la ley', 'Text of the law'), total: '8,183', corte: '29/12/2025', vista: <ol className="ruta" lang="es-MX"><li>Tubos y perfiles huecos, sin costura, de hierro o acero</li><li>Tubos utilizados en oleoductos o gasoductos</li><li>Los demás</li><li>De diámetro exterior inferior a 60.3 mm, de acero sin alear</li></ol> },
    { nombre: t('Tasas de tratados', 'Trade agreement rates'), total: '9,362', corte: '22/06/2026', vista: <p className="siglas">T-MEC<br />TLCUEM<br />TIPAT</p> },
    { nombre: t('Permisos y NOM de Economía', 'Ministry of Economy permits and NOMs'), total: '2,895', corte: '24/11/2026', vista: <ul className="fichas">{t(['Permiso previo', 'Aviso automático', 'Permiso automático', 'NOM', 'NOM de información comercial'], ['Prior permit', 'Automatic notice', 'Automatic permit', 'NOM', 'Labeling NOM']).map((x) => <li key={x}>{x}</li>)}</ul> },
    { nombre: t('Cuotas compensatorias', 'Anti-dumping duties'), total: '167', corte: '06/01/2026', vista: <p className="claves">{['0207.13.04', '1518.00.02', '2003.10.01', '2815.12.01', '3102.21.01', '4011.10.10', '6911.10.01', '7005.29.99', '7202.11.01', '7208.10.03'].map((c) => <code key={c}>{c}</code>)}</p> },
    { nombre: t('Bienes con IEPS', 'Goods subject to IEPS'), total: '25', corte: '22/12/2026', vista: <Lista filas={[[t('Cerveza, hasta 14°', 'Beer, up to 14°'), '26.5 %'], [t('Bebida de más de 20°', 'Drinks over 20°'), '53 %'], [t('Puros hechos a mano', 'Hand-rolled cigars'), '32 %'], [t('Plaguicida, categoría 3', 'Pesticide, category 3'), '7 %'], [t('Alimento no básico', 'Non-staple food'), '8 %']]} /> },
  ];
  return (
    <section id="catalogos" className="ancho">
      <div className="titular"><h2>{t('La tarifa completa,', 'The full tariff,')}<br /><span>{t('sin conexión', 'offline')}</span></h2><p>{t('Datos oficiales, cada uno con su fecha de corte.', 'Official data, each with its cut-off date.')}<R n={8} /></p></div>
      <Carrusel pie={<a href={`${D}datos/`}>{t('Ver todos los catálogos y su situación', 'See every catalog and its status')}</a>}>
        {catalogos.map((c) => (
          <li className="catalogo" key={c.nombre}>
            <h3>{c.nombre}</h3>
            {c.vista}
            <p className="conteo"><strong>{c.total}</strong><span>{t('Corte', 'As of')} {c.corte}</span></p>
          </li>
        ))}
      </Carrusel>
      <Apunte n={8}>{t('Algunos catálogos están incompletos o sin validar. El detalle está en la documentación.', 'Some catalogs are incomplete or not yet validated. The docs have the details.')}</Apunte>
    </section>
  );
}

function Limites({ t, D }) {
  const limites = [
    [t('Tratados', 'Trade agreements'), t('Incluye las tasas del T-MEC, el TLCUEM y el TIPAT. Las demás se capturan.', 'Includes USMCA, EU-Mexico and CPTPP rates. You enter any other.')],
    ['IEPS', t('Tú eliges el bien gravado. Gasolinas y diésel se capturan.', 'You choose the taxed good. You enter the amount for gasoline and diesel.')],
    [t('Permisos y NOM', 'Permits and NOMs'), t('Solo los de la Secretaría de Economía. Faltan las demás dependencias.', 'Ministry of Economy only. Other agencies are not included.')],
    [t('Facturas', 'Invoices'), t('Lee CFDI, .xlsx y CSV, no PDF. Cada operación lleva una sola mercancía.', 'Reads CFDI, .xlsx and CSV, not PDF. Each operation holds a single item.')],
    ['DTA', t('Falta la cuota mínima de 2027, que afecta importes pequeños.', 'The 2027 minimum fee is missing, which affects small amounts.')],
    ['Pedimento', t('Prepara un borrador en PDF. No lo valida ni lo transmite.', 'Prepares a PDF draft. It does not validate or submit it.')],
  ];
  return (
    <section id="limites" className="ancho limites">
      <div className="lado"><h2>{t('Alcance actual', 'Current scope')}</h2><p>{t('Contrasta cada resultado con tu fuente antes de declarar.', 'Check every result against your source before filing.')}</p><a href={`${D}limites/`}>{t('Consultar todos los límites', 'See all the limits')}</a></div>
      <dl>{limites.map(([a, b]) => <div key={a}><dt>{a}</dt><dd>{b}</dd></div>)}</dl>
    </section>
  );
}

function Cierre({ t }) {
  return (
    <section id="descargar" className="cierre">
      <div className="centro"><h2 className="grito">{t('Calcula en tu equipo.', 'Calculate on your computer.')}<br />{t('Disponible hoy.', 'Available today.')}</h2></div>
      <Descarga notas />
      <p className="letrero" aria-hidden="true" />
    </section>
  );
}

function Pie({ t, D }) {
  return (
    <footer>
      <div className="ancho pie">
        <div className="aviso">
          <p className="marca" translate="no"><Marca />Tasaria</p>
          <p>{t('Herramienta de apoyo. No sustituye al agente aduanal ni a la autoridad. Se entrega sin garantía. Quien la usa es responsable de verificar cada dato antes de declarar.', 'A support tool. It does not replace a customs broker or the authority. It comes with no warranty. You are responsible for verifying every value before filing.')}</p>
          <a className="boton secundario chico" href={REPO}><GitHub />{t('Ver el código en GitHub', 'View the code on GitHub')}</a>
        </div>
        <nav aria-label={t('Pie de página', 'Footer')}>
          <div><h2>{t('Producto', 'Product')}</h2><a href="#descargar">{t('Descargar', 'Download')}</a><a href={`${D}instalar/`}>{t('Instalar', 'Install')}</a><a href={`${D}primera-operacion/`}>{t('Tu primera operación', 'Your first operation')}</a></div>
          <div><h2>{t('Documentación', 'Docs')}</h2><a href={D}>{t('Inicio', 'Home')}</a><a href={`${D}calculo/`}>{t('Cómo se calcula', 'How it is calculated')}</a><a href={`${D}datos/`}>{t('Fuentes y fechas', 'Sources and dates')}</a><a href={`${D}limites/`}>{t('Límites', 'Limits')}</a></div>
          <div><h2>Legal</h2><a href={`${D}terminos/`}>{t('Términos de uso', 'Terms of use')}</a><a href={`${D}aviso-de-privacidad/`}>{t('Aviso de privacidad', 'Privacy notice')}</a><a href="/licencias.txt">{t('Licencias', 'Licenses')}</a></div>
        </nav>
        <p className="creditos">{t('Las pantallas muestran operaciones de ejemplo. Código con licencia', 'Screens show sample operations. Code under the')} <a href="https://www.apache.org/licenses/LICENSE-2.0">Apache 2.0</a>{t('. Hecha con', ' license. Made with')} <a href="https://slint.dev">Slint</a>{t('. Tipografías Inter e IBM Plex Mono, licencia OFL. Iconos Lucide, licencia ISC. Tux, de Larry Ewing, Simon Budig y Garrett LeSage. Windows es marca de Microsoft y GitHub es marca de GitHub.', '. Inter and IBM Plex Mono fonts, OFL license. Lucide icons, ISC license. Tux by Larry Ewing, Simon Budig and Garrett LeSage. Windows is a trademark of Microsoft and GitHub is a trademark of GitHub.')}</p>
      </div>
    </footer>
  );
}

const Capa = ({ y, clase = '', children }) => <g className={`capa ${clase}`} style={{ '--y': `${y}px` }}><path className="grueso" d="M250 20 480 135 480 149 250 264 20 149 20 135Z" /><path className="cara" d="M250 20 480 135 250 250 20 135Z" />{children}</g>;
