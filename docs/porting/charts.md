# 群 charts の報告

群 charts の 12 部品を、ブランチ `feat/charts` に作りました。部品ごとに 1 つずつ commit してあります（push はしていません）。

- 確かめたこと: `AGENTS.md` の「確かめる」の 4 つのコマンド（`cargo fmt --all`・`cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`・`cargo test --locked --features gpui/runtime_shaders`・`cargo build --example gallery --features gpui/runtime_shaders`）が通ること。12 個の gallery のページを `./target/debug/examples/gallery <slug>` で 1 つずつ開き、5 秒動き続けて、ログに panic が無いこと
- gallery のページの中身: 統合のセッションの依頼どおり、`src/components/docs/detail/demos/items/<slug>.demo.tsx` に合わせました
- 見た目は元のコードの値を写し、そのあと easyui.site の見本と gallery の窓の画像を並べて比べました（「見本との見た目の比較」）

## フォーカスとキー

browser でフォーカスを取れる要素を、元と同じ順で Tab の並びに入れ、元の class のとおりにフォーカスの枠を描き、元の `onKeyDown`・`onFocus`・`onBlur` を写しました。

- Tab で止まる要素: 図（`<svg tabIndex={0}>`、Stat Card の `<div tabIndex={0}>`、Candlestick の図）と、すべての `<button>`・`<a href>` です。Traffic Card の期間の切り替えは、元と同じく選んだボタンだけが並びに入り（`tabIndex={on ? 0 : -1}`）、矢印で選択とフォーカスを移します。Candlestick の図は、表示できないとき（読み込み中・エラー・データなし）は並びから外れ、クリックではフォーカスを取ります（`tabIndex={-1}`）。Traffic Card と Interactive Area Chart の図は、元で `<svg>` が出ているとき（2 点以上、幅が分かったあと）だけフォーカスを取ります
- フォーカスの枠: `index.css` の決まり（2px の `indicator_active`、2px 外。部品の `outline-none` では消えない）と、部品の `focus-visible:ring-*`（`chart-primitives` の `focus` は 2px の neutral-400/70、暗い表示は white/40。図は neutral-400/60 と white/30）を、`chart::focus_outlines` で描きます。Metric HUD の名前のボタンは `focus-ring`（1px の `accent_ring`、1px 外）です
- 枠が出るとき: Tab でフォーカスが来たときと、フォーカスのある要素でキーを押したときです。Chrome は、クリックでフォーカスを取った図でも、矢印などのキーを押すと `:focus-visible` になります（easyui.site の Bar Chart で、クリックのあとは枠が無く、→ を押すと出ることを確かめました）。図のキーの処理から `focus::focus_from_key` を呼んで、同じにしています（`chart::key_pressed`）
- `onBlur`: 図からフォーカスが外れたら、選んだ点を消します。Donut Chart の凡例と Earnings の内訳は、フォーカスのある行の項目を示し、外れたら消します（`onFocus`・`onBlur`）。描くたびにフォーカスの有無を前のフレームと比べて写しています（`chart::blurred`）
- ボタンの Enter と Space は GPUI が `on_click` を呼びます。Candlestick の「Charts by TradingView」のリンクは、Enter だけで開きます
- 枠が元と違って見えるもの: Stat Card は、元の `style` の `boxShadow` が `ring`・`focus-visible:ring-2` を上書きするので、ページの枠だけです。Candlestick の図の `ring-inset` は、lightweight-charts の地（`surface`）の下に塗られて見えないので（easyui.site で確かめました）、ページの枠だけを描きます。いずれも元と同じ見た目です
- gallery の Candlestick のページの `ToggleChip` も、Tab で止まるボタンにしました

## 部品

部品の型は `egpui` の直下に `pub use` してあります。各モジュールの doc の最後に、同じ内容の「EasyUI との違い」を英語で書いてあります。

### Activity Heatmap（`activity-heatmap`）

- 型: `ActivityHeatmap`・`HeatDay`・`HeatmapMode`・`WeekStart`（`src/activity_heatmap.rs`）
- EasyUI との違い
  - SVG のマスは `canvas` に描きます。CSS の出だしの動き（`cj-cell`: 0.4 倍から大きくなり、現れる）は、最初に描いた時刻からの経過で毎フレーム計算します。あとで幅が広がって増えたマスは、この動きなしで出ます
  - 日付は `YYYY-MM-DD` の文字列です（JavaScript の `Date` に当たる型がありません）。`end_date` もデータも無いとき、最後の日は UTC の今日です（EasyUI は端末の地域の日付）
  - `role="img"`・`ariaLabel`・読み上げ用の live region・`className` は省きました（GPUI 0.2.2 にアクセシビリティの木がありません）
  - `prefers-reduced-motion` は読みません。動きは `ActivityHeatmap::animated` で止めます

### Bar Chart（`bar-chart`）

