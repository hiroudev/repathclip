import { useState } from 'react'
import type { CSSProperties, DragEvent } from 'react'
import { useSettingsStore } from '../../../store/useSettingsStore'
import type { Rule, RuleConflict } from '../../../types'
import Section from '../../shared/Section'
import SmallBtn from '../../shared/SmallBtn'
import PrimaryBtn from '../../shared/PrimaryBtn'
import Toggle from '../../shared/Toggle'
import Select from '../../shared/Select'

function conflictsFor(id: string, conflicts: RuleConflict[]): RuleConflict[] {
  return conflicts.filter(c => c.ruleId === id || c.conflictsWithId === id)
}

function conflictLabel(rules: Rule[], id: string, mine: RuleConflict[]): string {
  return mine
    .map(c => {
      const otherId = c.ruleId === id ? c.conflictsWithId : c.ruleId
      const other = rules.find(r => r.id === otherId)
      const otherFind = other?.find || '(空)'
      return c.kind === 'duplicate'
        ? `「${otherFind}」と完全に重複しています`
        : `「${otherFind}」と範囲が重なっています(順番が先のルールが優先されます)`
    })
    .join(' / ')
}

interface RuleRowProps {
  rule: Rule
  index: number
  isDragging: boolean
  isDragOver: boolean
  onDragStart: (e: DragEvent<HTMLDivElement>) => void
  onDragEnter: (e: DragEvent<HTMLDivElement>) => void
  onDragOver: (e: DragEvent<HTMLDivElement>) => void
  onDrop: (e: DragEvent<HTMLDivElement>) => void
  onDragEnd: () => void
}

function RuleRow({ rule, index, isDragging, isDragOver, onDragStart, onDragEnter, onDragOver, onDrop, onDragEnd }: RuleRowProps) {
  const conflicts = useSettingsStore(s => s.conflicts)
  const rules = useSettingsStore(s => s.settings.rules)
  const templates = useSettingsStore(s => s.settings.notifyTemplates)
  const updateRule = useSettingsStore(s => s.updateRule)
  const removeRule = useSettingsStore(s => s.removeRule)

  const mine = conflictsFor(rule.id, conflicts)
  const hasConflict = mine.length > 0

  const templateOptions = [
    { value: '__default__', label: '通知: デフォルト文言' },
    ...templates.map(t => ({ value: t.id, label: `通知: ${t.name || '(無題)'}` })),
  ]

  return (
    <div
      onDragEnter={onDragEnter}
      onDragOver={onDragOver}
      onDrop={onDrop}
      style={{
        border: '1px solid ' + (isDragOver ? 'var(--accent)' : hasConflict ? 'var(--warn, var(--danger))' : 'var(--border)'),
        borderRadius: 8,
        padding: '10px 12px',
        marginBottom: 8,
        background: 'var(--bg-page)',
        opacity: isDragging ? 0.4 : rule.enabled ? 1 : 0.55,
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
        <div
          draggable
          onDragStart={onDragStart}
          onDragEnd={onDragEnd}
          title="ドラッグして並び替え"
          style={{
            flex: 'none',
            width: 18,
            height: 30,
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            cursor: 'grab',
            color: 'var(--text-faint)',
            fontSize: 14,
            letterSpacing: '-1px',
          }}
        >
          ⠿
        </div>
        <div style={{ fontSize: 10.5, color: 'var(--text-faint)', width: 18, textAlign: 'center', flex: 'none' }}>
          {index + 1}
        </div>
        <div style={{ flex: 1, minWidth: 0, display: 'grid', gridTemplateColumns: '1fr auto 1fr', alignItems: 'center', gap: 8 }}>
          <input
            value={rule.find}
            placeholder="置換前 例: \\\\hoge\\hoge や {エイリアス名}"
            onChange={e => void updateRule(rule.id, { find: e.target.value })}
            style={inputStyle}
          />
          <span style={{ color: 'var(--text-faint)', fontSize: 13 }}>→</span>
          <input
            value={rule.replace}
            placeholder="置換後 例: \\\\fuga\\hoge"
            onChange={e => void updateRule(rule.id, { replace: e.target.value })}
            style={inputStyle}
          />
        </div>
        <div style={{ flex: 'none', display: 'flex', alignItems: 'center', gap: 10 }}>
          <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 11, color: 'var(--text-muted)' }}>
            <input
              type="checkbox"
              checked={rule.caseSensitive}
              onChange={e => void updateRule(rule.id, { caseSensitive: e.target.checked })}
            />
            大小区別
          </label>
          <Toggle value={rule.enabled} onChange={v => void updateRule(rule.id, { enabled: v })} />
          <SmallBtn danger onClick={() => void removeRule(rule.id)}>
            削除
          </SmallBtn>
        </div>
      </div>
      <div style={{ marginTop: 8, marginLeft: 44 }}>
        <Select
          value={rule.notifyTemplateId ?? '__default__'}
          onChange={v => void updateRule(rule.id, { notifyTemplateId: v === '__default__' ? null : v })}
          options={templateOptions}
        />
      </div>
      {hasConflict && (
        <div style={{ marginTop: 8, marginLeft: 44, fontSize: 11, color: 'var(--danger)' }}>
          ⚠ {conflictLabel(rules, rule.id, mine)}
        </div>
      )}
    </div>
  )
}

