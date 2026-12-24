# Firma digital para Windows

Estado al 23/12/2026: **sin firma**. Windows SmartScreen puede avisar al abrir el instalador.

## Lo que hay que saber

- Ninguna firma quita el aviso de inmediato. Desde 2024, los certificados OV y EV acumulan reputación con las descargas.
- SignPath Foundation firma gratis proyectos de código abierto. El nombre del editor será «SignPath Foundation».
- Azure Artifact Signing no admite personas en México. Un certificado OV cuesta de 150 a 300 USD al año.
- La Microsoft Store firma gratis los paquetes MSIX. No firma un `.exe`, así que habría que cambiar el formato.

Fuentes: [condiciones de SignPath](https://signpath.org/terms) y [opciones de firma de Microsoft](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options).

## Riesgo principal

SignPath pide licencias aprobadas por la OSI «without commercial dual-licensing for all components». Tasaria es Apache 2.0, pero usa Slint con su licencia gratuita, y Slint también vende una licencia comercial. Hay que preguntar antes de solicitar.

## Paso 1. Preguntar a SignPath

Correo para support@signpath.io:

> Subject: Eligibility question before applying: open source project using Slint
>
> Hello. I maintain an Apache-2.0 desktop app, https://github.com/Se7en19/tasaria, written in Rust with the Slint UI toolkit. Slint is offered under GPL-3.0, a royalty-free license or a commercial license. We use the royalty-free license.
>
> Your terms require OSI-approved licenses "without commercial dual-licensing for all components". Does a third-party library with this licensing make the project ineligible? If it does, would using Slint under its GPL-3.0 option change the answer?
>
> Thank you.

Usar Slint con GPL-3.0 obliga a distribuir la app completa bajo GPL-3.0. Es una decisión de licencia: no la cambies solo para firmar sin revisarlo.

## Paso 2. Solicitar

Si la respuesta es favorable, en https://signpath.org/apply. Antes:

- [x] Verificación en dos pasos en GitHub (24/12/2026).
- [x] El flujo «Instalador de Windows» (`.github/workflows/windows.yml`) termina bien en GitHub (23/12/2026).
- [ ] El instalador de ese flujo se probó en un equipo con Windows.
- [ ] La sección de abajo está publicada en la página de inicio y en la de descarga.

Ya se cumple: repositorio público, versión publicada, desinstalador y nombre y versión de producto en los dos `.exe`.

## Paso 3. Después de la aprobación

No publiques este texto como hecho antes de que SignPath acepte el proyecto.

> **Code signing policy.** Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).
> Committers, reviewers and approvers: [Se7en19](https://github.com/Se7en19).
> This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

Luego se agrega al flujo la firma en dos pasos: primero `Tasaria.exe`, después el instalador (`TASARIA_EXE` evita volver a compilar).

## Si Defender lo marca como virus

SmartScreen dice «Windows protegió su PC». Si en cambio el antivirus nombra una amenaza, es un falso positivo: envía el instalador en https://www.microsoft.com/en-us/wdsi/filesubmission como «Software developer». Es gratis.