- 型: `BarChart`・`BarChartVariant`・`BarDatum`・`BarSeries`（`src/bar_chart.rs`）
- EasyUI との違い
  - SVG は `canvas` に描きます。棒は同じ形（上の角を 2 本の 2 次曲線で丸めた path）で、軸のラベルは同じ位置に文字を描きます
  - 読み上げ用の表・`role="img"`・`ariaLabel`・凡例の `aria-pressed`・`className` は省きました
  - 棒は、出だしの tween から 1.2 秒で（最後の棒が伸び切るのがそれより遅ければ、そのときに）spring に替わります。`egpui::motion` は transition が変わると動きをやり直すためで、framer-motion はやり直しません
  - `prefers-reduced-motion` は読みません。`BarChart::animated` で止めます

### Candlestick Chart（`candlestick-chart`）

- 型: `CandlestickChart`・`CandlestickChartTheme`・`CandlestickBar`・`CandlestickTime`・`CandlestickTimeframe`。関数 `candlestick_chart::sample_candlestick_data`・`candlestick_chart::default_candlestick_timeframes`（`src/candlestick_chart/`。`data.rs` がデータの読み込みと日付、`scale.rs` が lightweight-charts の軸の計算）
- EasyUI との違い
  - EasyUI は TradingView の lightweight-charts で描きます。ここでは `canvas` に、同じ見た目と同じ計算で描きます。値の幅に合わせた価格の軸、26px の時間の軸、10px のラベル、足の間隔と右の 4 本分の余白、見えている足に合わせた価格の範囲（余白は EasyUI の 0.08 と 0.26、出来高は 0.76 と 0.02）、価格と時間の目盛りの間隔、ローソク足と出来高の幅、最後の値の点線、前日の終値と十字線の破線、軸のラベルです。操作は EasyUI が有効にしているものです。ホイールでポインターの位置を中心に拡大し、図をドラッグして動かし、時間の軸をドラッグして間隔を変え、時間の軸のダブルクリックで最初の間隔に戻します
  - lightweight-charts のうち、慣性のスクロール・タッチとピンチ・重なった軸のラベルをずらす処理（`alignLabels`）・図が作れなかったときのエラー表示は入れていません（ここでは作るのに失敗しません）
  - `theme: Auto` は `cx.theme().is_dark()` に従います（GPUI には調べる `.dark` の class がありません）
  - `locale` はありません。価格・出来高・日付は `en-US` の書き方です
  - 文字列の時刻は、`YYYY-MM-DD` と ISO 8601 の日時を読みます（`Date.parse` はもっと多くの形を読みます）
  - 大きさは `sm:` 以上のもの（`px-5`、28px の価格、読み取り欄の出来高）です
  - 価格（-0.03em）・ticker（0.04em）・取引所（0.08em）の字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）
  - アイコン（reset・chart・alert・refresh）は `canvas` に描き、線の端は四角です（GPUI 0.2.2 は線の端の形を指定できません）。期間のボタンの内側の枠は、ボタンの上に重ねた枠線です
  - 期間のボタンの並びは横にスクロールしません
  - `aria-*`・`role`・説明の文・読み上げの知らせ・読み上げ用の表・`ariaLabel`・`className` は省きました
  - 見本のデータ（`SAMPLE_CANDLESTICK_DATA`）は、元のコードを Node で動かした値と 420 本すべて同じになることを確かめました

### Donut Chart（`donut-chart`）

- 型: `DonutChart`・`DonutChartVariant`・`DonutDatum`（`src/donut_chart.rs`）
- EasyUI との違い
  - SVG の弧は、同じ丸い端の線の輪郭を塗って `canvas` に描きます
  - 中央の値の `tracking-[-0.03em]` は、字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）
  - `role="img"`・`ariaLabel`・凡例の `aria-pressed`・`className` は省きました
  - 幅が分かる 2 フレーム目から描きます（React は最初に描く前に測ります）
  - `prefers-reduced-motion` は読みません。`DonutChart::animated` で止めます

### Earnings（`earnings`）

- 型: `Earnings`・`EarningsPeriod`・`EarningsSource`・`EarningsPayout`。定数 `earnings::SOURCE_COLORS`、関数 `earnings::resample`（`src/earnings.rs`）
- EasyUI との違い
  - 推移の線は `canvas` に描きます。期間を変えたときの動き（framer-motion は SVG の `d` を spring で動かします）は、32 個の点をそれぞれ spring で動かします。`pathLength` の出だしは、線の先頭から長さの分だけ描きます
  - 内訳の帯の `scaleY` は中央を保って高さを変え、内訳の行の棒の `scaleX` は幅を変えます。丸い端の形が崩れないようにするためです
  - 合計の `tracking-[-0.04em]` は、字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）
  - 内訳の行の ▲ と ▼ は system の字で描きます。Geist に無く、browser も system の字で出すためです
  - 大きさは `sm:` 以上のもの（`p-6`、44px の合計、32px の期間のボタン）です
  - `locale` はありません。金額は `en-US` の書き方で、通貨の記号も `en-US` のものです
  - 推移の線は 2 フレーム目から描きます（先に幅を測ります）
  - `aria-*`・`role`・live region・読み上げ用の表・`className` は省きました
  - `prefers-reduced-motion` は読みません。`Earnings::animated` で出だしを止めます

