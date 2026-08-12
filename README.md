# RepathClip

Windows向けの常駐クリップボード変換ツール。ファイルサーバ移行などで古いパス(`\\old-server\share\file.txt`)が使えなくなったとき、コピーした瞬間に新パス(`\\new-server\share\file.txt`)へ自動で書き換える。

## ダウンロード

ビルド不要ですぐ試したい場合は、[Releases](https://github.com/hiroudev/repathclip/releases/latest) から以下のどちらかをダウンロードして実行してください(管理者権限・Rust/Node環境は不要)。

- `RepathClip_x.y.z_x64_en-US.msi` — Windows標準MSIインストーラー
- `RepathClip_x.y.z_x64-setup.exe` — NSIS製セットアップ

## 特徴

- タスクトレイに常駐し、クリップボードのテキスト変化を監視して置換ルールを自動適用
- 変換ルールは複数登録可能。同時に一致する場合は登録順で先勝ち(競合は設定画面で警告表示)
- エイリアス機能: 複数の旧パスを1つの集約先にまとめてから最終ルールへ渡す、多段の正規化に対応
- 置換成功時にWindowsトースト通知を表示(ルールごとに文言テンプレートを割り当て可能、ON/OFF切替あり)
- ルール・エイリアス・通知テンプレートをJSONでエクスポート/インポート

## 動作要件

- Windows 10 / 11 (64bit)

## ビルド方法

Tauri 2 + React + TypeScript 製。

```bash
npm install
npm run tauri:dev    # 開発起動
npm run tauri:build  # .msi / .exe を生成(src-tauri/target/release/bundle/ 配下)
```

Rust ツールチェーン([rustup](https://rustup.rs/))と Node.js が別途必要。UIのデザイントークンは [flex-design](https://github.com/hiroudev/flex-design) を使用。

## ライセンス

[MIT](./LICENSE)
