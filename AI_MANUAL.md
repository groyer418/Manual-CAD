# AI向けマニュアル: CAD-RSの図面コードを書く

この文書は、Geminiなどの外部AIにCAD-RS用の図面コードやRustコードを書かせるときに、そのまま渡すためのマニュアルである。対象は Manual-CAD v0.4（Rust + egui/eframe 0.29、Windows EXE）。

## 1. まず守ること

- 画面表記は日本語。コマンド名（`L` / `XL` / `C` / `O` / `TR` / `F` / `I`）だけ英字のまま。
- コマンドには必ず、意味が分かるアイコン＋日本語ラベル＋キー表記を付ける。文字だけのボタンにしない。
- 既存機能を黙って落とさない。落とす場合は仕様書に「削除」と明記する。
  - 実例: v0.1にあった自動寸法とAI JSONパッチは、v0.2で黙って消えた。こういう落とし方は禁止。
- 版を上げたら、`Cargo.toml` の version、ウィンドウタイトル、exeファイル名をそろえる。
- 渡す前に `cargo check` が通る形にする。通らないコードを「完成」と言わない。

## 2. 座標と単位

- 2D平面。Xは右がプラス、Yは上がプラス（画面ではYを反転して描く）。
- 単位は mm を想定した実数（`f64`）。初期図形は 100 × 60 の矩形。
- 角度はラジアン。円弧の `start_angle` / `end_angle` もラジアンで、反時計回りがプラス。

## 3. 図面データ（エンティティ）の形式

図面はエンティティの配列で表す。serdeのJSON形式は次のとおり。

```json
[
  {"id":"e1","layer":"OUTLINE","color_override":null,"locked":false,
   "kind":{"type":"line","start":{"x":0.0,"y":0.0},"end":{"x":100.0,"y":0.0}}},
  {"id":"hole1","layer":"OUTLINE","color_override":[255,200,60],"locked":false,
   "kind":{"type":"circle","center":{"x":50.0,"y":30.0},"radius":10.0}}
]
```

要素の種類は4つだけ。新しい種類を増やす場合は、描画・吸着・選択・トリムの全対応をセットで書く。

| type | 必須項目 | 意味 |
|---|---|---|
| `line` | `start`, `end` | 線分 |
| `x_line` | `origin`, `dir` | 構築線/投影線（無限直線。`dir`は方向ベクトル） |
| `circle` | `center`, `radius` | 円 |
| `arc` | `center`, `radius`, `start_angle`, `end_angle` | 円弧 |

共通項目:

- `id`: 一意な文字列。重複させない（例: `e21`, `hole1`）。
- `layer`: レイヤー名。既定は `OUTLINE`（外形線）/ `CENTER`（中心線）/ `PROJ`（投影線）/ `DIM`（寸法）。内部名は英字、画面表示は日本語。
- `color_override`: `null` ならレイヤー色。`[R,G,B]`（各0〜255）で要素ごとの色上書き。
- `linetype_override`: `null` ならレイヤーの線種。`"solid"`（実線）/ `"dashed"`（破線・隠れ線）/ `"center"`（一点鎖線・中心線）/ `"phantom"`（二点鎖線・想像線）/ `"dotted"`（点線）/ `"long_dashed"`（長破線）。
- レイヤー自体にも `linetype` がある。既定は OUTLINE=実線、CENTER=一点鎖線、PROJ=二点鎖線、DIM=実線。中心線は CENTER レイヤーに置けば自動で一点鎖線になる。
- `locked`: `true` の要素は削除・トリム・色変更の対象にしない。手書き修正の保護用。

注意: このJSONを読み込む入口（AIパッチ適用）は v0.3 にはまだ無い。v0.1にはあった。AIが図面コードを出すときは、上の形式で出し、読み込み口の実装が必要ならその旨を明記すること。実装済みのように書かない。

## 4. コマンド一覧

| コマンド | 日本語 | 動作 |
|---|---|---|
| `L` | 線分 | 左クリックで連続作図。右クリック/Escで中断 |
| `XL` | 構築線 | 2点で無限直線。三面図の投影線用、レイヤーは `PROJ` |
| `C` | 円 | 中心→半径の2クリック |
| `O <距離>` | オフセット | 選択中の線分/構築線を平行複写。距離省略時はクリックで対象選択 |
| `TR` | トリム | クリックした線分を削除（交点分割は未実装） |
| `F <半径>` | フィレット | 2本の線分を順にクリックして角Rの円弧を追加 |
| `I` | 部品配置 | 登録部品をクリック位置へ配置（中心吸着あり） |
| `CLEAR` | 全削除 | ロックされていない要素を全削除 |
| `F3` | 吸着 | 端点・中点・中心への吸着 ON/OFF |
| `F8` | 直交 | 水平・垂直固定 ON/OFF |
| `Ctrl+Z` / `Ctrl+Y` | 元に戻す / やり直し | Undo/Redo（履歴64件） |

