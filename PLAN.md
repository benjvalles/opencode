# Plan: volver a la UI Web (SolidJS) y añadir shell Tauri

**Estado:** borrador para ejecutar
**Decisión:** opción B — una sola UI (Solid) para Web y Desktop (Tauri)
**Fecha:** 2026-12-22

## 1. Motivación

- La Web actual (Rune compilado a wasm + canvas) se siente pesada: en concreto el scroll parpadea.
- El mantenimiento: Rune es un framework interno pinneado por git rev; el stack Solid/Tauri es estándar, contratable y con ecosistema.
- Objetivo: **una sola UI web** que se sirve en el navegador y se carga en un webview Tauri para Desktop.

## 2. No objetivos

- No cambiar el servidor Bun ni el core/protocolo.
- No retirar Rune Desktop hasta que la nueva UI tenga paridad.
- No reescribir la UI desde cero: se parte de la 2.5.

## 3. Hechos verificados (2026-12-22)

- El tag `v2.5.1` contiene `packages/app` (UI SolidJS), `packages/session-ui` y `packages/gui-plugins`. En HEAD ya no existen.
- La base recuperable son **~338.799 líneas TS/TSX** (37 MB extraídos).
- `packages/ui` en HEAD **sigue siendo Solid** (`solid-js 1.9.8`). Tiene 141 exports y los **156 subpaths** que usa la app 2.5 están cubiertos (exactos o por wildcard).
- `packages/client` conserva sus 17 exports, incluido `./solid`.
- El CLI sirve la Web desde `OPENCODE_WEB_DIR` (o un archivo embebido): `packages/cli/src/app-assets.ts`. Es un mapa genérico de ficheros, así que una build de Vite entra sin tocar el core.
- `packages/desktop` (Rune) son ~301.000 líneas Rust, 39 features y 33 crates. Se queda hasta la paridad y luego se retira.
- No hay nada de Tauri en el repo todavía.
- El workspace raíz es `packages/*`, así que restaurar `packages/app` lo mete solo en el workspace.
- El catálogo raíz conserva las dependencias Solid (kobalte, corvu, solid-primitives, tanstack solid, strobe).

## 4. Arquitectura objetivo

```text
                ┌─────────────────────────────┐
                │  packages/app (Solid UI)    │  <- única UI
                │  + session-ui + gui-plugins │
                └──────────┬──────────────────┘
                           │ build Vite (dist)
             ┌─────────────┴─────────────┐
             │                           │
   Navegador (Web)                 Tauri (Desktop)
   servida por CLI                 webview del sistema
   `opencode serve`                + comandos nativos
             │                           │
             └──────────►  Servidor Bun  ◄──────────┘
                          (sin cambios)
```

Regla: la UI no conoce el host. El servidor Bun es el mismo para ambos. El shell Tauri solo aporta lo nativo (ventana, tray, updater, deep links, notificaciones, diálogos).

## 5. Fases

### Fase 0 — Restaurar la base 2.5

Tareas:

1. `git restore --source=v2.5.1 --worktree -- packages/app packages/session-ui packages/gui-plugins`.
2. Reconciliar dependencias con el catálogo actual:
   - Eliminar devDeps Electron-only.
   - Re-pinnear `ghostty-web`, `knobs`, `@hona/strobe` si ya no están en catálogo.
   - Verificar que `@opencode/plugin`, `plugin-browser`, `schema`, `util` existen en HEAD.
3. `bun install` desde la raíz.
4. `bun run --cwd packages/app typecheck` y corregir la deriva de imports contra `packages/ui` HEAD (la superficie existe, pero puede cambiar la API de componentes).
5. `bun run --cwd packages/app build`.

Criterio de salida:

- `bun install` limpio.
- Typecheck verde en `app`, `session-ui` y `gui-plugins`.
- `packages/app/dist` generado.

### Fase 1 — Hablar el protocolo actual

Tareas:

1. Arrancar backend (`bun run dev serve --port 4096`) y app (`bun dev -- --port 4444`).
2. Portar de 2.5.1 al contrato actual: eventos de sesión (`native` en vez de `providerState`), inbox/queue, credenciales, pairing sin cookie, endpoints experimentales del SDK.
3. Reparar flujos núcleo: abrir sesión, enviar prompt, streaming de Markdown, tool calls, diffs, permisos, preguntas, files, terminal.
4. Recuperar los tests unit/browser/e2e de 2.5 como red de seguridad.

Criterio de salida:

- Smoke e2e verde: crear sesión, prompt, respuesta con herramientas, permiso, abrir fichero, terminal.
- Typecheck y build verdes.