### Funnel Chart（`funnel-chart`）

- 型: `FunnelChart`・`FunnelStage`（`src/funnel_chart.rs`）
- EasyUI との違い
  - SVG の棒・つなぎ・ラベルは `canvas` に描きます。つなぎの形は 4 つの角をそれぞれ spring で動かします
  - 見出しの `tracking-[-0.03em]` は、字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）。大きさの違う字を同じ baseline に並べる所（`items-baseline`）は、上の余白で並べます（GPUI の文は taffy に baseline を渡しません）
  - 読み上げ用の表・`role="img"`・`ariaLabel`・`className` は省きました
  - 幅が分かる 2 フレーム目から描きます
  - `prefers-reduced-motion` は読みません。`FunnelChart::animated` で止めます

### Interactive Area Chart（`interactive-area-chart`）

- 型: `InteractiveAreaChart`・`ChartPoint`。関数 `interactive_area_chart::make_series`・`interactive_area_chart::default_area_chart_data`（`src/interactive_area_chart.rs`）
- EasyUI との違い
  - SVG は `canvas` に描きます。左から右へ現れる動きは、同じ幅で切り取って描きます
  - 0.2 秒のうちに期間を 2 回変えると、最後の 2 つの軸だけを入れ替えます（`AnimatePresence` は 3 つ以上を同時に消せます）
  - 値の `tracking-tight` は、字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）。期間のボタンの `active:scale-[0.97]` は省きました（transform がありません）
  - `role="img"`・`aria-label`・`className` は省きました
  - `prefers-reduced-motion` は読みません

### Live Line Chart（`live-line-chart`）

- 型: `LiveLineChart`・`LivePush`（`src/live_line_chart.rs`）
- EasyUI との違い
  - EasyUI の `source(push)` は片付けの関数を返します。ここでは `LivePush` を受け取り、値を送る `Task` を返します。図が消えると `Task` が捨てられて止まります
  - 線は毎フレーム `canvas` に描きます（EasyUI も `requestAnimationFrame` で SVG に直接書きます）。窓が開いている間は描き続けます（`IntersectionObserver` やページの表示状態がありません）
  - 値が 2 つ届くまで、線の先の点を描きません（EasyUI は左上の角に置きます）
  - 値の `tracking-[-0.035em]` は、字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）。一時停止のボタンの `active:scale-[0.97]` は省きました
  - `role="img"`・`ariaLabel`・`aria-pressed`・live region・`className` は省きました
  - `prefers-reduced-motion` は読みません

### Metric HUD（`metric-hud`）

- 型: `MetricHUD`・`MetricItem`・`MetricDelta`・`MetricTrend`・`MetricStatus`（`src/metric_hud.rs`）
- EasyUI との違い
  - 小さな推移の線は `canvas` に描きます。EasyUI は 400×120 の SVG を `preserveAspectRatio="none"` で枠に引き伸ばすので、線の太さと点も伸びます。そこで線の輪郭を 400×120 の中で作って同じように伸ばし、点は楕円にしました
  - 数・単位・差分の印を同じ baseline に並べる所（`items-baseline`）は、上の余白で並べます（GPUI の文は taffy に baseline を渡しません）
  - `role="region"`・`aria-label`・`aria-pressed`・`title`・そのまま渡す HTML の属性（`...props`）・`className` は省きました

### Stat Card（`stat-card`）

- 型: `StatCard`・`StatGrid`・`GoodWhen`（`src/stat_card.rs`）
- EasyUI との違い
  - 小さな推移の線は `canvas` に描きます。`pathLength` の出だしは、線の先頭から長さの分だけ描きます
  - 数の `tracking-[-0.035em]` は、字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）
  - カードの `overflow-hidden` は sparkline を丸い角で切ります。GPUI は四角で切るので、塗りと線を角の曲線で切って描きます（`chart::area_in_rounded_bottom`）。線の先の点と波紋は切りません
  - `StatGrid` は幅を測り、`repeat(auto-fit, minmax(min(100%, 210px), 1fr))` と同じ列の数を選びます（GPUI の grid に `auto-fit` がありません）
  - `role="group"`・`aria-label`・live region・`className` は省きました
  - `prefers-reduced-motion` は読みません。`StatCard::animated` で止めます

### Traffic Card（`traffic-card`）

