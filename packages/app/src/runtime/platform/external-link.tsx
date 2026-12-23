import { ComponentProps, splitProps } from "solid-js"

export interface ExternalLinkProps extends Omit<ComponentProps<"a">, "href"> {
  href: string
}

type TauriInternals = { invoke: (command: string, args?: unknown) => Promise<unknown> }

/** The Tauri IPC bridge when the app runs inside the desktop shell, absent in a browser. */
const tauri = () => (window as Window & { __TAURI_INTERNALS__?: TauriInternals }).__TAURI_INTERNALS__

export function ExternalLink(props: ExternalLinkProps) {
  const [local, rest] = splitProps(props, ["href", "children", "class", "target", "rel"])

  return (
    <a
      href={local.href}
      class={`text-text-strong underline ${local.class ?? ""}`}
      target={local.target ?? "_blank"}
      rel={local.rel ?? "noopener noreferrer"}
      onClick={(event) => {
        const shell = tauri()
        if (!shell) return
        event.preventDefault()
        void shell.invoke("plugin:opener|open_url", { url: local.href })
      }}
      {...rest}
    >
      {local.children}
    </a>
  )
}