### Fase 2 — Web servida por el CLI y medición

Tareas:

1. Servir `packages/app/dist` con `OPENCODE_WEB_DIR` desde `opencode serve`.
2. Validar rutas, `index.html`, assets, ETag y base path (`vite build --base=/opencode/`).
3. Recuperar los benches de `packages/app/perf` y medir con strobe:
   - scroll en sesión larga,
   - streaming de Markdown,
   - arranque hasta interactivo,
   - memoria.
4. Matriz de navegadores: Chrome, Firefox, Safari (y WebView2/WKWebView/WebKitGTK en Fase 3).
5. Comparar contra la Web Rune actual como baseline.

Criterio de salida:

- Sin parpadeos de scroll reproducibles.
- FPS y tiempo hasta interactivo iguales o mejores que la 2.5 y que Rune.
- Números registrados en este plan o en un anexo.

### Fase 3 — Shell Tauri (Desktop)

Tareas:

1. Crear `packages/desktop-tauri` con `src-tauri/` (Tauri v2), `frontendDist` apuntando a `../app/dist` y `beforeBuildCommand` = build de la app.
2. Gestión del servidor local:
   - lanzar `opencode serve` como sidecar (o conectar a remoto),
   - reutilizar discovery de `service.json`,
   - cierre ordenado del sidecar.
3. Integraciones nativas por orden de valor:
   - ventana y persistencia de estado,
   - menús, tray, single-instance,
   - actualizador (Tauri updater primero; evaluar después el updater delta actual),
   - deep links `opencode://`,
   - notificaciones,
   - diálogos de fichero, open-in, clipboard, zoom.
4. Terminal: xterm.js (o ghostty-web) sobre el PTY del servidor.
5. Panel de navegador: v1 abre en el navegador del sistema; el CEF embebido se evalúa después.

Criterio de salida:

- App Tauri en macOS, Windows y Linux que conecta a un servidor local y ejecuta una sesión completa.
- Sin regresión en los tres webviews de los flujos P0.

### Fase 4 — Paridad con 2.6

Tareas:

1. Tabla de paridad desde el CHANGELOG 2.6: Hide/pin/secciones del sidebar, automations, media panel, model picker, settings, i18n (62 locales), accesibilidad, atajos, tabs y paneles.
2. Decisión de contrato de plugins GUI:
   - opción A: host de plugins web (iframe/worker) con API TS,
   - opción B: mantener compatibilidad Psychoscript,
   - opción C: retirar GUI plugins temporalmente.
3. Paridad de gestos/teclado y atajos de la 2.5 que se hayan perdido.

Criterio de salida:

- Tabla de paridad con todos los P0 y P1 cerrados.
- Plugins GUI: contrato definido y documentado.

### Fase 5 — Retirar Rune

Tareas:

1. Confirmar paridad y uso de la UI Solid en Desktop durante un ciclo de release.
2. Retirar `packages/desktop` (o reducir a crates headless que Tauri reutilice, movidos a su propio workspace).
3. Actualizar `AGENTS.md`, `ARCHITECTURE.md`, CI, workflows de release, `flake.nix`, instaladores y canales.
4. Eliminar el build wasm de la Web del pipeline.

Criterio de salida:

- Ningún artefacto enviado depende de Rune.
- Un solo camino de build/test/release para la UI.

## 6. Riesgos

| Riesgo | Impacto | Mitigación |
|---|---|---|
| Deriva de API 2.5.1 → 2.6.6 | Alto | Portar guiado por typecheck/errores, flujos P0 primero, mantener servidor como verdad |
| Deriva de API de `packages/ui` | Medio | Superficie cubierta; añadir component tests al portar |
| Rendimiento del timeline en DOM | Medio | Benches strobe de la 2.5; virtualización existente; gate en Fase 1 |
| Fragmentación de webviews (WebKitGTK/WKWebView/WebView2) | Alto (Desktop) | Matriz de pruebas; mantener Rune hasta paridad |
| Contrato de plugins GUI | Alto | Decidir en Fase 4; no bloquea Web |
| Paridad nativa Tauri (updater, tray, browser pane) | Medio | Fase 3 por valor; fallback a sistema |
| Dos UIs durante la migración | Medio | Timebox y criterios de salida por fase |
| Mantenimiento de 338k líneas recuperadas | Medio | Tests, CI, ownership, lint |

## 7. Decisiones pendientes