- 型: `TrafficCard`・`TrafficChannel`・`TrafficPoint`・`TrafficRange`。定数 `traffic_card::TRAFFIC_COLORS`（`src/traffic_card.rs`）
- EasyUI との違い
  - SVG の縦長の丸い棒は `canvas` に描きます。出だしの動き（下を中心に `scaleY` 0.9 から、と現れる動き）は、その期間を最初に出した時刻から計算します（React は期間ごとに列を作り直します）
  - 数の `tracking-[-0.04em]` は、字の間隔は `chart::spaced` で写しました（1 文字ずつ形を作り、間隔を足して並べます）。題の `tracking-[-0.01em]`（0.14px）と、吹き出しの `backdrop-blur` は省きました
  - `aria-label`・live region・読み上げ用の表・`className` は省きました
  - 図の幅が分かる 2 フレーム目から描きます
  - `prefers-reduced-motion` は読みません。`TrafficCard::animated` で止めます

### Wallet Balance（`wallet-balance`）

- 型: `WalletBalance`・`WalletAccount`。関数 `wallet_balance::default_accounts`（`src/wallet_balance.rs`）
- EasyUI との違い
  - EasyUI は 340×400 の舞台を描き、`transform: scale` で幅に合わせます。GPUI 0.2.2 に transform が無いので、長さ（位置・大きさ・文字・角丸・影）をすべてその倍率で掛けます。隠したときのカードの `scale`（上の中央を中心に 0.89 倍）も、同じように長さを掛けます
  - カードのロゴは、描く倍率を受け取る関数です（`WalletAccount::logo`）。カードと一緒に縮むようにするためです。EasyUI ではロゴが必須ですが、ここではロゴの無いカードに口座の名前を出します（EasyUI は名前を `aria-label` にだけ使います）
  - 入れ物と目のアイコンは `canvas` に描きます。入れ物の `drop-shadow` は、同じ角の箱の影で代えました。縫い目の丸い端は、1px 長い四角い端にしました
  - 文字の間隔（`tracking-*`）は `chart::spaced` で写しました。ラベルの `tracking-[0.01em]`（0.15px）は省きました
  - カードの `overflow-hidden` は中身を丸い角で切ります。GPUI は四角で切るので、カードの色の上の白いグラデーションの層にも、カードと同じ角丸を付けました
  - WISE と PayPal のロゴの字は斜体になりません（assets に Geist の斜体がありません）
  - 値と伏せ字の入れ替えは不透明度だけを動かします（`filter: blur` がありません）
  - カードの `inset` の上の明るい線は、カードの角に合わせた 1px の上の枠線です
  - `role`・`aria-*`・live region・`className`・`style` は省きました
  - 目のボタンは、マウスで押している間に縮みます（`active:scale-[0.92]`）。Space を押し続けたときは縮みません
  - `locale` はありません。金額は `en-US` の書き方です
  - `prefers-reduced-motion` は読みません

## 見本との見た目の比較

12 の部品すべてを easyui.site の見本と並べて比べ、12 の部品で違う所を直しました。

### 比べ方

- gallery: `EGPUI_SHOT` と `EGPUI_SCRIPT` で、暗い表示と明るい表示の窓の画像を書き出しました。画像は 2 倍の大きさなので、px を 2 で割って比べました。hover は `move`、押したあとは `click`、Tab の枠は `key tab` で作りました
- 見本: Chrome で部品のページを開き、Preview の部品を `getBoundingClientRect()` と `getComputedStyle()` で測り、拡大した画面と並べました。`w-full` の見本は gallery と同じ幅に固定しました（Bar Chart と Live Line Chart は 768px、Activity Heatmap と Candlestick Chart は 896px、Stat Card と Metric HUD は 916px）
- 比べた状態: 既定の形、hover（Wallet Balance を除く 11 の部品。Wallet Balance には hover がありません）、選ぶ状態（Bar Chart の Stacked、Donut Chart の Gauge、Activity Heatmap の By hour、Traffic Card の Week、Earnings の内訳の行）、Tab の枠（12 の部品）、Wallet Balance の目のボタンを押したあと
- 動き: 終わりの形と、途中の 1〜2 点です。Traffic Card の数は、Week を押して 30ms 後に 42,296 で、元の曲線（0.9 秒、`cubic-bezier(0.23, 1, 0.32, 1)`）から出す値と合いました。動きの値（spring・時間・遅れ・曲線）は、コードで元と同じことを確かめました

### 部品ごと

- Activity Heatmap
  - 同じ: カード（896×285）、升の並び（最初の升 50, 127.3、間隔 15.6、大きさ 12.6）、hover の枠と tooltip の位置（294, 108）、By hour の表示、Tab の枠
  - 直した: 升の色が見本より薄かった（`Hsla::opacity` は alpha に掛けるのに、透明度を 2 回掛けていた）。見出しの 2 つの文を同じ baseline に並べた。tooltip が、出始めに仮の大きさで置かれて下から上がってきた
  - 残る違い: tooltip が 3px 広い（「全体に残る違い」の字の間隔）
