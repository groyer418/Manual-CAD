# Manual-CAD

Rust + egui/eframe で作る、自作2D CAD。AutoCAD風のコマンドラインとマウス作図を持つ。

仕様の正本は [SPEC.md](SPEC.md)。外部AIに図面コードを書かせるときは [AI_MANUAL.md](AI_MANUAL.md) を渡すこと。

![Manual-CAD v0.4 画面](docs/Manual-CAD-v0.4-ss.png)

ビルド済みEXE: [Manual-CAD-v0.4.exe](Manual-CAD-v0.4.exe)

## v0.4 の機能

- 線種6種: 実線 / 破線（隠れ線）/ 一点鎖線（中心線）/ 二点鎖線（想像線）/ 点線 / 長破線。レイヤーごと＋選択要素ごとの上書き、プレビュー付き
- 中心線レイヤーは最初から一点鎖線、投影線レイヤーは二点鎖線
- exeファイル名とタイトルを Manual-CAD＋版 に統一し、exeもリポジトリへ同梱

## v0.3.1 の機能

- Shift+左ドラッグで図面移動
- 下部コマンド欄の配置ずれ修正

## v0.3 の機能

- コマンドごとにアイコン＋日本語ラベル＋キー表記のツールバー
- 画面表記を日本語化（レイヤー名も外形線・中心線・投影線・寸法と表示）
- 日本語フォントをWindows標準フォントから起動時に読み込み

以下はv0.2から継続する機能。

- マウス作図: `L`（線分・連続）、`XL`（構築線/投影線）、`C`（円）を左クリックで作図、右クリックで中断
- OSNAP（`F3`）: 端点（END）・中点（MID）・円中心（CEN）に吸着。直交モードは `F8`
- 製図4点セット: `XL`（投影線）、`O <dist>`（平行オフセット）、`TR`（トリム）、`F <radius>`（角Rフィレット）
- レイヤー: 追加・表示/ロック切替・RGBカラーピッカー（ByLayer）、要素ごとの色上書き
- 部品登録・配置（`I`、CEN吸着）
- コマンドバー: 履歴上下キー、`Esc` キャンセル、`Ctrl+Z` / `Ctrl+Y`（Undo/Redo）
- 中ボタンドラッグでパン、マウスホイールでズーム

v0.1にあった自動寸法とAI JSONパッチは、v0.2のコードには入っていない。
未実装: 窓選択、DXF入出力、保存・読み込み。

## ビルド

Windows上:

```powershell
cargo build --release
```

LinuxからWindows向けクロスビルド（cargo-zigbuild使用）:

```bash
cargo zigbuild --release --target x86_64-pc-windows-gnu
```

生成物は `target/x86_64-pc-windows-gnu/release/cad_rs.exe`。

## 既知の注意

- コンソールサブシステムのため、起動時にコンソール窓も開く。
- 小数リテラルの型推論警告が6件出る（将来のRustでエラー化。`2.0_f32` のように書けば解消）。
- `serde_json` は現在未使用（依存だけ残っている）。

## 今後の予定

- Phase 2: 第三角法3面図の軸整合チェック→3Dたたき台変換
- Phase 3: 2.5Dオフセット、ポケット/輪郭、Gコード出力