操作の共通ルール:

- Shift+左ドラッグ、または中ボタンドラッグで図面移動（パン）。マウスホイールでズーム。
- 右クリックとEscは中断・選択解除。
- 吸着マーカーには「端点」「中点」「中心」と日本語で表示する。

## 5. 図面コードの書き方（例）

「100×60の板に、中心へ直径20の穴、四隅に直径6の穴」という依頼なら、エンティティはこうなる。座標を省略せず、全部書くこと。

```json
[
  {"id":"plate1","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"line","start":{"x":0,"y":0},"end":{"x":100,"y":0}}},
  {"id":"plate2","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"line","start":{"x":100,"y":0},"end":{"x":100,"y":60}}},
  {"id":"plate3","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"line","start":{"x":100,"y":60},"end":{"x":0,"y":60}}},
  {"id":"plate4","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"line","start":{"x":0,"y":60},"end":{"x":0,"y":0}}},
  {"id":"hole_c","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"circle","center":{"x":50,"y":30},"radius":10}},
  {"id":"hole_1","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"circle","center":{"x":10,"y":10},"radius":3}},
  {"id":"hole_2","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"circle","center":{"x":90,"y":10},"radius":3}},
  {"id":"hole_3","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"circle","center":{"x":90,"y":50},"radius":3}},
  {"id":"hole_4","layer":"OUTLINE","color_override":null,"locked":false,"kind":{"type":"circle","center":{"x":10,"y":50},"radius":3}},
  {"id":"center_h","layer":"CENTER","color_override":null,"locked":false,"kind":{"type":"x_line","origin":{"x":0,"y":30},"dir":{"x":1,"y":0}}},
  {"id":"center_v","layer":"CENTER","color_override":null,"locked":false,"kind":{"type":"x_line","origin":{"x":50,"y":0},"dir":{"x":0,"y":1}}}
]
```

書き方の原則:

- 外形は `OUTLINE`、中心線は `CENTER`、投影線は `PROJ`、寸法は `DIM` に分ける。
- 直径で言われたら半径に直して書く（直径20 → `radius: 10`）。取り違えが一番多い。
- 同じ座標を何度も計算させない。基準点（左下原点など）を最初に決めて、相対で書く。
- 寸法が未定の部分は勝手に決めず、「未定: ○○」と明記する。

## 6. Rustコードを書くときの注意（過去の実エラー）

- 色ピッカーは `[u8; 3]` 用の `color_edit_button_srgb` を使う。`color_edit_button_rgb` は `[f32; 3]` 用で、型エラーになる（v0.2で実際に発生）。
- `self.entities.retain(|e| ... self.メソッド ...)` は借用エラーになる。必要な情報（ロック中レイヤー名など）を先に集めてから `retain` する（v0.2で実際に発生）。
- `egui::Stroke::new(2.0, color)` の小数リテラルは将来エラーになる。`2.0_f32` と書く。
- 日本語表示にはフォントが要る。egui標準フォントに日本語は入っていない。Windowsの `C:\Windows\Fonts\YuGothM.ttc` などを起動時に読み込み、`FontDefinitions` の Proportional / Monospace の末尾へ追加する（v0.3で実装済み。消さないこと）。
- アイコンは画像ファイルではなく、`Painter` の線・円・多角形で描く（v0.3の `draw_icon` 参照）。外部画像に依存しない。
- 新しい依存クレートを足す場合は理由を書く。無料で使えるものだけ。有料API前提の設計にしない。

## 7. 渡し方

- 仕様書（SPEC.md）とコード一式（`Cargo.toml` + `src/main.rs`）を zip にして渡す。
- 仕様書には、追加した機能、削除した機能、未実装のものを分けて書く。
- ビルド担当が `cargo check` → `cargo build --release` → 起動確認とスクリーンショット確認を行う。エラーが出たら全文が返ってくるので、それを直して次版を出す。
- レイアウトを変えたら、スクリーンショットで見切れ・重なりが無いか確認する。

## 8. 現在の未実装（実装済みと書かないこと）

- 図面の保存・読み込み、DXF入出力
- AI JSONパッチの読み込み口（形式は第3節のとおり。v0.1にはあった）
- 自動寸法（v0.1にはあった）
- 窓選択/交差選択、交点でのトリム分割
- 第三角法3面図→3D変換（Phase 2）、Gコード出力（Phase 3）
