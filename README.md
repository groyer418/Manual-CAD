# CAD-RS

Rust + egui/eframe で作る、自作2D CAD。AutoCAD風のコマンドラインと、AIがJSONパッチで図形を追加・削除できる仕組みを持つ。

仕様の正本は [SPEC.md](SPEC.md)。

## v0.1 の機能

- 線分・円の描画（初期図形として100×60の矩形）
- コマンドライン: `L x1 y1 x2 y2`（線分）、`C cx cy r`（円）、`AUTODIM`（自動寸法ON/OFF）、`CLEAR`（未ロック要素の全削除）
- 自動寸法: 全要素の外形寸法（幅W・高さH）を水色で表示
- AIパッチ: JSON配列（`add` / `delete` / `clear_unlocked`）を貼って適用
- `locked` 保護: ロックした要素はAIパッチやCLEARで消えない（黄色表示）
- 中ボタンドラッグでパン、マウスホイールでズーム

未実装（v0.2予定）: マウス直接作図、OSNAP、窓選択、DXF入出力、保存・読み込み。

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
- `src/main.rs` の `Stroke::new(2.0, ...)` など3か所は、将来のRustでエラーになる小数リテラルの型推論警告が出る（`2.0_f32` と書けば解消）。

## 今後の予定

- v0.2: OSNAP、窓選択/交差選択、マウス直接作図、DXF入出力
- Phase 2: 第三角法3面図の軸整合チェック→3Dたたき台変換
- Phase 3: 2.5Dオフセット、ポケット/輪郭、Gコード出力