const inputStyle: CSSProperties = {
  height: 30,
  padding: '0 10px',
  borderRadius: 6,
  border: '1px solid var(--border-strong)',
  background: 'var(--bg-sunken)',
  color: 'var(--text)',
  fontFamily: 'var(--font-mono, var(--font))',
  fontSize: 12.5,
  outline: 'none',
  minWidth: 0,
}

export default function RulesTab() {
  const rules = useSettingsStore(s => s.settings.rules)
  const addRule = useSettingsStore(s => s.addRule)
  const reorderRule = useSettingsStore(s => s.reorderRule)
  const exportRules = useSettingsStore(s => s.exportRules)
  const importRules = useSettingsStore(s => s.importRules)
  const importMessage = useSettingsStore(s => s.importMessage)

  const [draggingId, setDraggingId] = useState<string | null>(null)
  const [dragOverId, setDragOverId] = useState<string | null>(null)

  return (
    <div>
      <Section title="変換ルール" />
      <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginBottom: 12 }}>
        クリップボードにコピーしたテキストが「置換前」を含んでいたら、自動で「置換後」に書き換えます。
        複数のルールに同時に一致する場合は、上にあるルールが優先されます(先勝ち)。ドラッグして順番を入れ替えられます。
        「置換前」に <code>{'{エイリアス名}'}</code> と書くと、エイリアスタブで定義した複数の旧パスをまとめて拾えます。
      </div>
      <div style={{ display: 'flex', gap: 8, marginBottom: 12 }}>
        <SmallBtn onClick={() => void exportRules()}>エクスポート…</SmallBtn>
        <SmallBtn onClick={() => void importRules()}>インポート…</SmallBtn>
      </div>
      {importMessage && (
        <div style={{ fontSize: 11, color: 'var(--text-muted)', marginBottom: 12 }}>{importMessage}</div>
      )}
      {rules.length === 0 && (
        <div style={{ fontSize: 12, color: 'var(--text-faint)', padding: '20px 0', textAlign: 'center' }}>
          ルールがまだありません。「＋ ルールを追加」から作成してください。
        </div>
      )}
      {rules.map((r, i) => (
        <RuleRow
          key={r.id}
          rule={r}
          index={i}
          isDragging={draggingId === r.id}
          isDragOver={dragOverId === r.id && draggingId !== null && draggingId !== r.id}
          onDragStart={e => {
            setDraggingId(r.id)
            e.dataTransfer.effectAllowed = 'move'
            // Firefox requires data to be set for a drag to start at all.
            e.dataTransfer.setData('text/plain', r.id)
          }}
          onDragEnter={() => setDragOverId(r.id)}
          onDragOver={e => e.preventDefault() /* required to allow dropping */}
          onDrop={e => {
            e.preventDefault()
            if (draggingId) void reorderRule(draggingId, r.id)
            setDraggingId(null)
            setDragOverId(null)
          }}
          onDragEnd={() => {
            setDraggingId(null)
            setDragOverId(null)
          }}
        />
      ))}
      <div style={{ marginTop: 8 }}>
        <PrimaryBtn onClick={addRule}>＋ ルールを追加</PrimaryBtn>
      </div>
    </div>
  )
}