- Bar Chart
  - 同じ: Grouped と Stacked の棒・軸・凡例、hover の tooltip の位置（467, 100）と高さ、Tab の枠
  - 直した: tooltip の出始めの位置（Activity Heatmap と同じ直し）
  - 残る違い: tooltip が 3.4px 広い（字の間隔と、字の幅の切り上げ）
- Candlestick Chart
  - 同じ: 明・暗のレイアウトと色、十字線と読み取りの箱（484, 185、高さ 108）、Tab の枠
  - 直した: 価格の軸が 7px 広く、足と軸が左に寄っていた（lightweight-charts の幅の式で出すようにした）。価格・ticker・取引所の字の間隔。NASDAQ の印などの `ring-1` が、影で地まで塗られていた。色の透明度を 2 回掛けていた所
  - 残る違い: OHLC の行の項目が 1 つあたり約 2.9px 広く、期間のボタンが 2〜3px 左にある（字の間隔と、字の幅の切り上げ）。見本の軸のラベルは、ページの字の間隔の分だけ細い
- Donut Chart
  - 同じ: 弧と凡例、hover の行の色、Gauge の表示、Tab の枠
  - 直した: 中央の値の字の間隔
- Earnings
  - 同じ: カード（520×683）、推移の線の hover（Oct 15、$266.90）、内訳の行の hover（行の背景、ほかの行が薄くなる、帯が太くなる）、Tab の枠
  - 直した: ▲ と ▼ が Geist に無く、幅の違う字で出ていた（system の字にした）。合計の字の間隔。色の透明度を 2 回掛けていた所
  - 残る違い: 行の ▲ が約 1.5px 左（字の間隔と、字の幅の切り上げ）
- Funnel Chart
  - 同じ: 棒・つなぎ・数の印、hover の tooltip（176.5, 217.8、159×105）、選んだ段のつなぎの濃さとほかの段の薄さ、Tab の枠
  - 直した: 2.9% の行の字を同じ baseline に並べた。見出しの字の間隔。幅を測ったあとに描き直さず、棒が出ないままのことがあった。tooltip の出始めの位置
- Interactive Area Chart
  - 同じ: カード（638×402）、hover の tooltip（285, 120）・点線・点・見出しの値と日付、Tab の枠
  - 直した: 値の字の間隔
- Live Line Chart
  - 同じ: hover の Paused の印・点線・点・tooltip の置き方（点の 66px 上）、Tab の枠。値は乱数なので、数は比べていません
  - 直した: 値の字の間隔。色の透明度を 2 回掛けていた所。tooltip の出始めの位置
  - 残る違い: 説明の文が約 8px 広い（字の間隔）
- Metric HUD
  - 同じ: カード（916×392）、グラフの hover（Indexed: 19.0 ms、点線、楕円の点）、カードの hover の背景と枠の色（明るい表示 #f1f1f2・#d4d4d8、暗い表示 #18181a・#343438）、Tab の枠
  - 直した: 数・単位・差分の印を同じ baseline に並べた（差分の印の上の端が見本と同じ 130.5 になった）
  - 残る違い: 右の注記が 6px 広い（字の間隔）
- Stat Card
  - 同じ: 4 枚のカード（高さ 161）、hover の点・点線・その日の値と日付、Tab の枠
  - 直した: sparkline の塗りが、カードの丸い角の外に出ていた。数の字の間隔。色の透明度を 2 回掛けていた所
  - 残る違い: 線の先の点と波紋は、角で切っていない。暗い表示の大きな数が見本より太く見える（「全体に残る違い」の字の描き方）
- Traffic Card
  - 同じ: hover の列の枠と tooltip（147, 134）、Week に替えたあとの形、数の動き、Tab の枠
  - 直した: 数の字の間隔と、数と visits の baseline。tooltip の `ring-1`
- Wallet Balance
  - 同じ: カード（幅 312.9、左 43.5）、文の位置（1px 以内）、目の印、隠したあとの形、Tab の枠（ボタン 66、青い線の外の径 75。見本は 65.9 と 73.9）
  - 直した: カードの左上の角に灰色の四角が出ていた。字の間隔を `chart::spaced` にそろえた
  - 残る違い: WISE と PayPal の字が斜体にならない

### 全体に残る違い

