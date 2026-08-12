import { useEffect } from 'react'
import type { ReactNode } from 'react'
import { useSettingsStore } from '../../store/useSettingsStore'
import type { SettingsTab } from '../../store/useSettingsStore'
import AppTitleBar from '../AppTitleBar'
import NavItem from '../shared/NavItem'
import RulesTab from './tabs/RulesTab'
import AliasesTab from './tabs/AliasesTab'
import NotificationsTab from './tabs/NotificationsTab'
import GeneralTab from './tabs/GeneralTab'
import AppearanceTab from './tabs/AppearanceTab'

const NAV: { id: SettingsTab; label: string }[] = [
  { id: 'rules', label: '変換ルール' },
  { id: 'aliases', label: 'エイリアス' },
  { id: 'notifications', label: '通知' },
  { id: 'general', label: '一般' },
  { id: 'appearance', label: 'テーマ' },
]

export default function SettingsShell() {
  const activeTab = useSettingsStore(s => s.activeTab)
  const setActiveTab = useSettingsStore(s => s.setActiveTab)
  const loadAll = useSettingsStore(s => s.loadAll)
  const loaded = useSettingsStore(s => s.loaded)

  useEffect(() => {
    void loadAll()
  }, [loadAll])

  if (!loaded) return null

  const tabContent: Record<SettingsTab, ReactNode> = {
    rules: <RulesTab />,
    aliases: <AliasesTab />,
    notifications: <NotificationsTab />,
    general: <GeneralTab />,
    appearance: <AppearanceTab />,
  }

  return (
    <div
      style={{
        width: '100vw',
        height: '100vh',
        display: 'flex',
        flexDirection: 'column',
        background: 'var(--bg-panel)',
        fontFamily: 'var(--font)',
      }}
    >
      <AppTitleBar title="RepathClip 設定" escToClose />
      <div style={{ flex: 1, display: 'flex', minHeight: 0 }}>
        <div style={{ width: 160, flex: '0 0 160px', background: 'var(--bg-sunken)', borderRight: '1px solid var(--border)', padding: '14px 0' }}>
          {NAV.map(n => (
            <NavItem key={n.id} label={n.label} active={activeTab === n.id} onClick={() => setActiveTab(n.id)} />
          ))}
        </div>
        <div style={{ flex: 1, minWidth: 0, overflowY: 'auto', padding: '24px 28px' }}>{tabContent[activeTab]}</div>
      </div>
    </div>
  )
}
