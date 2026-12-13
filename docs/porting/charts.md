# 群 charts の報告

群 charts の 12 部品を、ブランチ `feat/charts` に作りました。部品ごとに 1 つずつ commit してあります（push はしていません）。

- 確かめたこと: `AGENTS.md` の「確かめる」の 4 つのコマンド（`cargo fmt --all`・`cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`・`cargo test --locked --features gpui/runtime_shaders`・`cargo build --example gallery --features gpui/runtime_shaders`）が通ること。12 個の gallery のページを `./target/debug/examples/gallery <slug>` で 1 つずつ開き、5 秒動き続けて、ログに panic が無いこと
- gallery のページの中身: 統合のセッションの依頼どおり、`src/components/docs/detail/demos/items/<slug>.demo.tsx` に合わせました
- 画面は撮れていません（このアカウントに画面を撮る権限がありません）。見た目は元のコードの値を写し、コードから読み取れないところ（Candlestick の軸のラベルの位置、Wallet Balance の幅）は easyui.site を Chrome で開いて測りました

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
  - 文字の間隔（`tracking-*`）は省きました
  - アイコン（reset・chart・alert・refresh）は `canvas` に描き、線の端は四角です（GPUI 0.2.2 は線の端の形を指定できません）。期間のボタンの内側の枠は、ボタンの上に重ねた枠線です
  - 期間のボタンの並びは横にスクロールしません
  - `aria-*`・`role`・説明の文・読み上げの知らせ・読み上げ用の表・`ariaLabel`・`className` は省きました
  - 見本のデータ（`SAMPLE_CANDLESTICK_DATA`）は、元のコードを Node で動かした値と 420 本すべて同じになることを確かめました

### Donut Chart（`donut-chart`）

- 型: `DonutChart`・`DonutChartVariant`・`DonutDatum`（`src/donut_chart.rs`）
- EasyUI との違い
  - SVG の弧は、同じ丸い端の線の輪郭を塗って `canvas` に描きます
  - 中央の値の `tracking-[-0.03em]` は省きました
  - `role="img"`・`ariaLabel`・凡例の `aria-pressed`・`className` は省きました
  - 幅が分かる 2 フレーム目から描きます（React は最初に描く前に測ります）
  - `prefers-reduced-motion` は読みません。`DonutChart::animated` で止めます

### Earnings（`earnings`）

- 型: `Earnings`・`EarningsPeriod`・`EarningsSource`・`EarningsPayout`。定数 `earnings::SOURCE_COLORS`、関数 `earnings::resample`（`src/earnings.rs`）
- EasyUI との違い
  - 推移の線は `canvas` に描きます。期間を変えたときの動き（framer-motion は SVG の `d` を spring で動かします）は、32 個の点をそれぞれ spring で動かします。`pathLength` の出だしは、線の先頭から長さの分だけ描きます
  - 内訳の帯の `scaleY` は中央を保って高さを変え、内訳の行の棒の `scaleX` は幅を変えます。丸い端の形が崩れないようにするためです
  - 合計の `tracking-[-0.04em]` は省きました
  - 大きさは `sm:` 以上のもの（`p-6`、44px の合計、32px の期間のボタン）です
  - `locale` はありません。金額は `en-US` の書き方で、通貨の記号も `en-US` のものです
  - 推移の線は 2 フレーム目から描きます（先に幅を測ります）
  - `aria-*`・`role`・live region・読み上げ用の表・`className` は省きました
  - `prefers-reduced-motion` は読みません。`Earnings::animated` で出だしを止めます

### Funnel Chart（`funnel-chart`）

- 型: `FunnelChart`・`FunnelStage`（`src/funnel_chart.rs`）
- EasyUI との違い
  - SVG の棒・つなぎ・ラベルは `canvas` に描きます。つなぎの形は 4 つの角をそれぞれ spring で動かします
  - 見出しの `tracking-[-0.03em]` は省きました
  - 読み上げ用の表・`role="img"`・`ariaLabel`・`className` は省きました
  - 幅が分かる 2 フレーム目から描きます
  - `prefers-reduced-motion` は読みません。`FunnelChart::animated` で止めます

### Interactive Area Chart（`interactive-area-chart`）

- 型: `InteractiveAreaChart`・`ChartPoint`。関数 `interactive_area_chart::make_series`・`interactive_area_chart::default_area_chart_data`（`src/interactive_area_chart.rs`）
- EasyUI との違い
  - SVG は `canvas` に描きます。左から右へ現れる動きは、同じ幅で切り取って描きます
  - 0.2 秒のうちに期間を 2 回変えると、最後の 2 つの軸だけを入れ替えます（`AnimatePresence` は 3 つ以上を同時に消せます）
  - 値の `tracking-tight` と期間のボタンの `active:scale-[0.97]` は省きました（文字の間隔と transform がありません）
  - `role="img"`・`aria-label`・`className` は省きました
  - `prefers-reduced-motion` は読みません

