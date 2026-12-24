'use client';
import { useState } from 'react';
import { liquidar, numero, pesos } from '../lib/cuenta';
import { useT } from '../lib/idioma';

export default function Liquidacion() {
  const t = useT();
  const [e, setE] = useState({ cantidad: '1000', precio: '28.50', tc: '17.2450', cuota: '', ieps: '' });
  const n = Object.fromEntries(Object.entries(e).map(([k, v]) => [k, numero(v)]));
  const mal = Object.values(n).includes(undefined);
  const r = mal ? null : liquidar(n);
  const v = (k) => (r ? pesos(r[k]) : t('Sin dato', 'No data'));
  const campo = (name, extra) => ({ name, value: e[name], inputMode: 'decimal', autoComplete: 'off', 'aria-invalid': n[name] === undefined, onChange: (x) => setE({ ...e, [name]: x.target.value }), ...extra });
  const falta = { 'cuota compensatoria': t('cuota compensatoria', 'anti-dumping duty'), IEPS: 'IEPS' };
  const renglones = [
    [t('Valor comercial', 'Commercial value'), v('comercial'), `${e.cantidad} kg × ${e.precio} USD × ${e.tc} MXN/USD`],
    [t('Incrementables', 'Additions to value'), v('gastos'), t(`Flete 1,500, seguro 220 y otros 80 USD × ${e.tc} MXN/USD`, `Freight 1,500, insurance 220 and other 80 USD × ${e.tc} MXN/USD`)],
    [t('Valor en aduana', 'Customs value'), v('aduana'), '(1) + (2)'],
    ['IGI', v('igi'), t('35 % × (3). Tasa general de la LIGIE, corte 14/10/2026.', '35 % × (3). General LIGIE rate, as of 14/10/2026.')],
    [t('Cuota compensatoria', 'Anti-dumping duty'), 'cuota', t('La fracción aparece en el listado de la SE del 06/01/2026. Captura el importe en pesos.', 'The tariff item is on the Ministry of Economy list of 06/01/2026. Enter the amount in pesos.')],
    ['IEPS', 'ieps', t('Depende del producto. Captura 0 si no aplica. En la aplicación eliges el bien y se calcula.', 'Depends on the product. Enter 0 if it does not apply. In the app you choose the good and it is calculated.')],
    ['DTA', v('dta'), t('8 al millar de (3), mínimo $462 en 2026. Arts. 6o. y 49 LFD, por validar.', '0.8 % of (3), minimum $462 in 2026. Arts. 6 and 49 of the Federal Duties Law, not yet validated.')],
    [t('IVA', 'VAT'), v('iva'), t('16 % × (3 a 7). Art. 27 LIVA, por validar.', '16 % × (3 to 7). Art. 27 of the VAT Law, not yet validated.')],
    [t('PRV y CNT', 'PRV and CNT'), v('prv'), t('Prevalidación $310, contraprestación $290 e IVA $96. Por validar.', 'Pre-validation $310, service fee $290 and VAT $96. Not yet validated.')],
  ];
  return (
    <form className="liquidacion" aria-label={t('Liquidación de ejemplo', 'Sample assessment')} onSubmit={(x) => x.preventDefault()}>
      <div className="datos">
        <p className="ejemplo">{t('Tubos de acero de China, FOB', 'Steel tubes from China, FOB')} <code>7304.19.01</code></p>
        <label>{t('Cantidad, kilos', 'Quantity, kilograms')}<input {...campo('cantidad')} /></label>
        <label>{t('Precio por kilo, USD', 'Price per kilogram, USD')}<input {...campo('precio')} /></label>
        <label>{t('Tipo de cambio, MXN por USD', 'Exchange rate, MXN per USD')}<input {...campo('tc')} /></label>
        <p className="error" role="alert" hidden={!mal}>{t('Ingresa un número válido. Usa punto decimal, con un máximo de cuatro decimales.', 'Enter a valid number. Use a decimal point, with up to four decimals.')}</p>
        <div className="total" role="status">
          <span>{!r ? t('Sin total', 'No total') : r.faltan.length ? t('Total parcial', 'Partial total') : 'Total'}</span>
          <strong>{v('total')}{r && <small> MXN</small>}</strong>
          <span>{!r ? t('Falta el valor', 'The value is missing') : r.faltan.length ? `${t('Falta', 'Missing')}: ${r.faltan.map((f) => falta[f]).join(', ')}` : t('No faltan datos en este ejemplo', 'Nothing is missing in this example')}</span>
        </div>
      </div>
      <div className="renglones">
        <p className="moneda">{t('Importes en pesos mexicanos (MXN)', 'Amounts in Mexican pesos (MXN)')}</p>
        {renglones.map(([nombre, importe, cuenta], i) => (importe === 'cuota' || importe === 'ieps' ? (
          <div className="fila" key={nombre}>
            <span className="n">{i + 1}</span><label htmlFor={importe}>{nombre}</label>
            <input id={importe} placeholder={t('Falta', 'Missing')} aria-describedby={`nota-${importe}`} {...campo(importe)} />
            <p id={`nota-${importe}`}>{cuenta}</p>
          </div>
        ) : (
          <details name="cuenta" key={nombre} open={i === 3 || undefined}>
            <summary><span className="n">{i + 1}</span><span>{nombre}</span><span className="importe">{i === 7 && r?.faltan.length > 0 && <span className="falta">{t('parcial', 'partial')}</span>} {importe}</span></summary>
            <p>{cuenta}</p>
          </details>
        )))}
      </div>
    </form>
  );
}
