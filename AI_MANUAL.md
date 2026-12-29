# AIに希望の図面をコードで書かせるマニュアル

Manual-CAD用の図面を、AI（Geminiなど）にコードで書かせるためのマニュアル。
この文書をそのままAIへ渡し、最後に「希望の図面」を書いて依頼する。

## 依頼の型（これをコピーして使う）

```text
添付のマニュアルどおり、Manual-CAD用の図面コード（JSON配列）だけを出力してください。
説明文は不要です。寸法が未定の部分は勝手に決めず、コードの後に「未定: ○○」と書いてください。

希望の図面:
- 形: （例: 100×60の長方形の板）
- 穴・円: （例: 中心に直径20、四隅に直径6、端から10の位置）
- 中心線: （例: 板の中心を通る縦横の一点鎖線）
- 寸法: （例: 横100と縦60の寸法を外側に入れる）
- その他: （例: 左下を原点にする）
```

希望は、形・大きさ・穴や円の位置と直径・中心線の有無を分けて書くほど、AIが間違えない。
「直径」と「半径」を取り違えやすいので、希望では直径で書き、コードでは半径に直させる（下記）。

## 座標と単位

- 2D平面。Xは右がプラス、Yは上がプラス。
- 単位は mm。数値は実数でよい。
- 原点は希望で指定する。指定が無ければ左下を (0, 0) にする。
- 円弧の角度はラジアン、反時計回りがプラス。

## 出力形式（JSON配列）

図面は要素（エンティティ）の配列で書く。1要素 = 1行。

```json
[
  {"id":"e1","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"line","start":{"x":0,"y":0},"end":{"x":100,"y":0}}},
  {"id":"hole1","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"circle","center":{"x":50,"y":30},"radius":10}}
]
```

要素の種類は5つだけ。

| type | 必須項目 | 意味 |
|---|---|---|
| `line` | `start`, `end` | 線分 |
| `x_line` | `origin`, `dir` | 無限直線（中心線・投影線用。`dir`は方向） |
| `circle` | `center`, `radius` | 円 |
| `arc` | `center`, `radius`, `start_angle`, `end_angle` | 円弧 |
| `dimension` | `start`, `end`, `offset` | 寸法（2点間の距離。`offset`は寸法線までの垂直距離、符号で向き） |

共通項目:

- `id`: 一意な文字列。重複させない（`plate1`, `hole_c` など意味のある名前）。
- `layer`: 下のレイヤー表から選ぶ。
- `color_override`: 通常は `null`（レイヤー色）。変えたいときだけ `[R,G,B]`。
- `linetype_override`: 通常は `null`（レイヤーの線種）。変えたいときだけ下の線種名。
- `locked`: 通常は `false`。手で直したくない要素だけ `true`。

## レイヤーと線種

| layer | 用途 | 既定の線種 |
|---|---|---|
| `OUTLINE` | 外形・穴などの実体 | 実線 |
| `CENTER` | 中心線 | 一点鎖線 |
| `PROJ` | 投影線・構築線 | 二点鎖線 |
| `DIM` | 寸法まわり | 実線 |

線種名（`linetype_override` に書く値）:

| 値 | 線種 | 使う場面 |
|---|---|---|
| `"solid"` | 実線 | 外形 |
| `"dashed"` | 破線 | 隠れ線（見えない辺） |
| `"center"` | 一点鎖線 | 中心線 |
| `"phantom"` | 二点鎖線 | 想像線・投影線 |
| `"dotted"` | 点線 | 補助 |
| `"long_dashed"` | 長破線 | 切断線など |

中心線は `CENTER` レイヤーに置けば、自動で一点鎖線になる。線種を個別に書く必要はない。

## 書き方の決まり

1. **直径→半径**: 希望が直径20なら `radius: 10`。ここが一番の間違いどころ。
2. **座標は全部書く**: 「四隅」などの省略をせず、要素ごとに座標を数値で書く。
3. **基準を決める**: 左下原点など基準点を最初に決め、他はそこからの位置で計算する。
4. **外形は閉じる**: 長方形なら4本の線分の端点が一致しているか確認する。
5. **中心線は `x_line`**: 板の外まで伸びる無限直線で書く。線分で短く書かない。
6. **未定は未定と書く**: 寸法が希望に無い部分は、勝手に決めず「未定: ○○」と出す。
7. **説明文を混ぜない**: 出力はJSON配列と、必要な場合の「未定」一覧だけ。

## 例: 100×60の板、中心に直径20の穴、四隅に直径6の穴（端から10）、中心線あり

```json
[
  {"id":"plate1","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"line","start":{"x":0,"y":0},"end":{"x":100,"y":0}}},
  {"id":"plate2","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"line","start":{"x":100,"y":0},"end":{"x":100,"y":60}}},
  {"id":"plate3","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"line","start":{"x":100,"y":60},"end":{"x":0,"y":60}}},
  {"id":"plate4","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"line","start":{"x":0,"y":60},"end":{"x":0,"y":0}}},
  {"id":"hole_c","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"circle","center":{"x":50,"y":30},"radius":10}},
  {"id":"hole_1","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"circle","center":{"x":10,"y":10},"radius":3}},
  {"id":"hole_2","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"circle","center":{"x":90,"y":10},"radius":3}},
  {"id":"hole_3","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"circle","center":{"x":90,"y":50},"radius":3}},
  {"id":"hole_4","layer":"OUTLINE","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"circle","center":{"x":10,"y":50},"radius":3}},
  {"id":"center_h","layer":"CENTER","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"x_line","origin":{"x":50,"y":30},"dir":{"x":1,"y":0}}},
  {"id":"center_v","layer":"CENTER","color_override":null,"linetype_override":null,"locked":false,"kind":{"type":"x_line","origin":{"x":50,"y":30},"dir":{"x":0,"y":1}}}
]
```

## 受け取ったら確認すること

- 穴の `radius` が直径の半分になっているか。
- 外形の端点が一致して閉じているか。
- 中心線が `CENTER` レイヤーで、穴の中心を通っているか。
- `id` が重複していないか。
- 「未定」が残っていたら、寸法を決めて再依頼する。

注: このJSONをManual-CADへ読み込む入口はまだ未実装（v0.4時点）。形式は確定しているので、先にAIへ書かせて溜めておくことはできる。
