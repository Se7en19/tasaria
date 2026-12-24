// Los nueve renglones de la liquidación. Los usan el inicio y la página de cálculo.
// `ejemplo` e `importe` son el caso de regresión de CLAUDE.md, calculado por la app.
export const renglones = [
	{ n: 1, id: '1-valor-comercial', nombre: 'Valor comercial', operacion: 'Cantidad × precio × tipo de cambio', ejemplo: '1000 kg × 28.50 USD × 17.245 MXN/USD', importe: '$491,482.50', fuente: 'Tu captura' },
	{ n: 2, id: '2-incrementables', nombre: 'Incrementables', operacion: 'Cada gasto × su tipo de cambio', ejemplo: '(1500 + 220 + 80) USD × 17.245 MXN/USD', importe: '$31,041.00', fuente: 'Tu captura' },
	{ n: 3, id: '3-valor-en-aduana', nombre: 'Valor en aduana', operacion: '(1) + (2)', ejemplo: '491,482.50 + 31,041.00', importe: '$522,523.50', fuente: 'Calculado' },
	{ n: 4, id: '4-igi', nombre: 'IGI', operacion: 'Tasa × (3)', ejemplo: '35 % × 522,523.50', importe: '$182,883.23', fuente: 'LIGIE, corte 14/10/2026' },
	{ n: 5, id: '5-cuota-compensatoria', nombre: 'Cuota compensatoria', operacion: 'Porcentaje × (3), o captura', ejemplo: 'Cuota sin importe conocido', importe: 'Falta', fuente: 'Listado de la SE, 06/01/2026. Por validar' },
	{ n: 6, id: '6-ieps', nombre: 'IEPS', operacion: 'Tasa × (3 + 4 + 5 + 7), cuota, o ambas', ejemplo: 'Sin bien elegido', importe: 'Falta', fuente: 'LIEPS arts. 2o. y 14, 2026 y 2027. Por validar' },
	{ n: 7, id: '7-dta', nombre: 'DTA', operacion: '8 al millar de (3), mínimo $462', ejemplo: '0.008 × 522,523.50, al peso más cercano', importe: '$4,180.00', fuente: 'Arts. 6o. y 49 LFD, 2026. Por validar' },
	{ n: 8, id: '8-iva', nombre: 'IVA', operacion: '16 % × (3 a 7)', ejemplo: '16 % × 709,586.73, parcial', importe: '$113,533.88', fuente: 'Art. 27 LIVA. Por validar' },
	{ n: 9, id: '9-prv-y-cnt', nombre: 'PRV y CNT', operacion: '$310 + $290 + $96 de IVA', ejemplo: 'Cuota fija', importe: '$696.00', fuente: 'Sin fuente citada. Por validar' },
];

const ingles = [
	['1-commercial-value', 'Commercial value', 'Quantity × price × exchange rate', '1000 kg × 28.50 USD × 17.245 MXN/USD', '$491,482.50', 'Your input'],
	['2-additions-to-value', 'Additions to value', 'Each expense × its exchange rate', '(1500 + 220 + 80) USD × 17.245 MXN/USD', '$31,041.00', 'Your input'],
	['3-customs-value', 'Customs value', '(1) + (2)', '491,482.50 + 31,041.00', '$522,523.50', 'Calculated'],
	['4-igi', 'IGI', 'Rate × (3)', '35 % × 522,523.50', '$182,883.23', 'LIGIE, as of 14/10/2026'],
	['5-anti-dumping-duty', 'Anti-dumping duty', 'Percentage × (3), or your input', 'Duty with no known amount', 'Missing', 'Ministry of Economy list, 06/01/2026. Not yet validated'],
	['6-ieps', 'IEPS', 'Rate × (3 + 4 + 5 + 7), fee, or both', 'No good chosen', 'Missing', 'IEPS Law arts. 2 and 14, 2026 and 2027. Not yet validated'],
	['7-dta', 'DTA', '0.8 % of (3), minimum $462', '0.008 × 522,523.50, to the nearest peso', '$4,180.00', 'Arts. 6 and 49 Federal Duties Law, 2026. Not yet validated'],
	['8-vat', 'VAT', '16 % × (3 to 7)', '16 % × 709,586.73, partial', '$113,533.88', 'Art. 27 VAT Law. Not yet validated'],
	['9-prv-and-cnt', 'PRV and CNT', '$310 + $290 + $96 VAT', 'Flat fee', '$696.00', 'No cited source. Not yet validated'],
];
export const renglonesDe = (en: boolean) =>
	en ? ingles.map(([id, nombre, operacion, ejemplo, importe, fuente], i) => ({ n: i + 1, id, nombre, operacion, ejemplo, importe, fuente })) : renglones;
