# @opencode/desktop-tauri

Shell de escritorio Tauri v2 para la UI Solid de `packages/app`. Durante la migración convive con `packages/desktop` (Rune); cuando la paridad esté cerrada, lo sustituye.

## Prerrequisitos

- Bun 1.4+ y Rust estable.
- **Linux:** `pkg-config` y las librerías de desarrollo de WebKitGTK/GTK:

  ```sh
  sudo apt install -y pkg-config libwebkit2gtk-4.1-dev build-essential curl wget file \
    libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
  ```

  En esta máquina faltan `pkg-config` y `webkit2gtk-4.1`, así que `cargo check` falla hasta instalarlas.
- **macOS:** `xcode-select --install`.
- **Windows:** WebView2 (viene con Windows 10/11) y MSVC Build Tools.

## Uso

```sh
bun install                 # desde la raíz, instala @tauri-apps/cli
bun run --cwd packages/desktop-tauri dev     # tauri dev: levanta Vite (4444) y abre la ventana
bun run --cwd packages/desktop-tauri check   # cargo check del shell
```

En dev la ventana carga `http://127.0.0.1:4444`; la app se conecta al servidor Bun en `http://127.0.0.1:4096` con `VITE_OPENCODE_PASSWORD` (ver `packages/app/src/entry.tsx`).

## Sidecar del servidor

El servidor se empaqueta como `externalBin` con el nombre de prueba `codigoabierto-server` (la app es `codigoabierto`). Para prepararlo:

```sh
bun run --cwd packages/desktop-tauri sidecar
```

El script copia el CLI de OpenCode instalado (`OPENCODE_BIN` o `opencode` del PATH) a `src-tauri/binaries/codigoabierto-server-<triple>`. `OPENCODE_SERVE_PORT` fija el puerto del servidor interno (por defecto, uno libre). Es el mismo binario, así que lee exactamente la misma configuración de OpenCode y no toca la instancia que tengas en marcha. El binario no se commitea: `src-tauri/binaries/` está en `.gitignore`.

## Updater

El shell usa `tauri-plugin-updater`. La config (`plugins.updater` en `tauri.conf.json`) apunta a un endpoint de desarrollo `http://127.0.0.1:4977/latest.json` y lleva una **pubkey de desarrollo**; la clave privada vive fuera del repo (por ejemplo `/tmp/opencode/tauri-updater.key`) y nunca se commitea.

- En dev la comprobación se fuerza con `OPENCODE_CHECK_UPDATES=1`; en release se hace al inicio y desde el menú **Check for updates…**.
- Para publicar actualizaciones hace falta `bundle.createUpdaterArtifacts: true` y firmar con `TAURI_SIGNING_PRIVATE_KEY` y `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
- El endpoint HTTP local requiere `dangerousInsecureTransportProtocol: true`; no usar HTTP en producción.

## Estado

- MVP validado: ventana que carga la UI Solid en dev.
- Sidecar implementado: en release arranca `opencode serve` en un puerto libre, pasa la credencial por `?auth_token=` y lo detiene al salir. `OPENCODE_SIDECAR=1` lo fuerza en debug; `OPENCODE_BIN` elige el ejecutable.
- Pendiente: empaquetar el sidecar como `externalBin`, reutilizar un servidor existente, menús/tray, updater, deep links, notificaciones, terminal y panel de navegador.
