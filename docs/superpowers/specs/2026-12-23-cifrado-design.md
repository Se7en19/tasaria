# Cifrado de los datos (versión 1.1.0)

Estado: **aprobado y programado** en la 1.1.0. Argon2id corre en el hilo de la ventana, no aparte: la pausa es breve.

## Para qué
Quien robe el disco o copie `operaciones.json` no debe leer operaciones ni datos de clientes. La persona no debe depender de recordar una contraseña.

**Fuera de alcance:** proteger de alguien con la sesión abierta o de un virus en ella; cifrar PDF, CSV y HTML exportados; recuperación por servidor o correo.

## Caminos considerados
1. **Contraseña obligatoria.** Funciona igual en todos los equipos, pero olvidarla o elegir una débil es lo más probable.
2. **Solo el llavero del sistema.** Muy cómodo, pero al cambiar de equipo se pierden los datos.
3. **Elegido: llavero, código de recuperación y contraseña opcional.** Cuesta más programarlo y cubre los dos riesgos anteriores.

## Llaves
- Una llave de datos de 256 bits, al azar, cifra el contenido con AES-256-GCM. Cada guardado usa un nonce nuevo.
- La llave se guarda en el llavero: Administrador de credenciales en Windows, Llavero en macOS, Secret Service en Linux.
- El archivo lleva la misma llave cifrada con el código y, si existe, con la contraseña. Cada una pasa por Argon2id (64 MiB, 3 vueltas) con su propia sal.
- Código: 26 caracteres al azar (130 bits), en grupos, sin letras que se confundan. Al escribirlo se ignoran guiones, espacios y mayúsculas.
- Con contraseña activa, la llave **se quita del llavero**. Si no, la contraseña no protegería nada.
- Un código nuevo crea una llave nueva y vuelve a cifrar el archivo. El código anterior solo abre respaldos anteriores. Con contraseña activa, también la pide.
- Cambiar o quitar la contraseña exige la actual o el código. Mínimo 12 caracteres, sin reglas de símbolos.

## Archivo
`operaciones.json` conserva su nombre: `version: 2`, identificador del archivo, candados, nonce y contenido cifrado. La cabecera se autentica con GCM.

**`version: 2` es obligatorio.** La 1.0.0 ignora los campos que no conoce: sin ese número tomaría el archivo por uno vacío y lo reemplazaría al guardar. Con él, avisa que es de una versión más nueva y no lo toca. Lleva prueba.

## Flujos
**Primera vez, o al venir de la 1.0.0**
1. Muestra el código, con **Guardar PDF** y **Copiar**. Aviso: no lo dejes solo en este equipo.
2. Pide los últimos 4 caracteres.
3. Guarda la llave en el llavero y la vuelve a leer para comprobarla.
4. Cifra en un archivo temporal, lo descifra para comprobarlo y reemplaza el anterior.

Si se cierra antes del paso 4, el archivo anterior queda intacto y la app vuelve a preguntar. No queda copia sin cifrar.

**Sin llavero** (algunos Linux): en el paso 1 también pide crear una contraseña, que se usa al abrir.

**Al abrir:** con la llave en el llavero, entra directo. Si falta, muestra una pantalla que pide el código o la contraseña. Nunca crea una llave nueva para un archivo cifrado que ya existe. Tras entrar con el código, devuelve la llave al llavero o permite crear otra contraseña.

**Sin código ni acceso:** **Empezar de nuevo** cambia el nombre del archivo cifrado y abre uno vacío. No borra nada.

**Respaldos:** salen cifrados. Restaurar uno de otro equipo pide su código o su contraseña; el contenido se vuelve a cifrar con la llave actual. Los respaldos sin cifrar de la 1.0.0 se aceptan. `Antes de restaurar.json` también queda cifrado, salvo que lo actual esté dañado: entonces se copia tal cual.

**Ajustes → Seguridad:** estado del cifrado, crear código nuevo, y crear, cambiar o quitar la contraseña.

## Código
- `src/boveda.rs` (nuevo): llaves, candados, cifrar y descifrar. Sin interfaz.
- `src/almacen.rs`: `leer`, `escribir`, `respaldo` y `restaurar` pasan por la bóveda. Dos ventanas siguen sin pisarse; si otra cambió la llave, la app pide abrir de nuevo.
- `ui/`: pantalla de bienvenida y desbloqueo, y la sección Seguridad.
- El llavero va detrás de una función sustituible, para que las pruebas no toquen el real.
- Argon2id corre fuera del hilo de la interfaz.
- Dependencias: `aes-gcm` 0.11, `argon2` 0.6, `keyring` 4 y `zeroize`; licencias MIT o Apache-2.0. Se agregan a `recursos/LICENCIAS.txt`. Nada de criptografía propia.

## Pruebas
- Cifrar y abrir por llavero, código y contraseña.
- Un byte cambiado, un código equivocado o un archivo cortado: error, y el archivo no cambia.
- La lógica de lectura de la 1.0.0 rechaza el archivo nuevo.
- Migración completa, interrumpida y sin llavero.
- Llave ausente del llavero: pide el código y no crea otra.
- El código anterior no abre el archivo nuevo. Respaldo de otro equipo.
- Ningún nombre de operación aparece en claro en la carpeta de datos.
- Prueba manual del llavero en Linux y en Windows real.

## Textos que cambian
Página, `privacidad.md`, `pedimento.md`, operaciones, aviso de privacidad, términos, README, CHANGELOG y `CLAUDE.md`. Hoy dicen que el archivo no está cifrado. No se promete "seguridad total".

## Límites que se dirán a la persona
- Sin acceso al equipo y sin código, nadie recupera los datos.
- Los respaldos anteriores y los archivos exportados siguen sin cifrar. En un SSD pueden quedar restos del archivo viejo: conviene cifrar también el disco.
- En una sesión abierta, otros programas pueden pedir la llave al llavero.
- Antes de anunciarlo como servicio, conviene una revisión de seguridad externa.
