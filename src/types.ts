// Mirrors the Rust DTOs in src-tauri/src/settings.rs (`#[serde(rename_all = "camelCase")]`).

export interface Rule {
  id: string
  find: string
  replace: string
  caseSensitive: boolean
  enabled: boolean
  /** References a NotificationTemplate.id, or null to use the app-wide default. */
  notifyTemplateId: string | null
}

/** Normalizes several old "spellings" of the same thing to one canonical
 * string before `rules` runs — the エイリアス mechanism. */
export interface AliasGroup {
  id: string
  name: string
  patterns: string[]
  canonical: string
  caseSensitive: boolean
  enabled: boolean
}

export interface NotificationTemplate {
  id: string
  name: string
  /** May contain the placeholders {find} and {replace}. */
  template: string
}

export interface Settings {
  theme: string
  rules: Rule[]
  aliasGroups: AliasGroup[]
  paused: boolean
  launchAtLogin: boolean
  notifyEnabled: boolean
  notifyDefaultTemplate: string
  notifyTemplates: NotificationTemplate[]
}

export interface RuleConflict {
  ruleId: string
  conflictsWithId: string
  kind: 'duplicate' | 'overlap'
}

/** The portable subset of Settings written/read by export_rules / import_rules. */
export interface RuleBundle {
  rules: Rule[]
  aliasGroups: AliasGroup[]
  notifyTemplates: NotificationTemplate[]
}