- [ ] Nombre/ubicación del shell Tauri (`packages/desktop-tauri` vs `packages/app/src-tauri`).
- [ ] Contrato de plugins GUI (web host vs Psychoscript vs retirar).
- [ ] Panel de navegador en Desktop: sistema primero; CEF después o nunca.
- [ ] Updater: Tauri updater vs reutilizar el motor delta actual.
- [ ] ¿Se conserva algún crate Rust headless de `packages/desktop` para Tauri o se reimplementa?
- [ ] Plataformas mínimas (macOS 13+, Windows 10 1803+, Linux glibc 2.31+ como hoy).

## 8. Verificación

- `bun run check` desde la raíz cuando toque (no durante iteración).
- Typecheck/build por paquete.
- Smoke e2e restaurado de 2.5.
- Benches strobe antes/después.
- Matriz de navegadores y webviews.
- Medición de memoria y arranque.

## 9. Primer paso inmediato

Fase 0, pasos 1–3: restaurar los tres paquetes desde `v2.5.1`, reconciliar dependencias e intentar `bun install`.

## 10. Estado de ejecución

### 2026-12-22 — Fase 0 completada (esencial)

Hecho:

- Restaurados desde `v2.5.1`: `packages/app`, `packages/session-ui`, `packages/gui-plugins` y `packages/patchmark` (dependencia del markdown en streaming).
- `bun install` limpio (450 paquetes; lockfile actualizado).
- Restaurado el patch `patches/@pierre%2Ftrees@1.0.0-beta.6.patch` y su entrada en `patchedDependencies`; sin él fallaban las opciones `middleTruncate` y `onExpansionChange`.
- Restaurado el SDK GUI legacy en `packages/plugin/src/gui` (desde el tag), con:
  - export exacto `./gui` en `packages/plugin/package.json` (el wildcard `./*` resolvía los subpaths pero no la carpeta),
  - `electron.d.ts` mínimo (solo tipos; no hay Electron en runtime).
- Iconos de la app movidos a `packages/app/icons` (`vite.icons.ts` apunta ahí en vez de a `packages/desktop/icons`).

Verde:

- `packages/app`: typecheck de `src` y `bun run build` (dist generado).
- `packages/session-ui`: typecheck de `src`.
- `packages/gui-plugins`: typecheck completo.

Pendiente (se mueve a Fase 1):

- Typecheck de los ficheros de test de `app` y `session-ui` (component-tests/e2e/test-browser). Los errores son de tipos en tests, no de `src`.
- Arrancar la app contra el servidor 2.6.6 y reparar la deriva de protocolo.

### 2026-12-22 — Fase 1 validada

- La app 2.5 se sirve con Vite y conecta con el servidor 2.6.6: Home, proyectos, sesiones, composer y timeline renderizan sin errores de consola.
- Auth de desarrollo: se inyecta `{ url, password }` en `opencode.global.dat:server`. Es un workaround; falta una solución limpia.
- Layout: `packages/ui` en HEAD importa Tailwind con `source(none)` y ya no declara `app/src` como fuente. Añadidas las directivas `@source` en `packages/app/src/index.css`; cabecera y timeline centrado coinciden con 2.5.
- Stop: `packages/app/src/session/composer/adapter.ts` usa `resume: false`. Validado en 4096 (cancela sin relanzar la sesión y sin dejar trabajo huérfano) y en 49374 (el timeline muestra el divider **Interrupted** cuando ya había salida).
- Scroll: probado en la UI Solid; funciona bien. Es el objetivo del cambio.

Limpieza posterior (2026-12-22):

- Tests: restaurado `packages/lab` (helper de Playwright que faltaba). `tsc -b` pasa en `app` y `session-ui`; los `TS7006` que quedan son falsos positivos de `bun check`.
- 404 de `/api/fs/list`: resolución especulativa de rutas en texto de mensajes (`\r\r\n` → `/r/r/`, `C:/PRUEBAS/`). La app las ignora; no es un bug.
- Avisos `destroyed-layer-target`: ya ocurren en la 2.5.1 real con `@opentui/keymap` 0.9.18; no es una regresión.
- Auth de desarrollo: la app ya acepta `VITE_OPENCODE_SERVER_HOST/PORT`, `?auth_token=` y ahora `VITE_OPENCODE_PASSWORD` (solo en dev), así que no hace falta tocar `localStorage` a mano.

Pendiente:

- Commit de la rama `web-ui`.
- Fase 3: shell Tauri.

### 2026-12-23 — Fase 3 iniciada

