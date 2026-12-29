# CAD-RS v0.1 仕様書（2D CAD優先・AutoCAD風・AI連携・自動寸法）

## 1. 目的・開発方針
- **段階的開発**：Phase 1（2D CAD）を安定させてから Phase 2（第三角法3面図→3D）、Phase 3（CAM / Gコード）へ移行する。
- **ターゲット**：Windows向けネイティブEXE（Rust）。
- **役割分担**：
  - Gemini：仕様書・Rustコード作成・コンパイルエラー修正
  - Muse：Windows環境での `cargo check` / `cargo build --release` 実行・ログ共有・起動確認

## 2. Phase 1（v0.1）機能仕様
### 2.1 画面構成（AutoCAD風）
- **中央**：2D作図キャンバス
  - 中ボタンドラッグ：パン（移動）
  - マウスホイール：ズーム
  - エンティティ描画（`OUTLINE` 通常＝緑、`locked = true`＝黄）
  - 自動寸法描画（水色）
- **下部**：コマンドライン
  - 履歴ログ表示＋入力欄（Enterまたは実行ボタンで確定）
  - 対応コマンド：
    - `L x1 y1 x2 y2`：線分追加
    - `C cx cy r`：円追加
    - `AUTODIM`：自動寸法モード ON/OFF 切替
    - `CLEAR`：未ロック要素を全削除
- **右パネル**：AIパッチ適用＆要素管理
  - 自動寸法モード ON/OFF チェックボックス・再生成ボタン
  - AIが出力した JSON パッチ（`Add` / `Delete` / `ClearUnlocked`）の適用
  - エンティティ一覧と `locked` チェックボックス（手書き修正保護）

### 2.2 データ仕様
- `Entity`: `id`, `layer`, `locked`, `kind` (`line` / `circle`)
- `AutoDim`: `label`, `p1`, `p2`, `offset`, `locked`
- 保護ルール：`locked = true` の要素・寸法は、AIパッチや自動寸法再生成で上書き・削除しない。

## 3. ビルド・動作確認手順（Muse向け）
1. `cad_rs/` ディレクトリへ移動
2. `cargo check` を実行（エラーが出た場合は全文を共有）
3. 問題なければ `cargo build --release` を実行
4. `target/release/cad_rs.exe` の生成と起動を確認

## 4. 今後の拡張予定
- **v0.2**：OSNAP（端点・中点・中心吸着）、窓選択/交差選択、マウスドラッグによる直接作図、DXF入出力
- **Phase 2**：第三角法の3面図（正面・平面・右側面）の軸整合チェック→3Dたたき台変換
- **Phase 3**：2.5Dオフセット計算・ポケット/輪郭・Gコード出力