### Live Line Chart（`live-line-chart`）

- 型: `LiveLineChart`・`LivePush`（`src/live_line_chart.rs`）
- EasyUI との違い
  - EasyUI の `source(push)` は片付けの関数を返します。ここでは `LivePush` を受け取り、値を送る `Task` を返します。図が消えると `Task` が捨てられて止まります
  - 線は毎フレーム `canvas` に描きます（EasyUI も `requestAnimationFrame` で SVG に直接書きます）。窓が開いている間は描き続けます（`IntersectionObserver` やページの表示状態がありません）
  - 値が 2 つ届くまで、線の先の点を描きません（EasyUI は左上の角に置きます）
  - 値の `tracking-[-0.035em]` と一時停止のボタンの `active:scale-[0.97]` は省きました
  - `role="img"`・`ariaLabel`・`aria-pressed`・live region・`className` は省きました
  - `prefers-reduced-motion` は読みません

### Metric HUD（`metric-hud`）

- 型: `MetricHUD`・`MetricItem`・`MetricDelta`・`MetricTrend`・`MetricStatus`（`src/metric_hud.rs`）
- EasyUI との違い
  - 小さな推移の線は `canvas` に描きます。EasyUI は 400×120 の SVG を `preserveAspectRatio="none"` で枠に引き伸ばすので、線の太さと点も伸びます。そこで線の輪郭を 400×120 の中で作って同じように伸ばし、点は楕円にしました
  - `role="region"`・`aria-label`・`aria-pressed`・`title`・そのまま渡す HTML の属性（`...props`）・`className` は省きました

### Stat Card（`stat-card`）

- 型: `StatCard`・`StatGrid`・`GoodWhen`（`src/stat_card.rs`）
- EasyUI との違い
  - 小さな推移の線は `canvas` に描きます。`pathLength` の出だしは、線の先頭から長さの分だけ描きます
  - 数の `tracking-[-0.035em]` は省きました
  - `StatGrid` は幅を測り、`repeat(auto-fit, minmax(min(100%, 210px), 1fr))` と同じ列の数を選びます（GPUI の grid に `auto-fit` がありません）
  - `role="group"`・`aria-label`・live region・`className` は省きました
  - `prefers-reduced-motion` は読みません。`StatCard::animated` で止めます

### Traffic Card（`traffic-card`）

- 型: `TrafficCard`・`TrafficChannel`・`TrafficPoint`・`TrafficRange`。定数 `traffic_card::TRAFFIC_COLORS`（`src/traffic_card.rs`）
- EasyUI との違い
  - SVG の縦長の丸い棒は `canvas` に描きます。出だしの動き（下を中心に `scaleY` 0.9 から、と現れる動き）は、その期間を最初に出した時刻から計算します（React は期間ごとに列を作り直します）
  - 題の `tracking-[-0.01em]` と数の `tracking-[-0.04em]`、吹き出しの `backdrop-blur` は省きました
  - `aria-label`・live region・読み上げ用の表・`className` は省きました
  - 図の幅が分かる 2 フレーム目から描きます
  - `prefers-reduced-motion` は読みません。`TrafficCard::animated` で止めます

### Wallet Balance（`wallet-balance`）

- 型: `WalletBalance`・`WalletAccount`。関数 `wallet_balance::default_accounts`（`src/wallet_balance.rs`）
- EasyUI との違い
  - EasyUI は 340×400 の舞台を描き、`transform: scale` で幅に合わせます。GPUI 0.2.2 に transform が無いので、長さ（位置・大きさ・文字・角丸・影）をすべてその倍率で掛けます。隠したときのカードの `scale`（上の中央を中心に 0.89 倍）も、同じように長さを掛けます
  - カードのロゴは、描く倍率を受け取る関数です（`WalletAccount::logo`）。カードと一緒に縮むようにするためです。EasyUI ではロゴが必須ですが、ここではロゴの無いカードに口座の名前を出します（EasyUI は名前を `aria-label` にだけ使います）
  - 入れ物と目のアイコンは `canvas` に描きます。入れ物の `drop-shadow` は、同じ角の箱の影で代えました。縫い目の丸い端は、1px 長い四角い端にしました
  - 文字の間隔（`tracking-*`）は、1 文字ずつ右に余白を付けて描いて写しました。ラベルの `tracking-[0.01em]`（0.15px）は省きました
  - 値と伏せ字の入れ替えは不透明度だけを動かします（`filter: blur` がありません）
  - カードの `inset` の上の明るい線は、カードの角に合わせた 1px の上の枠線です
  - `role`・`aria-*`・live region・`className`・`style` は省きました
  - 目のボタンは、マウスで押している間に縮みます（`active:scale-[0.92]`）。Space を押し続けたときは縮みません
  - `locale` はありません。金額は `en-US` の書き方です
  - `prefers-reduced-motion` は読みません