- ページ全体の字の間隔: easyui.site の `index.css` は body に `letter-spacing: var(--tracking-body)`（-0.011em。16px で -0.176px）を付け、字の間隔を持たないすべての文がその値を受け継ぎます。部品の class には無いので、写していません。長い文ほど gallery が広くなります（55 字で約 8px）。canvas も受け継ぐので、Candlestick の価格の軸の幅だけは、この分を引いて出しています
- 字の幅の切り上げ: GPUI は文の要素の幅を整数の px に切り上げます（`gpui-0.2.2/src/elements/text.rs:419`）。並んだ文の位置が、1 つあたり 1px 未満ずれます
- 字の描き方: easyui.site は暗い表示で `-webkit-font-smoothing: antialiased` を使い、明るい字が細く描かれます。gallery の字は太く見えます。太さの指定（600 など）は同じです
- 斜体: assets に Geist の斜体が無いので、`italic` の字はまっすぐです
- 丸い角で切る所: GPUI の `overflow_hidden` は四角で切ります。Stat Card と Wallet Balance では、描くものの側を角に合わせました
- 動きの途中: `EGPUI_SCRIPT` で押したあと、最初に描くまで数十 ms 遅れることがあり、Wallet Balance の spring（0.15 秒で 81% まで進む）の途中の形は、時刻どおりには写せませんでした。1 回に 2 枚以上写すと、2 枚目からは写す処理の分だけ遅れます。途中の形は 1 回に 1 枚だけ写して比べました

## 共通の部分をまとめたあとの比較

4 つの群の関数を共通の部分にまとめたあと（`feat/easyui-all` の 63deb53 と、TrackedText の `wrap()`・`truncate()` を足した 0d02144）の build で、12 の部品をもう一度 easyui.site の見本と比べました。5 か所を直しました。

### 比べ方

- 見本: Preview の枠（`sm:min-h-[440px]` の div）を幅 980px にして画面の左上に置きました。gallery の枠も幅 980 なので、見本の座標に (220, 65) を足すと gallery の窓の座標になります。2 倍の画像は、Chrome の拡大で 490px 以下の範囲ずつ写しました
- この Mac の Chrome は `prefers-reduced-motion: reduce` が真なので、見本の動きは、新しいタブの `matchMedia` を差し替えて、reduce を偽にしてから測りました。動く要素の `getBoundingClientRect()` を、押してから `requestAnimationFrame` のたびに記録しました
- gallery: `EGPUI_SCRIPT` で押して、待つ時間を変えて 1 回に 1 枚写しました。ほかの群の build で load average が 44〜59 のときは、押してから最初に描くまで 45〜140ms 遅れました。そこで途中の形は、写した時刻で比べずに、同じ画像の中の 2 つの値（Bar Chart の棒と切り替えの背景、Wallet Balance の 3 枚のカード）が、見本の同じ時刻の値と合うかで比べました
- 比べた状態: 暗い表示と明るい表示の既定の形（12 の部品）、Tab の枠（12 の部品）、切り替えたあとの形（Bar Chart の Stacked、Donut Chart の Gauge、Activity Heatmap の By hour、Traffic Card の Week、Earnings と Interactive Area Chart の 7D、Metric HUD の 7d、Candlestick Chart の 1M、Wallet Balance の目のボタン）、動きの途中（Bar Chart・Donut Chart・Wallet Balance）
- 落ちないこと: 12 のページで、部品を押してから Tab・Enter・Space・Escape を送り、どれも終了コード 0 で、ログに panic はありませんでした

### 部品ごと

- Activity Heatmap
  - 同じ: 明・暗の既定の形、By hour の形、Tab の枠（Calendar）
- Bar Chart
  - 同じ: 明・暗の既定の形、Tab の枠（Grouped）、Stacked の形（Jan の Web の棒 173.0〜208.0。見本は 172.9、幅 35.4）
  - 同じ: 動きの途中。見本の棒は 100ms で 41.7%、200ms で 84%、300ms で 96.3% 進み、gallery の `chart_spring()`（0.5 秒、bounce 0）と、押してから最初の描画までの約 20ms を足すと合います。切り替えの背景（0.3 秒、bounce 0.15）は、見本が 64ms で 49.7%、147ms で 96.6% です。gallery の 4 枚の画像で、背景の進み（43%・90%・90%・94%）と棒の進み（21%・61%・61%・67%）は、どれも同じ時刻（47ms・105〜110ms・120〜125ms）の値でした。背景を動かす処理が `layout::animate_bounds` に変わったあとも、棒と同じ時刻で動いています
  - 残る違い: 切り替えのボタンが 1〜4px 広い（body の字の間隔）
- Candlestick Chart
  - 同じ: 足・価格の軸（幅 56）・価格の線・ラベル（2px 以内）、明るい表示の Grid と Volume のボタン、1M の形、Tab の枠（Auto）
  - 直した: gallery の見出し（`tracking-[0.16em]`）と題（`tracking-[-0.01em]`）に字の間隔を付けた。symbol（`truncate` と `tracking-[-0.01em]`）を `TrackedText::truncate()` で描いた。NVDA の字は見本と同じ 105〜139 で、NASDAQ の印の左の端は 146.0 から 145.0 になった（見本は 144.5）
  - 残る違い: OHLC の行が約 14px 広く、右上のボタンが 6〜8px 左にある（body の字の間隔）
