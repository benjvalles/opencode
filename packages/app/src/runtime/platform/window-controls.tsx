import { useLanguage } from "@/runtime/i18n/language"

type TauriInternals = { invoke: (command: string, args?: unknown) => Promise<unknown> }

const tauri = () => (window as Window & { __TAURI_INTERNALS__?: TauriInternals }).__TAURI_INTERNALS__

/** Window buttons for the frameless Tauri shell; renders nothing in a browser. */
export function WindowControls() {
  const shell = tauri()
  if (!shell) return null
  const language = useLanguage()

  const call = (command: "minimize" | "toggle_maximize" | "close") => {
    void shell.invoke(`plugin:window|${command}`, { label: "main" }).catch(() => undefined)
  }

  const button =
    "flex size-8 items-center justify-center rounded-md text-v2-icon-icon-muted hover:bg-v2-overlay-simple-overlay-hover hover:text-v2-icon-icon-base"

  return (
    <div data-tauri-drag-region class="fixed end-0 top-0 z-[100] flex h-9 items-center gap-0.5 px-1">
      <button type="button" aria-label={language.t("desktop.menu.minimize")} class={button} onClick={() => call("minimize")}>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path d="M1 5h8" stroke="currentColor" />
        </svg>
      </button>
      <button type="button" aria-label={language.t("desktop.menu.maximize")} class={button} onClick={() => call("toggle_maximize")}>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <rect x="1.5" y="1.5" width="7" height="7" fill="none" stroke="currentColor" />
        </svg>
      </button>
      <button type="button" aria-label={language.t("desktop.menu.closeWindow")} class={button} onClick={() => call("close")}>
        <svg width="10" height="10" viewBox="0 0 10 10" aria-hidden="true">
          <path d="M1.5 1.5l7 7M8.5 1.5l-7 7" stroke="currentColor" />
        </svg>
      </button>
    </div>
  )
}
