---
title: Privacy and files
description: Storage, encryption and backup of your operations, and what the app does not do with them.
---

The app works without internet, does not send your operations and has no telemetry. It has a single connection, [the check for new versions](#internet-connection), which is off when you install. The links under **Acerca de** (About) open in your browser. The site has its [privacy notice](/documentacion/en/aviso-de-privacidad/).

## Where the data lives

| System | File |
|---|---|
| Linux | `~/.local/share/tasaria/operaciones.json` |
| Windows | `%APPDATA%\tasaria\operaciones.json` |

**Ajustes > Archivos** (Settings > Files) shows the exact path and opens the folder. The file holds your operations, favorites and settings. If you fill in the [pedimento](/documentacion/en/pedimento/) or importer details, it also stores the RFC, CURP and addresses you type. Each operation also keeps its [previous versions](/documentacion/en/operaciones/#saved-changes), which can include that data; they are deleted with the operation. [Invoices](/documentacion/en/factura/) are read on your computer and no copy is kept.

## Internet connection

Entering data, calculating, searching the tariff, reading invoices, exporting and backing up all work without internet. The app's only connection asks GitHub for the latest published version of Tasaria.

It happens in two cases:

- You turn on **Ajustes > Acerca de > Avisar de versiones nuevas** (Settings > About > Tell me about new versions). It asks once each time you open the app.
- You select **Buscar ahora** (Check now). It asks at that moment.

If you do neither, the app does not connect. Without internet the check fails and everything else keeps working.

| | |
|---|---|
| What it sends | A request to `api.github.com` with the name "Tasaria" |
| What GitHub sees | Your IP address, the date and the time |
| What it does not send | Your operations, your settings, the version you use or any identifier |
| What we receive | Nothing. We have no server that receives or stores that check |
| What stays on your computer | Only whether the notice is on or off |

### How the check is protected

- It is encrypted with TLS and requires a valid GitHub certificate. If the certificate is not valid, the check is cancelled.
- It does not follow redirects to other servers.
- It stops after 8 seconds or if the response is too large.
- It uses only the version number from the response. It does not show other text or run anything.
- It does not download or install. The button opens a fixed address, written inside the app, in your browser.

We tested this connection with expired, fake and mismatched certificates, and with tampered responses: the app rejected them. This was our own review, not one by an independent specialist, and no review guarantees that there are no flaws. The code is in [`src/version.rs`](https://github.com/Se7en19/tasaria/blob/main/src/version.rs).

The check does not verify the installer you download afterwards. Each version publishes its checksums in `SHA256SUMS`: they help detect a download that was damaged or altered on the way.

## Encryption

Your data is stored on your computer encrypted with AES-256-GCM. The key is random and stays in your session's keyring: Credential Manager on Windows or the secret service on Linux. That is why Tasaria opens without asking.

The first time, the app shows a **recovery code**.

1. Select **Guardar PDF** (Save PDF) and choose a folder, or select **Copiar** (Copy).
2. Keep the code off this computer. For example, printed or in a password manager.
3. Type the last 4 characters and select **Continuar** (Continue).

You need the code if you change computers, if the keyring fails or if you forget your password.

:::danger
If you lose the code and cannot open Tasaria on your computer either, your data cannot be recovered. The authors keep no copy.
:::

### Password

Optional, and recommended if other people use your session. Create it under **Ajustes > Seguridad**, with 12 characters or more. The key then leaves the keyring and Tasaria asks for the password every time it opens.

Creating or changing the password does not change the key of your data. If someone else learned your password, or used your session before you created it, do this:

1. Change the password.
2. Create a [new code](#new-code). This step changes the key.

Earlier copies of the file still open with the old password or code.

### New code

If you lost the code or it was exposed, create another one under **Ajustes > Seguridad**. The old one stops opening your file, but still opens backups and copies made before.

### What encryption does not protect

- The PDF, CSV and HTML files you export, and the code sheet.
- Backups and copies made with version 1.0.0 or earlier. Delete them if you no longer need them. A disk may keep traces of the old file.
- Your open session. Another program running in it can request the key.
- The clipboard. If you select **Copiar**, the code stays there: paste it and clear the history.
- A computer with malware.

No independent specialist has audited this encryption. If you keep client data, encrypt the disk too. Read the [terms](/documentacion/en/terminos/#cifrado-y-código-de-recuperación).

### Technical details

Each save uses a new nonce and authenticates the file header. The code and password each protect a copy of the key with Argon2id (64 MiB, 3 passes). The app uses the [RustCrypto](https://github.com/RustCrypto) libraries.

## Back up

Under **Ajustes > Archivos**, select **Respaldar**. The app saves `Respaldo de Tasaria.json` in your export folder, with operations, favorites, default values and importer details.

The backup is encrypted. It opens with the code or password you had when you made it, so keep that code too.

## Restore

1. Under **Ajustes > Archivos**, select **Restaurar**.
2. Choose the backup. If it comes from another computer or code, the app asks for its code or password.
3. Confirm. The operations in the backup replace the current ones.

Before replacing, the app saves what you had in `Antes de restaurar.json`, next to `operaciones.json`. If the file is not a Tasaria backup, nothing changes. Unencrypted backups from version 1.0.0 can also be restored.

## Delete all

**Borrar todo** removes saved operations and asks for confirmation. Files you already exported stay where they are.

## Use another folder

The `TASARIA_DATOS` variable changes the data folder:

```sh
TASARIA_DATOS=/path/for/tests tasaria
```

## Damaged file

If the app cannot read the file, it tells you and does not replace it. Select **Empezar de nuevo**: the app opens empty and keeps the damaged file as `Operaciones sin abrir 1.json`. Then restore your backup.
