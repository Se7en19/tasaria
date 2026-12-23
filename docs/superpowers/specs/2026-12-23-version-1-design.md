# Tasaria 1.0

Aprobado el 23/12/2026: quitar las cuentas, cuatro funciones nuevas, cuatro ajustes y temas de color.

**Meta.** Cerrar los límites de tratados y permisos con datos oficiales, y que cada persona adapte la app.
**Regla.** "Desconocido" y "0" siguen siendo distintos. Nada sale del equipo.

| Parte | Qué hace |
|---|---|
| Cuentas | Se quitan de la app, del sitio y de la documentación. El aviso de privacidad queda corto y sin domicilio. |
| Tratados | T-MEC, TLCUEM y TIPAT. La persona elige el trato en el renglón del IGI. Cambia el IGI y el DTA. |
| Permisos y NOM | Reglas de la Secretaría de Economía por fracción y NICO, en la tarifa, el cálculo y el pedimento. |
| Respaldo | Un archivo JSON. Restaurar pregunta y guarda antes una copia de lo actual. |
| Comparar | Dos o tres operaciones, línea por línea, con la diferencia contra la primera. |
| Ajustes | Valores iniciales, importador, carpetas y borrado, tamaño de texto y temas de color. |

## Decisiones
- **La app nunca aplica un tratado sola.** El origen no basta: hace falta una certificación válida.
- Fracción fuera de las listas del acuerdo: exenta. Con varias tasas, cupo o condición: "Falta", con las opciones a la vista.
- Fracciones creadas después de 2022 y capítulo 98: "Falta" si el acuerdo no las lista.
- Si la tasa general es menor que la preferencial, se usa la general.
- DTA: exento con el T-MEC (regla 5.1.4 de las RGCE); cuota fija con el TLCUEM y el TIPAT (regla 5.1.5).
- Permisos: solo Secretaría de Economía. La pantalla dice que faltan las demás dependencias.
- El tamaño de texto va en los tokens de `Tema`. La escala de la ventana la reinicia el sistema al cambiar de monitor.
- `rfd` abre el selector de archivos del sistema. Se van `ureq` y `keyring`.

## Descartado
- Cifrar el respaldo: exige una contraseña que, si se pierde, pierde los datos. La pantalla avisa que el archivo no va cifrado.
- Sincronizar o respaldar en la nube: rompe la regla de confidencialidad.
