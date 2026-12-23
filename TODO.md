# TODO

Pendientes de la migración a UI web (Solid) + shell Tauri. El plan por fases está en `PLAN.md`.

## Web UI

- [ ] Typecheck de los ficheros de test de `app`/`session-ui` con `bun check`: `tsc -b` pasa, los `TS7006`/`TS7031` restantes son falsos positivos del checker de Bun. Decidir si se silencian o se anotan.
- [ ] Ejecutar la suite de tests restaurada (unit, browser, e2e) y ponerla en CI.
- [ ] 404 de `/api/fs/list` por resolución especulativa de rutas en texto de mensajes (`\r\r\n` → `/r/r/`, `C:/PRUEBAS/`). Opcional: caché negativa de 404.
- [ ] Avisos `destroyed-layer-target` de `@opentui/keymap` 0.9.18: ya ocurren en la 2.5.1 real; decidir si se corrige el ciclo de vida del target.
- [ ] Validar el flujo de pairing (`/#pair=`) además de `?auth_token=` y `VITE_OPENCODE_PASSWORD`.
- [ ] Arrancar el servidor de dev desde la raíz del repo (ahora el proyecto resuelve a `packages/cli` si se lanza con `--cwd packages/cli`).

## Shell Tauri

- [ ] Botones de minimizar/maximizar: el entorno tiene `gsettings ... button-layout 'appmenu:close'`. Decidir si se acepta o se dibujan controles propios en una titlebar custom.
- [ ] Menú: ahora es un submenú `codigoabierto`. Revisar si se quiere una estructura estándar (File/Edit/View/Window/Help) y si los ítems se ven bien.
- [ ] Tray: no verificable sin bus D-Bus de sesión; probar en escritorio real.
- [ ] Notificaciones: el plugin nativo está inicializado y la prueba devuelve éxito, pero no se ha verificado la entrega visual. Falta el puente desde la Web Notification API de la UI a la nativa.
- [ ] Deep links: el registro falla en este entorno (`No such file or directory`) y no hay entrega por argv. Falta:
  - [ ] `tauri-plugin-single-instance` para entregar al proceso ya abierto.
  - [ ] Validar `opencode://session/<id>` en una sesión de escritorio real.
- [ ] Updater:
  - [ ] Endpoint real y `createUpdaterArtifacts: true`.
  - [ ] Firma con `TAURI_SIGNING_PRIVATE_KEY` en release.
  - [ ] Sustituir la pubkey de desarrollo.
  - [ ] Evaluar reutilizar el updater delta actual en vez del de Tauri.
- [ ] Panel de navegador: implementado el "simple" (navegador del sistema). Decidir si algún día se embebe webview o CEF.
- [ ] Sidecar: el bundle de prueba incluye una copia de 262 MB del CLI instalado. En release real, empaquetar el servidor correspondiente por plataforma.
- [ ] Reutilización de servidor: validar el caso sin servicio en marcha y con servicio de otra versión.
- [ ] Webview: la ventana a veces queda en blanco y tarda en pintar. Aparcado por ahora.
- [ ] Rendimiento del webview vs Rune: medir formalmente con una sesión larga.
- [ ] Empaquetado por plataforma (Windows/macOS), iconos y firma.

## Paridad con 2.6

- [ ] Features del 2.6 sobre la base 2.5: Hide/pin/secciones del sidebar, automations, media panel, model picker, settings, i18n 62 locales, accesibilidad, atajos, tabs y paneles.
- [ ] Contrato de plugins GUI: decidir entre host web (iframe/worker), mantener Psychoscript o retirarlos temporalmente.
- [ ] Terminal: validar xterm/ghostty-web con PTYs del servidor.
- [ ] Revisión/e diffs, media, office previews y demás superficies.

## Retirada de Rune (Fase 5)

- [ ] Confirmar paridad y uso de la UI Solid en Desktop durante un ciclo de release.
- [ ] Retirar `packages/desktop` (Rune) o reducir a crates headless reutilizables.
- [ ] Mover crates que Tauri necesite a su propio workspace.
- [ ] Actualizar `AGENTS.md`, `ARCHITECTURE.md`, CI, workflows de release, `flake.nix`, instaladores y canales.
- [ ] Eliminar el build wasm de la Web del pipeline.
- [ ] Decidir qué pasa con el browser-engine CEF y el office-engine.

## Release / CI

- [ ] Restaurar los tests de la app en CI.
- [ ] `bun run check` completo antes de PR.
- [ ] Definir versionado de `packages/desktop-tauri` (hoy 2.6.6 heredado).
- [ ] Notas de release y canales (`latest`/`dev`).
