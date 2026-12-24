# 群 charts-2 の報告

EasyUI の `7b8ea60` で増えたグラフの 3 部品を、ブランチ `feat/charts-2` に作りました。部品ごとに 1 つずつ commit してあります（push はしていません）。gallery の撮影を直した `b76285a` も、統合のセッションの依頼で取り込んであります（`ebe3bd5`）。

## 部品

部品の型は `egpui` の直下に `pub use` してあります。各モジュールの doc の最後に、同じ内容の「EasyUI との違い」を英語で書いてあります。

### Context Meter（`context-meter`）

- 型: `ContextMeter`・`ContextMeterBreakdownItem`・`ContextMeterThresholds`（`src/context_meter.rs`）
- EasyUI との違い
  - カードの `ring-1` は描きません。inline の `boxShadow` が上書きするので、easyui.site でも見えません
  - 数の字の間隔（-0.035em）は `text::TrackedText` で写しました。その行の `items-baseline` は `text::baseline_margins` の余白でそろえます
  - ポインターの下の区切りは高さを 1.3 倍にし、端を新しい高さの半分の丸みにします。CSS の `scaleY` は元の丸みを縦に伸ばすので、端が少し平たくなります
  - Compact ボタンの `active:scale-[0.96]` は、地・枠・icon・文字を 0.96 倍で描きます。easyui.site と同じく、すぐに切り替わります
  - `role="progressbar"`・`aria-*`・読み上げ用の文・`className` は省きました
  - `prefers-reduced-motion` は読みません。動きは `ContextMeter::animated` で止めます

### Dot Matrix Chart（`dot-matrix-chart`）

- 型: `DotMatrixChart`・`DotMatrixEvent`・`DotMatrixPoint`・`DotMatrixSample`・`DotMatrixTheme`（`src/dot_matrix_chart.rs`）
- EasyUI との違い
  - 点は、元の `<canvas>` と同じ計算で窓の倍率の画像に描き、変わるまで使い回します。GPUI の `paint_quad` は位置と大きさを画面の画素に丸めるので、点の大きさが数種類になってしまうためです
  - イベントの `hour` と `x` は 1 つの `x` にしました。`data` は、系列が 1 つの `data` と、期間ごとの `ranges` の 2 つのメソッドです。色は `Hsla` で、alpha は使いません（EasyUI も hex の alpha を使いません）
  - `theme="auto"` は EGPUI の `Theme` に従います。テーマの切り替えは、`transition-colors duration-200` を付けずにすぐ描きます
  - Ctrl・Alt・Cmd を押しながらの矢印は、部品では受けず、外側の要素に渡します。EasyUI は、このときも印を動かします
  - タッチはマウスと同じ扱いです。EasyUI は、指を離すと印の hover を消します
  - カードの `ring-1`（easyui.site でも見えない）・`role`・`aria-label`・`className` は省きました

### Stacked Area Chart（`stacked-area-chart`）

- 型: `StackedAreaChart`・`StackedAreaSeries`・`StackedAreaPoint`・`StackedAreaRange`・`StackedAreaPin`・`StackedAreaMarker`（`src/stacked_area_chart.rs`）。見本のデータは `StackedAreaChart::default_series()` と `default_ranges()` です
- EasyUI との違い
  - ピンは、左端を線に合わせます。元の class は中央に合わせる `-translate-x-1/2` ですが、framer-motion の `transform` が上書きするので、easyui.site でも左端が線に合っています
  - 値の一覧と吹き出しの `backdrop-blur-sm` はありません（地の不透明度は 95%）
  - 大きくなったピンの絵がポインターを受けるのは、元の 24px の範囲です
  - Ctrl・Alt・Cmd を押しながらの矢印は、部品では受けず、外側の要素に渡します。EasyUI は、このときも十字線を動かします
  - `areaClassName` の代わりに、明るい表示と暗い表示の色を渡す `StackedAreaSeries::area_colors` があります。期間の `label` とピンの `seriesKeys` は、EasyUI が読んでいないので省きました
  - テーマの切り替えは、`transition-colors duration-200` を付けずにすぐ描きます
  - `sm:` は、窓の幅が 640px 以上のときです
  - カードの `ring-1`（easyui.site でも見えない）・`role`・`aria-*`・`ariaLabel`・`className` は省きました。`prefers-reduced-motion` は読みません
- 不透明な面は、上の面から順に、下の面の縁の 1px 下まで塗って重ねます。隣り合う面を別々に塗ると、境目の画素に背景の色が混ざり、暗い線が見えたためです（easyui.site では見えません）

## 共通の部分への提案

どれも直していません。部品の中で対応してあります。

- `chart::to_fixed` と `animated_number::to_fixed` は、10 進の表記を見て丸めるので、JavaScript の `toFixed` と違う結果になることがあります（1.45 を小数 1 桁にすると、JavaScript は `1.4`）。Context Meter と Dot Matrix Chart は `context_meter::one_decimal`、Stacked Area Chart は `two_decimals` で丸めています
- `PathIcon` は、半透明の色で線を描くと、線の端の丸が二重に塗られて濃くなります。Stacked Area Chart のチップの「＋」と「×」は、1 つの `Mesh` にまとめて塗っています。また、view box が 24 に固定なので、16 や 12 の icon は path を拡大して渡す必要があります
- `chart::Baseline` に、canvas の `textBaseline` の `middle` と `top` に当たるものがありません
- `chart::focus_outlines` は、ページ共通の枠も必ず描きます。`focus-visible:outline-none` で枠を消している部品では使えず、`focus::outline` を直接使いました
- 内側の枠（`ring-inset`）を描く共通の関数がありません
- `EGPUI_SCRIPT` の `click` は、いつも 1 回目のクリックとして届くので、ダブルクリックを試せません

## 確かめたこと

- `AGENTS.md` の「確かめる」の 4 つのコマンドが通ること
- 3 つのページを `EGPUI_SCRIPT="wait 5000"` で動かし、落ちずに終わり、ログに何も出ないこと
- 暗い表示と明るい表示の画像を easyui.site の見本と並べ、大きさ・色・余白が同じこと
- 操作のあとの画像が見本と同じこと
  - Context Meter: hover・クリック・Tab・Compact
  - Dot Matrix Chart: hover・印の固定・ドラッグ・Tab・矢印・Escape・見出しと期間を付けた形
  - Stacked Area Chart: 図とピンの hover、ピンのクリック、期間・チップ・switch の切り替え、Tab の枠、矢印、`smooth`・`legend_order`・`format_value`・`following_label` を渡した形。期間と隠す系列を親が持つ形は、コールバックが届いて表示が変わること
- Stacked Area Chart の動き（値の一覧・吹き出し・ピンの出入り、期間の選択の地、switch のつまみ）をログに書き、見本で毎フレーム読んだ値と並べて、始まりの 1〜2 フレームのずれを除いて同じこと

見本の字の間隔（body の `-0.011em`）は、EGPUI の決まりどおり付けていません。文の幅は、その分だけ見本より広くなります。

## 確かめていないこと

- Dot Matrix Chart のダブルクリック（gallery の手順では送れません）
- Context Meter の動きの途中の値。止まった形は見本と比べましたが、途中の値をログでは比べていません
- タッチの操作と、macOS 以外での見た目
- Stacked Area Chart の、写真を渡したピン（`StackedAreaPin::avatar`）と、窓の幅が 640px 未満のときの形を、見本の画像と並べて比べること。gallery では撮り、元の class の値どおりの大きさと並びになることを見ました
- Dot Matrix Chart の、期間のボタンの色が変わる途中の値
