// Minimal type-only stand-ins for the Electron host types the legacy GUI SDK
// references. The Web UI and Tauri shell never import Electron at runtime.
declare module "electron" {
  export interface BrowserWindow {}
  export interface NativeImage {}
  export interface WebContentsView {}
}
