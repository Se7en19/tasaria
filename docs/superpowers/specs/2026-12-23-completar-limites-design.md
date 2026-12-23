# Completar los límites de Tasaria

Aprobado el 23/12/2026: entrega por versiones y borrador de pedimento para el agente.

**Meta.** Que la app calcule con fuente oficial lo que hoy deja a la persona, sin inventar datos.
**Regla.** "Desconocido" y "0" siguen siendo distintos. Cada dato lleva fuente y fecha.
**Fuera de alcance.** Transmitir pedimentos y decidir por la persona cómo se clasifica su mercancía.

| Versión | Qué agrega | Fuente |
|---|---|---|
| 0.4 | DTA con fundamento, IEPS de 2026 y 2027, tarifa del 14/10/2026 | LFD art. 49, LIEPS arts. 2o. y 14, Acuerdo 189/2026, SNICE |
| 0.5 | Tasas preferenciales por tratado | Acuerdos de tasa aplicable del DOF, uno por tratado |
| 0.6 | Permisos, avisos y NOM por fracción, con su acotación | Anexos 2.2.1 y 2.4.1 de las Reglas de la SE |
| 0.7 | Borrador de pedimento para imprimir | Anexo 22 de las RGCE |

## 0.4
- **IEPS:** la fracción no basta para saber si se causa (depende del azúcar, los grados o la toxicidad). La persona elige el bien en el renglón 6 y la app aplica la tasa, la cuota o ambas.
- Base de la tasa: valor en aduana, IGI, cuota compensatoria y DTA (LIEPS art. 14).
- Gasolinas y diésel se capturan: suman dos cuotas y tienen estímulos semanales.
- **DTA:** la cuota mínima de 2027 no está publicada. Si el 8 al millar es al menos el doble de la de 2026, el mínimo no influye y el renglón queda completo. Si no, falta.

## Alternativas descartadas
- Deducir el IEPS por la fracción: ninguna fuente oficial lo permite sin error.
- Estimar la cuota mínima de 2027 con la inflación: sería un dato inventado.
