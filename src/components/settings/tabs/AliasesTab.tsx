import type { CSSProperties } from 'react'
import { useSettingsStore } from '../../../store/useSettingsStore'
import type { AliasGroup } from '../../../types'
import Section from '../../shared/Section'
import SmallBtn from '../../shared/SmallBtn'
import PrimaryBtn from '../../shared/PrimaryBtn'
import Toggle from '../../shared/Toggle'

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
  width: '100%',
}

function GroupCard({ group }: { group: AliasGroup }) {
  const updateAliasGroup = useSettingsStore(s => s.updateAliasGroup)
  const removeAliasGroup = useSettingsStore(s => s.removeAliasGroup)

  return (
    <div
      style={{
        border: '1px solid var(--border)',
        borderRadius: 8,
        padding: '12px 14px',
        marginBottom: 10,
        background: 'var(--bg-page)',
        opacity: group.enabled ? 1 : 0.55,
      }}
    >
      <div style={{ display: 'flex', alignItems: 'center', gap: 8, marginBottom: 8 }}>
        <input
          value={group.name}
          placeholder="グループ名 例: 旧hogeサーバー群"
          onChange={e => void updateAliasGroup(group.id, { name: e.target.value })}
          style={{ ...inputStyle, flex: 1, fontFamily: 'var(--font)' }}
        />
        <label style={{ display: 'flex', alignItems: 'center', gap: 4, fontSize: 11, color: 'var(--text-muted)', flex: 'none' }}>
          <input
            type="checkbox"
            checked={group.caseSensitive}
            onChange={e => void updateAliasGroup(group.id, { caseSensitive: e.target.checked })}
          />
          大小区別
        </label>
        <Toggle value={group.enabled} onChange={v => void updateAliasGroup(group.id, { enabled: v })} />
        <SmallBtn danger onClick={() => void removeAliasGroup(group.id)}>
          削除
        </SmallBtn>
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '1fr auto', gap: 8, alignItems: 'start' }}>
        <div>
          <div style={{ fontSize: 10.5, color: 'var(--text-faint)', marginBottom: 4 }}>
            旧パスのパターン(1行に1つ)
          </div>
          <textarea
            value={group.patterns.join('\n')}
            placeholder={'\\\\hoge-old1\n\\\\hoge-old2\n\\\\hoge-old3'}
            onChange={e =>
              void updateAliasGroup(group.id, {
                patterns: e.target.value.split('\n').map(s => s.replace(/\r$/, '')),
              })
            }
            rows={3}
            style={{ ...inputStyle, resize: 'vertical', height: 'auto', padding: '6px 10px' }}
          />
        </div>
        <div style={{ width: 220 }}>
          <div style={{ fontSize: 10.5, color: 'var(--text-faint)', marginBottom: 4 }}>
            集約先(変換ルールのfindに使う文字列)
          </div>
          <input
            value={group.canonical}
            placeholder="{hoge-canonical}"
            onChange={e => void updateAliasGroup(group.id, { canonical: e.target.value })}
            style={inputStyle}
          />
        </div>
      </div>
    </div>
  )
}

export default function AliasesTab() {
  const groups = useSettingsStore(s => s.settings.aliasGroups)
  const addAliasGroup = useSettingsStore(s => s.addAliasGroup)

  return (
    <div>
      <Section title="エイリアス" />
      <div style={{ fontSize: 11.5, color: 'var(--text-muted)', marginBottom: 12 }}>
        複数の旧パスを一つの「集約先」文字列にまとめて正規化します。変換ルールタブで、置換前に集約先の文字列(例: <code>{'{hoge-canonical}'}</code>)を指定すれば、
        ここに登録したどのパターンでも一致してその変換ルールが発火します。集約先そのものがクリップボードに残ることはありません(対応する変換ルールがない場合は何も変更しません)。
      </div>
      {groups.length === 0 && (
        <div style={{ fontSize: 12, color: 'var(--text-faint)', padding: '20px 0', textAlign: 'center' }}>
          エイリアスグループはまだありません。冗長な変換ルールが増えてきたら活用してください。
        </div>
      )}
      {groups.map(g => (
        <GroupCard key={g.id} group={g} />
      ))}
      <div style={{ marginTop: 8 }}>
        <PrimaryBtn onClick={addAliasGroup}>＋ エイリアスグループを追加</PrimaryBtn>
      </div>
    </div>
  )
}
