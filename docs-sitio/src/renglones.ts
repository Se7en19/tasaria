// Los nueve renglones de la liquidación. Los usan el inicio y la página de cálculo.
// `ejemplo` e `importe` son el caso de regresión de CLAUDE.md, calculado por la app.
export const renglones = [
	{ n: 1, id: '1-valor-comercial', nombre: 'Valor comercial', operacion: 'Cantidad × precio × tipo de cambio', ejemplo: '1000 × 28.50 USD × 17.245', importe: '$491,482.50', fuente: 'Tu captura' },
	{ n: 2, id: '2-incrementables', nombre: 'Incrementables', operacion: 'Cada gasto × su tipo de cambio', ejemplo: '(1500 + 220 + 80) USD × 17.245', importe: '$31,041.00', fuente: 'Tu captura' },
	{ n: 3, id: '3-valor-en-aduana', nombre: 'Valor en aduana', operacion: '(1) + (2)', ejemplo: '491,482.50 + 31,041.00', importe: '$522,523.50', fuente: 'Calculado' },
	{ n: 4, id: '4-igi', nombre: 'IGI', operacion: 'Tasa × (3)', ejemplo: '35 % × 522,523.50', importe: '$182,883.23', fuente: 'LIGIE, corte 14/10/2026' },
	{ n: 5, id: '5-cuota-compensatoria', nombre: 'Cuota compensatoria', operacion: 'Porcentaje × (3), o captura', ejemplo: 'Cuota sin importe conocido', importe: 'Falta', fuente: 'Listado de la SE, 06/01/2026. Por validar' },
	{ n: 6, id: '6-ieps', nombre: 'IEPS', operacion: 'Tasa × (3 + 4 + 5 + 7), cuota, o ambas', ejemplo: 'Sin bien elegido', importe: 'Falta', fuente: 'LIEPS arts. 2o. y 14, 2026 y 2027. Por validar' },
	{ n: 7, id: '7-dta', nombre: 'DTA', operacion: '8 al millar de (3), mínimo $462', ejemplo: '0.008 × 522,523.50, al peso más cercano', importe: '$4,180.00', fuente: 'Arts. 6o. y 49 LFD, 2026. Por validar' },
	{ n: 8, id: '8-iva', nombre: 'IVA', operacion: '16 % × (3 a 7)', ejemplo: '16 % × 709,586.73, parcial', importe: '$113,533.88', fuente: 'Art. 27 LIVA. Por validar' },
	{ n: 9, id: '9-prv-y-cnt', nombre: 'PRV y CNT', operacion: '$310 + $290 + $96 de IVA', ejemplo: 'Cuota fija', importe: '$696.00', fuente: 'Sin fuente citada. Por validar' },
];