- Donut Chart
  - 同じ: 明・暗の既定の形、Gauge の形、Tab の枠（Donut）
  - 同じ: 動きの途中。Gauge を押すと、Compute の弧の左の端が、見本では 50ms で 15%、100ms で 46%、200ms で 87%、300ms で 97% 進みます。gallery の 4 枚の画像（20%・48〜61%・75〜88%）は、見本の 60〜200ms の形で、押してから描くまでの遅れの分だけ進んでいます。見本の弧の端は path の線の中心、gallery は塗った画素なので、どちらの形も線の太さの半分（8px）ずれて測れます
- Earnings
  - 同じ: 明・暗の既定の形、7D の形、Tab の枠（7D）。カードの下の端は、gallery の窓の高さ（800）で切れて写ります
- Funnel Chart
  - 同じ: 明・暗の既定の形、Tab の枠（図の箱）
- Interactive Area Chart
  - 同じ: 明・暗の既定の形、7D の形、Tab の枠（7D）
- Live Line Chart
  - 同じ: 明・暗の既定の形、Tab の枠（Live）。値は乱数なので、数は比べていません
- Metric HUD
  - 同じ: 明・暗の既定の形、7d の形、Tab の枠（1h）
  - 直した: 期間の切り替えに、選んだ期間の背景が描かれていた。元の背景（`absolute inset-0 bg-surface border border-border -z-10`）は、`-z-10` で、切り替えの不透明な背景の下に描かれるので、easyui.site では見えません。背景を描かずに、選んだ期間の文の色だけを変えるようにした（Earnings・Interactive Area Chart・Traffic Card も `-z-10` の背景を使いますが、これらは easyui.site で見えるので、そのままです）
- Stat Card
  - 同じ: 明・暗の既定の形、Tab の枠（Revenue のカード）
  - 直した: Churn の線の先の点と波紋が、カードの丸い角の外に出ていた。角の曲線で切った多角形で描くようにした（`chart::circle_in_rounded_box`）。見本と同じく、角の外の点は見えなくなった
- Traffic Card
  - 同じ: 明・暗の既定の形、Week の形、Tab の枠（Day）
  - 直した: 題（`truncate` と `tracking-[-0.01em]`）を `TrackedText::truncate()` で描いた。字の位置が 1 字あたり 0.14px ずつ左に寄り、字の右の端は見本の字の箱（320〜360.7）の内の 360 のまま
- Wallet Balance
  - 同じ: 明・暗の既定の形、Tab の枠（目のボタン）、隠したあとの形（3 枚のカードの上の端 145.0・186.5・226.5。見本は 144.2・185.4・226.6 で、既定の形の差 1.2・1.0・0.2 を足すと 1px 以内）
  - 同じ: 動きの途中。gallery の 3 枚の画像で、3 枚のカードの動いた量は、どれも見本の同じ時刻（約 130ms・約 148ms・約 195ms）の値でした。カードごとの遅れ（stagger）と spring が見本と合っています
  - 直した: Total Balance（`<p>` の `tracking-[0.01em]`）を `TrackedText::wrap()` で描いた。字の幅が 107.5 から 109.5 になった（見本の字の箱は 110.8）

### 全体に残る違い

- body の字の間隔（-0.011em）は、`docs/porting/merge.md` で統合する側が付けないと決めたので、写していません。前の比較と同じく、長い文ほど gallery が広くなります
- 暗い表示の字の描き方（`-webkit-font-smoothing: antialiased`）と、Geist の斜体が無いこと（Wallet Balance の WISE と PayPal）は、前の比較と同じです
- 前の比較で残っていた Stat Card の線の先の点は、この回で直しました

## 群で共通の部分（`src/chart.rs`）

`src/lib/chart-primitives.tsx` と `src/lib/dashboard-chart-utils.ts` を写したものと、`canvas` に描くための部分（曲線を点に分ける、文字・円・破線を描く）です。公開しているのは `ChartCard`・`SegmentedControl`・`Dot`・`CHART_COLORS`・`chart_color`・`chart_spring`・数の書式（`format_number`・`full_format`・`compact_format`・`usd`・`currency`・`pct_text`・`js_round`・`to_fixed`・`nice_step`）・日付（`days_from_civil`・`civil_from_days`）・流れる線の部分（`TimestampedPoint`・`value_at`・`visible_extent`）です。

- EasyUI との違い
  - 吹き出しの `backdrop-blur` は省き、同じ半透明の色だけにしました
  - `useDismissOutside`（外を触ると選択を消す）は、図の外でマウスを押したときにしました
  - 大きさは、いつも `sm:` 以上のもの（窓の幅が 640px より広いとき）です
  - `ring-1` は、要素の上に重ねた 1px の枠で描きます（`chart::ring`）。GPUI の影は要素の下も塗るので、広げた影では地の無い印まで塗られます
  - 字の間隔は `chart::spaced` で描きます。text system で 1 文字ずつ形を作り、その幅に間隔を足して並べます
  - 大きさの違う字を同じ baseline に並べる所は、字の大きさと行の高さから出した上の余白で並べます（`chart::baseline_margins`）

