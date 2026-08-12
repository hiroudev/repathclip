import type { CSSProperties } from 'react'
import { useSettingsStore } from '../../../store/useSettingsStore'
import type { NotificationTemplate } from '../../../types'
import Section from '../../shared/Section'
import Row from '../../shared/Row'
import Toggle from '../../shared/Toggle'
import SmallBtn from '../../shared/SmallBtn'
import PrimaryBtn from '../../shared/PrimaryBtn'

const inputStyle: CSSProperties = {
  height: 30,
  padding: '0 10px',
  borderRadius: 6,
  border: '1px solid var(--border-strong)',
  background: 'var(--bg-sunken)',
  color: 'var(--text)',
  fontFamily: 'var(--font)',
  fontSize: 12.5,
  outline: 'none',
  width: '100%',
}

function TemplateRow({ template }: { template: NotificationTemplate }) {
  const updateTemplate = useSettingsStore(s => s.updateTemplate)
  const removeTemplate = useSettingsStore(s => s.removeTemplate)

  return (
    <div style={{ display: 'flex', gap: 8, alignItems: 'center', marginBottom: 8 }}>
      <input
        value={template.name}
        placeholder="テンプレート名 例: サーバ移行A"
        onChange={e => void updateTemplate(template.id, { name: e.target.value })}
        style={{ ...inputStyle, flex: '0 0 160px' }}
      />
      <input
        value={template.template}
        placeholder="{find} → {replace} に置換しました"
        onChange={e => void updateTemplate(template.id, { template: e.target.value })}
        style={{ ...inputStyle, flex: 1 }}
      />
      <SmallBtn danger onClick={() => void removeTemplate(template.id)}>
        削除
      </SmallBtn>
    </div>
  )
}

export default function NotificationsTab() {
  const settings = useSettingsStore(s => s.settings)
  const setNotifyEnabled = useSettingsStore(s => s.setNotifyEnabled)
  const setNotifyDefaultTemplate = useSettingsStore(s => s.setNotifyDefaultTemplate)
  const addTemplate = useSettingsStore(s => s.addTemplate)

  return (
    <div>
      <Section title="通知" />
      <Row label="置換時にWindows通知を表示" desc="OFFにすると置換自体は動きますが通知は出ません">
        <Toggle value={settings.notifyEnabled} onChange={v => void setNotifyEnabled(v)} />
      </Row>

      <Section title="デフォルトの通知文言" />
      <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginBottom: 8 }}>
        通知テンプレートを指定していないルールに使われます。<code>{'{find}'}</code> / <code>{'{replace}'}</code> が置き換わります。
      </div>
      <input
        value={settings.notifyDefaultTemplate}
        onChange={e => void setNotifyDefaultTemplate(e.target.value)}
        style={inputStyle}
      />

      <Section title="通知テンプレート" />
      <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginBottom: 12 }}>
        複数のルールで同じ通知文言を使い回したいときに作成し、変換ルールタブの各ルールから選んでください。
        1つ編集すれば、それを参照している全ルールの通知が一括で変わります。
      </div>
      {settings.notifyTemplates.map(t => (
        <TemplateRow key={t.id} template={t} />
      ))}
      <div style={{ marginTop: 4 }}>
        <PrimaryBtn onClick={addTemplate}>＋ テンプレートを追加</PrimaryBtn>
      </div>
    </div>
  )
}
