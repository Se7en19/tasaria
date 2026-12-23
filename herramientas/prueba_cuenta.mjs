import assert from 'node:assert/strict';
import { liquidar, numero, pesos } from '../landing/cuenta.js';

const base = { cantidad: numero('1000'), precio: numero('28.50'), tc: numero('17.2450'), cuota: null, ieps: null };
const r = liquidar(base);
// Caso de regresión de CLAUDE.md, con el redondeo de la app.
assert.deepEqual(
  [r.comercial, r.gastos, r.aduana, r.igi, r.dta, r.iva, r.prv, r.total].map(pesos),
  ['$491,482.50', '$31,041.00', '$522,523.50', '$182,883.23', '$4,181.00', '$113,534.04', '$696.00', '$301,294.00'],
);
assert.deepEqual(r.faltan, ['cuota compensatoria', 'IEPS']);
// Con 0 confirmado el importe es el mismo, pero ya no falta nada.
const completo = liquidar({ ...base, cuota: 0n, ieps: 0n });
assert.deepEqual([pesos(completo.total), completo.faltan], ['$301,294.00', []]);
// La cuota entra a la base del IVA: 1000 + 160.
assert.equal(pesos(liquidar({ ...base, cuota: numero('1,000'), ieps: 0n }).total), '$302,454.00');
// DTA mínimo.
assert.equal(pesos(liquidar({ ...base, cantidad: numero('1') }).dta), '$462.00');
assert.equal(liquidar({ ...base, tc: null }), null);
assert.equal(numero(''), null);
for (const mal of ['28,50', 'abc', '-1', '1,00', '1.23456', '99999999999']) assert.equal(numero(mal), undefined, mal);
console.log('cuenta.js: correcto');
