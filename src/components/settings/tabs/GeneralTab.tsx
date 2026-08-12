import { useSettingsStore } from '../../../store/useSettingsStore'
import Section from '../../shared/Section'
import Row from '../../shared/Row'
import Toggle from '../../shared/Toggle'

export default function GeneralTab() {
  const settings = useSettingsStore(s => s.settings)
  const setPaused = useSettingsStore(s => s.setPaused)
  const setLaunchAtLogin = useSettingsStore(s => s.setLaunchAtLogin)

  return (
    <div>
      <Section title="動作" />
      <Row label="クリップボードの自動変換" desc="OFFにすると、クリップボードにコピーしても置換されません">
        <Toggle value={!settings.paused} onChange={v => void setPaused(!v)} />
      </Row>

      <Section title="起動時の動作" />
      <Row label="Windows起動時に自動起動" desc="ログイン時にRepathClipを常駐開始します">
        <Toggle value={settings.launchAtLogin} onChange={v => void setLaunchAtLogin(v)} />
      </Row>
    </div>
  )
}
