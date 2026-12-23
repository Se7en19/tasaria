// Ejemplo editable de la portada: 7304.19.01, China, FOB, USD, 2026.
// Repite las reglas de src/calculo.rs para este caso. Si cambian allá, cambian aquí.
// Comprobación: node herramientas/prueba_cuenta.mjs

const U = 10n ** 16n; // un peso. Enteros exactos: 1000 × 28.50 × 17.245 no pierde centavos.
const GASTOS_USD = 1800n; // flete 1500, seguro 220 y otros 80
const IGI = 35n, DTA_MINIMO = 462n, PRV_CNT = 696n;

/** null: vacío. undefined: no es un número válido. BigInt: valor × 10^4. */
export function numero(texto) {
  const t = texto.trim().replace(/^\$\s*/, '');
  if (!t) return null;
  if (!/^(\d{1,3}(,\d{3})+|\d+)(\.\d{0,4})?$/.test(t)) return undefined;
  const [entero, decimales = ''] = t.replaceAll(',', '').split('.');
  const n = BigInt(entero + decimales.padEnd(4, '0'));
  return n <= 10n ** 13n ? n : undefined;
}

export function pesos(v) {
  const centavos = (v + U / 200n) / (U / 100n);
  return `$${(centavos / 100n).toString().replace(/\B(?=(\d{3})+$)/g, ',')}.${(centavos % 100n).toString().padStart(2, '0')}`;
}

/** Entradas en 10^4. `null` es un dato desconocido y nunca cuenta como cero. */
export function liquidar({ cantidad, precio, tc, cuota, ieps }) {
  if (cantidad == null || precio == null || tc == null) return null;
  const comercial = cantidad * precio * tc * 10n ** 4n;
  const gastos = GASTOS_USD * tc * 10n ** 12n;
  const aduana = comercial + gastos;
  const igi = (aduana * IGI) / 100n;
  const ochoAlMillar = ((aduana * 8n) / 1000n + U / 2n - 1n) / U; // hasta 50 centavos baja (LFD art. 6o.)
  const dta = (ochoAlMillar > DTA_MINIMO ? ochoAlMillar : DTA_MINIMO) * U;
  const c = cuota == null ? null : cuota * 10n ** 12n;
  const i = ieps == null ? null : ieps * 10n ** 12n;
  const iva = ((aduana + igi + (c ?? 0n) + (i ?? 0n) + dta) * 16n) / 100n;
  const prv = PRV_CNT * U;
  const suma = igi + (c ?? 0n) + (i ?? 0n) + dta + iva + prv;
  const faltan = [c === null && 'cuota compensatoria', i === null && 'IEPS'].filter(Boolean);
  return { comercial, gastos, aduana, igi, cuota: c, ieps: i, dta, iva, prv, total: ((suma + U / 2n) / U) * U, faltan };
}

if (typeof document !== 'undefined') {
  const raiz = document.querySelector('.liquidacion');
  const campos = [...raiz.querySelectorAll('input')];
  const poner = (nombre, texto) => { raiz.querySelector(`[data-v="${nombre}"]`).textContent = texto; };
  const actualizar = () => {
    const e = {};
    for (const campo of campos) {
      const n = numero(campo.value);
      campo.setAttribute('aria-invalid', String(n === undefined));
      e[campo.name] = n;
    }
    const mal = campos.some((c) => c.getAttribute('aria-invalid') === 'true');
    raiz.querySelector('.error').hidden = !mal;
    const r = mal ? null : liquidar(e);
    for (const k of ['comercial', 'gastos', 'aduana', 'igi', 'dta', 'iva', 'prv']) poner(k, r ? pesos(r[k]) : '—');
    raiz.querySelector('.parcial').hidden = !r?.faltan.length;
    const texto = (n) => campos.find((c) => c.name === n).value.trim();
    if (r) {
      poner('cuenta-comercial', `${texto('cantidad')} × ${texto('precio')} USD × ${texto('tc')}`);
      poner('cuenta-gastos', `Flete 1,500, seguro 220 y otros 80 USD × ${texto('tc')}`);
    }
    poner('titulo', !r ? 'Sin total' : r.faltan.length ? 'Total parcial' : 'Total');
    poner('total', r ? pesos(r.total) : '—');
    poner('nota', !r ? 'Falta el valor' : r.faltan.length ? `Falta: ${r.faltan.join(', ')}` : 'No falta ningún dato del ejemplo');
  };
  raiz.addEventListener('input', actualizar);
  actualizar(); // el navegador puede conservar lo escrito al volver a la página
}