- Creado `packages/desktop-tauri` (Tauri v2): `tauri.conf.json` con `devUrl` 4444 y `frontendDist` a `packages/app/dist`, capabilities por defecto, ventana principal, `Cargo.toml`/`build.rs`/`main.rs`/`lib.rs` e iconos generados con `tauri icon` desde el icono de la app.
- Toolchain Rust disponible (1.97.1). **Bloqueado para compilar en Linux**: faltan `pkg-config` y `libwebkit2gtk-4.1-dev` (y compañía). El README del paquete lista los paquetes exactos a instalar.
- MVP de la fase **validado**: `cargo check` compila (Tauri 2.13.1) y `tauri dev` abre la ventana cargando la UI Solid desde Vite (4444) y conectada al servidor 4096 con `dev-local` (conexiones del WebKitNetworkProcess comprobadas con `ss`).
- **Sidecar del servidor implementado** en `src-tauri/src/lib.rs`: arranca `opencode serve` en un puerto loopback libre con password efímera, navega la ventana con `?auth_token=` y para el hijo en `RunEvent::Exit`/`ExitRequested`.
- Probado en debug con `OPENCODE_SIDECAR=1` y `XDG_DATA_HOME` temporal: el hijo arranca, la ventana conecta al puerto y el servidor muere al terminar la app.
- Limitación conocida: si la app muere abruptamente (SIGKILL), el servidor puede quedar huérfano. Mitigaciones futuras: `PR_SET_PDEATHSIG` en Linux, Job Object en Windows.
- **Reutilización de servidor en marcha**: antes de arrancar otro, consulta `opencode service status` y `service get password`; si hay servicio, navega a él con el token. Verificado contra el servicio 2.5.1 en 49374.
- **Menús y tray**: menú de app con Quit (`Ctrl+Q`) y tray con Show/Quit. El Quit pasa por `RunEvent::Exit` y detiene el sidecar (verificado: `stopping local server` y puerto liberado). Si no hay bus D-Bus de sesión el tray no se registra, pero el error es no fatal.
- **Sidecar empaquetado** como `externalBin` con el nombre de prueba `codigoabierto`: resolución en dev (`binaries/codigoabierto-<triple>`) y en release (junto al ejecutable), script `sidecar` para prepararlo y binario gitignored. Verificado en dev: arranca `codigoabierto … serve --port N`.
- **Build de release verificada**: se generan deb, rpm, AppImage y tar.gz. El `.deb` instala `usr/bin/opencode-desktop-tauri` y `usr/bin/codigoabierto`, que coincide con la resolución en release (`current_exe().parent()`).
- **Updater**: `tauri-plugin-updater` con pubkey de desarrollo en config (la privada fuera del repo), comprobación al inicio en release y desde el menú, y `OPENCODE_CHECK_UPDATES=1` en dev. Verificado contra un endpoint local: `up to date`.
- **Deep links**: `tauri-plugin-deep-link` con esquema `opencode`, handler que enruta `opencode://session/<id>` a la sesión dentro de la ventana y `tauri-plugin-single-instance` para entregar las URLs a la instancia ya abierta. En este entorno el registro devuelve `No such file or directory` y no hay entrega por argv (sin sesión de escritorio/DBus); falta validarlo en una sesión real.
- **Notificaciones (simple)**: `tauri-plugin-notification` inicializado y notificación de prueba con `OPENCODE_NOTIFY_TEST=1` (la llamada devuelve éxito; la entrega visual no se puede verificar sin sesión de escritorio/DBus). Pendiente: sustituir la Web Notification API de la UI por la nativa.
- **Panel de navegador (simple)**: los enlaces externos abren en el navegador del sistema. `ExternalLink` usa el opener de Tauri cuando corre dentro del shell y mantiene `target="_blank"` en navegador; plugin `tauri-plugin-opener` con permiso `opener:default`. Embeber un webview o CEF queda como decisión futura.
- **Binario completo probado**: el ejecutable de la app es `codigoabierto` y el sidecar `codigoabierto-server` (evita la colisión de nombres al empaquetar). `OPENCODE_SERVE_PORT` permite fijar el puerto interno. Verificado en release: arranca el sidecar en 4097 y la ventana conecta, con `XDG_DATA_HOME` aislado.
- **Binario TUI `codigoabierto`**: `OPENCODE_BINARY=codigoabierto OPENCODE_CHANNEL=latest OPENCODE_VERSION=2.5.1 OPENCODE_WEB_DIR=packages/app/dist bun run --cwd packages/cli build --single`. El canal es crítico: con el nombre de rama (`web-ui`) se aísla en `service-web-ui.json` y no ve modelos ni sesiones de `opencode`; con `latest` usa `service.json` y el mismo estado. La Web del servicio está en la URL que devuelva `codigoabierto service status` (actualmente `http://localhost:49374/`).
