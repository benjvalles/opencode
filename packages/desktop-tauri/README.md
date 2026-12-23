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

## Estado

- MVP validado: ventana que carga la UI Solid en dev.
- Sidecar implementado: en release arranca `opencode serve` en un puerto libre, pasa la credencial por `?auth_token=` y lo detiene al salir. `OPENCODE_SIDECAR=1` lo fuerza en debug; `OPENCODE_BIN` elige el ejecutable.
- Pendiente: empaquetar el sidecar como `externalBin`, reutilizar un servidor existente, menús/tray, updater, deep links, notificaciones, terminal y panel de navegador.
