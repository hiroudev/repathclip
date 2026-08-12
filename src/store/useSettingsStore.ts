import { create } from 'zustand'
import type { AliasGroup, NotificationTemplate, Rule, RuleConflict, Settings } from '../types'
import * as bridge from '../fs/bridge'

export type SettingsTab = 'rules' | 'aliases' | 'notifications' | 'general' | 'appearance'

function uuid(prefix: string): string {
  return typeof crypto !== 'undefined' && 'randomUUID' in crypto
    ? crypto.randomUUID()
    : prefix + '-' + Math.random().toString(36).slice(2, 10)
}

function emptyRule(): Rule {
  return { id: uuid('rule'), find: '', replace: '', caseSensitive: false, enabled: true, notifyTemplateId: null }
}

function emptyAliasGroup(): AliasGroup {
  return { id: uuid('alias'), name: '', patterns: [], canonical: '', caseSensitive: false, enabled: true }
}

function emptyTemplate(): NotificationTemplate {
  return { id: uuid('tpl'), name: '', template: '' }
}

interface SettingsState {
  loaded: boolean
  activeTab: SettingsTab
  settings: Settings
  conflicts: RuleConflict[]
  importMessage: string | null

  setActiveTab: (tab: SettingsTab) => void
  loadAll: () => Promise<void>
  refreshConflicts: () => Promise<void>

  addRule: () => void
  updateRule: (id: string, patch: Partial<Rule>) => Promise<void>
  removeRule: (id: string) => Promise<void>
  /** Moves `draggedId` to just before `targetId` in the rule list — backs
   * the drag-and-drop reorder UI (drop position = "insert before the row
   * you dropped on"). */
  reorderRule: (draggedId: string, targetId: string) => Promise<void>

  addAliasGroup: () => void
  updateAliasGroup: (id: string, patch: Partial<AliasGroup>) => Promise<void>
  removeAliasGroup: (id: string) => Promise<void>

  addTemplate: () => void
  updateTemplate: (id: string, patch: Partial<NotificationTemplate>) => Promise<void>
  removeTemplate: (id: string) => Promise<void>

  setNotifyEnabled: (v: boolean) => Promise<void>
  setNotifyDefaultTemplate: (v: string) => Promise<void>

  exportRules: () => Promise<void>
  importRules: () => Promise<void>

  setPaused: (v: boolean) => Promise<void>
  setLaunchAtLogin: (v: boolean) => Promise<void>
  setTheme: (key: string) => Promise<void>
}

const DEFAULT_SETTINGS: Settings = {
  theme: 'flex-light',
  rules: [],
  aliasGroups: [],
  paused: false,
  launchAtLogin: true,
  notifyEnabled: true,
  notifyDefaultTemplate: '「{find}」を「{replace}」に置換しました',
  notifyTemplates: [],
}

export const useSettingsStore = create<SettingsState>((set, get) => {
  /** Merge `patch` into settings and persist it. */
  async function persist(patch: Partial<Settings>): Promise<Settings> {
    const next = { ...get().settings, ...patch }
    set({ settings: next })
    await bridge.setSettings(next)
    return next
  }

  return {
    loaded: false,
    activeTab: 'rules',
    settings: DEFAULT_SETTINGS,
    conflicts: [],
    importMessage: null,

    setActiveTab(tab) {
      set({ activeTab: tab })
    },

    async loadAll() {
      const settings = await bridge.getSettings()
      set({ settings, loaded: true })
      await get().refreshConflicts()
    },

    async refreshConflicts() {
      const conflicts = await bridge.getRuleConflicts(get().settings.rules)
      set({ conflicts })
    },

    addRule() {
      const rules = [...get().settings.rules, emptyRule()]
      void persist({ rules }).then(() => get().refreshConflicts())
    },

    async updateRule(id, patch) {
      const rules = get().settings.rules.map(r => (r.id === id ? { ...r, ...patch } : r))
      await persist({ rules })
      await get().refreshConflicts()
    },

    async removeRule(id) {
      const rules = get().settings.rules.filter(r => r.id !== id)
      await persist({ rules })
      await get().refreshConflicts()
    },

    async reorderRule(draggedId, targetId) {
      if (draggedId === targetId) return
      const rules = [...get().settings.rules]
      const from = rules.findIndex(r => r.id === draggedId)
      let to = rules.findIndex(r => r.id === targetId)
      if (from < 0 || to < 0) return
      const [item] = rules.splice(from, 1)
      if (from < to) to -= 1 // account for the removal shifting later indices down
      rules.splice(to, 0, item)
      await persist({ rules })
      await get().refreshConflicts()
    },

    addAliasGroup() {
      void persist({ aliasGroups: [...get().settings.aliasGroups, emptyAliasGroup()] })
    },

    async updateAliasGroup(id, patch) {
      const aliasGroups = get().settings.aliasGroups.map(g => (g.id === id ? { ...g, ...patch } : g))
      await persist({ aliasGroups })
    },

    async removeAliasGroup(id) {
      await persist({ aliasGroups: get().settings.aliasGroups.filter(g => g.id !== id) })
    },

    addTemplate() {
      void persist({ notifyTemplates: [...get().settings.notifyTemplates, emptyTemplate()] })
    },

    async updateTemplate(id, patch) {
      const notifyTemplates = get().settings.notifyTemplates.map(t => (t.id === id ? { ...t, ...patch } : t))
      await persist({ notifyTemplates })
    },

    async removeTemplate(id) {
      // Rules pointing at the deleted template fall back to the default
      // template automatically (resolve_notification on the Rust side), so
      // no rule migration is needed here.
      await persist({ notifyTemplates: get().settings.notifyTemplates.filter(t => t.id !== id) })
    },

    async setNotifyEnabled(v) {
      await persist({ notifyEnabled: v })
    },

    async setNotifyDefaultTemplate(v) {
      await persist({ notifyDefaultTemplate: v })
    },

    async exportRules() {
      const path = await bridge.pickExportPath()
      if (!path) return
      await bridge.exportRules(path)
      set({ importMessage: `エクスポートしました: ${path}` })
    },

    async importRules() {
      const path = await bridge.pickImportPath()
      if (!path) return
      try {
        const settings = await bridge.importRules(path)
        set({ settings, importMessage: 'インポートしました(既存のルールの末尾に追加されました)' })
        await get().refreshConflicts()
      } catch (err) {
        set({ importMessage: `インポートに失敗しました: ${err instanceof Error ? err.message : String(err)}` })
      }
    },

    async setPaused(v) {
      await persist({ paused: v })
      await bridge.setWatcherPaused(v)
    },

    async setLaunchAtLogin(v) {
      await persist({ launchAtLogin: v })
      await bridge.autostartSetEnabled(v)
    },

    async setTheme(key) {
      const { applyTheme, saveThemeChoice } = await import('flex-design/runtime/theme.js')
      applyTheme(key, document.documentElement)
      saveThemeChoice('repathclip', key)
      await persist({ theme: key })
    },
  }
})