## 群で共通の部分（`src/chart.rs`）

`src/lib/chart-primitives.tsx` と `src/lib/dashboard-chart-utils.ts` を写したものと、`canvas` に描くための部分（曲線を点に分ける、文字・円・破線を描く）です。公開しているのは `ChartCard`・`SegmentedControl`・`Dot`・`CHART_COLORS`・`chart_color`・`chart_spring`・数の書式（`format_number`・`full_format`・`compact_format`・`usd`・`currency`・`pct_text`・`js_round`・`to_fixed`・`nice_step`）・日付（`days_from_civil`・`civil_from_days`）・流れる線の部分（`TimestampedPoint`・`value_at`・`visible_extent`）です。

- EasyUI との違い
  - 吹き出しの `backdrop-blur` は省き、同じ半透明の色だけにしました
  - `useDismissOutside`（外を触ると選択を消す）は、図の外でマウスを押したときにしました
  - 大きさは、いつも `sm:` 以上のもの（窓の幅が 640px より広いとき）です

## 自分で決めたこと

| 決めたこと | 理由 |
|---|---|
| `sm:` 以上の大きさを使う | gallery の窓は 640px より広く、easyui.site で見る大きさと同じになるため |
| 幅を測る部品は、測れた 2 フレーム目から描く | GPUI では描く前に幅が分からないため。1 フレーム目に仮の幅で描くと、形が跳ねる |
| `aria-*`・`role`・読み上げ用の表を省く | GPUI 0.2.2 にアクセシビリティの木がないため |
| `locale` の props を入れない | 数と日付の書式を `en-US` の分だけ写したため。ほかの書き方を写すには ICU に当たるものが要る |
| 文字の間隔は省く。Wallet Balance だけは 1 文字ずつ描いて写す | GPUI 0.2.2 に文字の間隔が無いため。Wallet Balance は伏せ字の `tracking-[0.34em]`・合計の `0.1em`・ロゴの文字の `-0.045em` と間隔が大きく、省くと幅と形が変わるので写した |
| Wallet Balance の gallery は幅 400px | 見本の `max-w-[360px]` は、easyui.site では部品の `max-w-[400px]` に負けて効いていない（幅 400px を測った） |
| `chart::PillStyle` に `pill_radius` を足す | Metric HUD は、動く背景の角丸（`rounded-md`）がボタンの並びの角丸（`rounded-lg`）と違うため |
| Candlestick の軸の幅は「一番長いラベルの幅 + 25.5px」の切り上げ | lightweight-charts の計算を、easyui.site で測ったラベルの位置に合わせた |

## 共通の部分（`motion` など）への要望

共通の部分は直していません。直すとよいと思うところです。

- `chart::follow`（動く目標を spring で追う値。最初の目標と、`None` のあとの目標へは跳ぶ）は、ほかの群でも使えそうです。`motion` に移すとよいと思います
- `motion::animate` は、transition が変わると動きを最初からやり直します。framer-motion は今の位置と速さを保って新しい transition に替えます。Bar Chart の出だしの tween から spring への切り替えで、これに合わせる処理を入れています
- `focus::outline` は crate の中だけで使えるので、gallery の Candlestick のページでは同じ枠を描く関数をページの中に書きました。gallery やアプリの部品から使えるよう、公開するとよいと思います
- Chrome は、フォーカスのある要素でキーを押すと、クリックで来たフォーカスでも `:focus-visible` にします。群 charts では図のキーの処理から `focus::focus_from_key` を呼んで写しましたが、窓の一番外の要素の key の capture で同じことをすれば、すべての部品で揃います
- `focus::is_focus_visible` は、Tab で来た要素をそのままマウスで押しても真のままです（`KeyboardFocus` はマウスの押下で消えません）。Chrome は、マウスで押すと `:focus-visible` を外すはずですが、easyui.site では測っていません。窓の一番外の要素の mouse down の capture で `KeyboardFocus` を消すと、browser に近づきます
- GPUI 0.2.2 の `PathBuilder` は線の端の形（lyon の `LineCap`）を指定できません。丸い端は `chart::stroke_line` で円を足して描いています。gpui を上げるか、`icon` で同じことが要るときの参考に書いておきます