## 自分で決めたこと

| 決めたこと | 理由 |
|---|---|
| `sm:` 以上の大きさを使う | gallery の窓は 640px より広く、easyui.site で見る大きさと同じになるため |
| 幅を測る部品は、測れた 2 フレーム目から描く | GPUI では描く前に幅が分からないため。1 フレーム目に仮の幅で描くと、形が跳ねる |
| `aria-*`・`role`・読み上げ用の表を省く | GPUI 0.2.2 にアクセシビリティの木がないため |
| `locale` の props を入れない | 数と日付の書式を `en-US` の分だけ写したため。ほかの書き方を写すには ICU に当たるものが要る |
| 大きな数とロゴの字の間隔は `chart::spaced` で写す。0.15px ほどの小さな間隔は省く（共通の部分をまとめたあとは `text::TrackedText` で描き、折り返す文と `truncate` の文にも付けた） | GPUI 0.2.2 に文字の間隔が無いため。1 文字ずつの div では GPUI が幅を整数の px に切り上げて数 px 長くなるので、text system で測った幅で並べる Element にした |
| Wallet Balance の gallery は幅 400px | 見本の `max-w-[360px]` は、easyui.site では部品の `max-w-[400px]` に負けて効いていない（幅 400px を測った） |
| `chart::PillStyle` に `pill_radius` を足す | Metric HUD は、動く背景の角丸（`rounded-md`）がボタンの並びの角丸（`rounded-lg`）と違うため |
| Metric HUD の期間の切り替えに、選んだ期間の背景を描かない | 元の背景は `-z-10` で、切り替えの不透明な背景の下に描かれ、easyui.site では見えないため。見本の見た目に合わせた |
| Candlestick の価格の軸の幅は lightweight-charts の `optimalWidth` の式で出し、easyui.site の canvas が受け継ぐページの字の間隔の分（1 文字 0.352px）を引く | easyui.site で、軸の canvas の幅 56 と、図の canvas の context で測った「$100.00」の幅 36.30（ページの外の canvas では 38.76）を確かめた |

## 共通の部分（`motion` など）への要望

共通の部分は直していません。直すとよいと思うところです。

- `chart::follow`（動く目標を spring で追う値。最初の目標と、`None` のあとの目標へは跳ぶ）は、ほかの群でも使えそうです。`motion` に移すとよいと思います
- `motion::animate` は、transition が変わると動きを最初からやり直します。framer-motion は今の位置と速さを保って新しい transition に替えます。Bar Chart の出だしの tween から spring への切り替えで、これに合わせる処理を入れています
- `focus::outline` は crate の中だけで使えるので、gallery の Candlestick のページでは同じ枠を描く関数をページの中に書きました。gallery やアプリの部品から使えるよう、公開するとよいと思います
- Chrome は、フォーカスのある要素でキーを押すと、クリックで来たフォーカスでも `:focus-visible` にします。群 charts では図のキーの処理から `focus::focus_from_key` を呼んで写しましたが、窓の一番外の要素の key の capture で同じことをすれば、すべての部品で揃います
- `focus::is_focus_visible` は、Tab で来た要素をそのままマウスで押しても真のままです（`KeyboardFocus` はマウスの押下で消えません）。Chrome は、マウスで押すと `:focus-visible` を外すはずですが、easyui.site では測っていません。窓の一番外の要素の mouse down の capture で `KeyboardFocus` を消すと、browser に近づきます
- `chart::spaced`（字の間隔）と `chart::baseline_margins`（大きさの違う字を同じ baseline に並べる上の余白）は、ほかの群でも要ります。共通の部分に移すとよいと思います（統合で `text::TrackedText` と `text::baseline` になりました）
- ページ全体の字の間隔（`--tracking-body`、-0.011em）を写すかどうかを、統合する側で決めてほしいです。写すなら、字の間隔を持たないすべての文に付ける仕組みが要ります
- assets に Geist の斜体が無いので、`italic` の字がまっすぐになります（Wallet Balance のロゴ）
- その frame で `window.use_keyed_state` で作った state の `notify` は、view を描き直さないことがありました。群 charts では、幅を測ったら `window.request_animation_frame()` も呼んでいます（`chart::probe`）。同じ形で state を作る部品で起きうるので、`motion` などの共通の部分でも見てほしいです
- GPUI 0.2.2 の `PathBuilder` は線の端の形（lyon の `LineCap`）を指定できません。丸い端は `chart::stroke_line` で円を足して描いています。gpui を上げるか、`icon` で同じことが要るときの参考に書いておきます
