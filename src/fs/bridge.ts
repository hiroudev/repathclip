// Bridge between the React frontend and RepathClip's Tauri (Rust) commands.
//
// When running inside the Tauri shell, these helpers call the real backend.
// When running as a plain web app (`npm run dev` in a browser), `isTauri` is
// false and callers get small mock data so the UI is still meaningfully
// previewable with zero Tauri runtime present (same bridge pattern used
// across this author's other Tauri apps).

import type { Rule, RuleBundle, RuleConflict, Settings } from '../types'

export const isTauri =
  typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

// Lazily imported so the web build never needs the Tauri runtime at module load.
async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core')
  return invoke<T>(cmd, args)
}

// ---- mock data for `npm run dev` (no Tauri runtime) ----

const MOCK_SETTINGS: Settings = {
  theme: 'flex-light',
  rules: [
    { id: 'r1', find: '\\\\hoge\\hoge', replace: '\\\\fuga\\hoge', caseSensitive: false, enabled: true, notifyTemplateId: null },
  ],
  aliasGroups: [],
  paused: false,
  launchAtLogin: true,
  notifyEnabled: true,
  notifyDefaultTemplate: '「{find}」を「{replace}」に置換しました',
  notifyTemplates: [],
}

// ---- settings ----

export async function getSettings(): Promise<Settings> {
  if (!isTauri) return MOCK_SETTINGS
  return invoke<Settings>('get_settings')
}

export async function setSettings(settings: Settings): Promise<void> {
  if (!isTauri) return
  await invoke('set_settings', { settings })
}

export async function getRuleConflicts(rules: Rule[]): Promise<RuleConflict[]> {
  if (!isTauri) return []
  return invoke<RuleConflict[]>('get_rule_conflicts', { rules })
}

// ---- clipboard watcher pause/resume ----

export async function setWatcherPaused(paused: boolean): Promise<void> {
  if (!isTauri) return
  await invoke('set_watcher_paused', { paused })
}

export async function isWatcherPaused(): Promise<boolean> {
  if (!isTauri) return MOCK_SETTINGS.paused
  return invoke<boolean>('is_watcher_paused')
}

// ---- rule export / import ----

export async function pickExportPath(): Promise<string | null> {
  if (!isTauri) return null
  return invoke<string | null>('pick_export_path')
}

export async function pickImportPath(): Promise<string | null> {
  if (!isTauri) return null
  return invoke<string | null>('pick_import_path')
}

export async function exportRules(path: string): Promise<void> {
  if (!isTauri) return
  await invoke('export_rules', { path })
}

/** Imports and appends a bundle, returning the resulting full Settings. */
export async function importRules(path: string): Promise<Settings> {
  if (!isTauri) return MOCK_SETTINGS
  return invoke<Settings>('import_rules', { path })
}

export type { RuleBundle }

// ---- window management ----

export async function showSettings(): Promise<void> {
  if (!isTauri) return
  await invoke('show_settings')
}

// ---- window controls (custom titlebar; decorations are disabled) ----

export async function winMinimize(): Promise<void> {
  if (!isTauri) return
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  await getCurrentWindow().minimize()
}

export async function winToggleMaximize(): Promise<void> {
  if (!isTauri) return
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  await getCurrentWindow().toggleMaximize()
}

export async function winClose(): Promise<void> {
  if (!isTauri) return
  const { getCurrentWindow } = await import('@tauri-apps/api/window')
  await getCurrentWindow().hide()
}

// ---- autostart (Windows startup entry) ----

export async function autostartIsEnabled(): Promise<boolean> {
  if (!isTauri) return MOCK_SETTINGS.launchAtLogin
  const { isEnabled } = await import('@tauri-apps/plugin-autostart')
  return isEnabled()
}

export async function autostartSetEnabled(enabled: boolean): Promise<void> {
  if (!isTauri) return
  const mod = await import('@tauri-apps/plugin-autostart')
  await (enabled ? mod.enable() : mod.disable())
}
