# 群 showcase の報告

群 showcase の 14 個の部品を、GPUI 0.2.2 で作り直しました。部品ごとに 1 つの commit があります（ブランチ `feat/showcase`）。

- `AGENTS.md`「確かめる」の 4 つのコマンドが通ります。
- 各部品の gallery のページを 5 秒動かし、落ちないことと、ログに panic が無いことを確かめました。
- 既定の表示で通らない状態（開いた行、印刷の途中、hover、押している間など）は、初めの状態を一時的に書き換えてもう一度動かし、確かめたあとで元に戻しました。
- gallery のページの中身は、easyui.site の見本ではなく `src/components/docs/detail/demos/items/<slug>.demo.tsx` に合わせました（統合する側のセッションの指示）。selection-basket だけは、`docs/detail/demos/selection-basket.demo.tsx` に合わせています。

## 部品ごとの型と、EasyUI との違い

### Airport Matrix Clock（`airport-matrix-clock`）

型: `AirportMatrixClock`・`AirportMatrixCity`・`AirportMatrixCountry`・`AirportMatrixFormat`

- ドットの文字は幅 20px（高さ 28px）、文字の間は 2px にしました。EasyUI の `clamp(10px, 3.4vw, 20px)` と `clamp(0.5px, 0.2vw, 2px)` の最大の値です。GPUI には画面の幅を基にした長さ（`vw`）がありません。
- 時刻は、都市のある 7 つの時間帯の規則をコードに書いて計算します。EasyUI は、ブラウザーの `Intl.DateTimeFormat` に聞いています。インド・UAE・日本は夏時間がありません。米国は 2007 年からの規則、英国は 1996 年からの規則で切り替えます。
- 国と都市を選ぶところは、ボタンを押すと下に一覧が開く形にしました。EasyUI はブラウザーの `<select>` を使っています。キーボードでは選べません。
- `tracking-[0.18em]`・`tracking-[0.12em]`（文字の間隔）は、ラベルの文字を 1 文字ずつ離して置いて出しました。
- `prefers-reduced-motion` は読みません。aria のラベルも付けません。

### Animated Number Morph（`animated-number`）

型: `AnimatedNumber`

- 数字の列の幅は、その書体の `0` の幅（JetBrains Mono で 0.6em）にしました。EasyUI は `w-[0.58em]` です。GPUI には `em` の長さがありません。
- `tracking-tight` は出していません。
- `aria-label` は付けません。

### Batch Gesture Tray（`batch-gesture-tray`）

型: `BatchGestureTray`・`BatchItem`・`BatchAction`・`BatchActionColor`

- framer-motion の `whileHover`・`whileTap` の拡大・縮小は、項目とボタンの箱の幅と高さを、中心を保ったまま変えて出しました。中の文字の大きさは変わりません。トレイが出るときの `scale: 0.96` も、中心を保って幅を狭めます。
- Escape で選択を外すのは、部品にキーボードのフォーカスがある間だけです。フォーカスは項目をクリックしたときに移ります。EasyUI はウィンドウ全体のキーを聞いています。Tab で項目に移って Enter や Space で切り替えることはできません。
- トレイは一覧の下に置きました。EasyUI は、スクロールしたページの下端に `sticky` で付けています。GPUI には `sticky` がありません。`backdrop-blur-xl` は、95% の不透明度の背景にしました。
- 操作の処理は、`Ok` か `Err` で終わる `gpui::Task` で受けます。EasyUI は `Promise` を待っています。

### Density Lens（`density-lens`）

型: `DensityLens`・`LensPosition`・`LensShape`

- 中身は、要素を作る関数で受けます。レンズの中の拡大した写しのために、もう一度呼びます。EasyUI は同じ children を 2 回描いています。
- 写しは、ウィンドウの rem の大きさを `zoom_scale` 倍にして描くことで拡大しました。rem で決めた大きさ（`p_4`・`text_xs` など）は大きくなり、px で決めた大きさ（枠線、`px(…)`）は変わりません。CSS の `scale()` は、すべてを拡大します。写しは、中身を拡大した幅で並べます。
- レンズの丸い縁は、写しを高さ 2px の帯に分け、帯ごとにその高さでのレンズの幅に切って出しました。GPUI は長方形にしか切れません。
- 出るときと消えるときの `scale: 0.8` は、中心を保って箱を縮め、中身も rem を同じだけ小さくして描きます。
- `backdrop-blur-sm` は、90% の不透明度の背景にしました。

### Dependency Trace（`dependency-trace`）

型: `DependencyTrace`・`TraceNode`・`TraceNodeType`・`TraceConnection`

- 図は `canvas` に、EasyUI の `<svg viewBox>` と同じ 400 × 280 の単位で描きます。`preserveAspectRatio="xMidYMid meet"` と同じく、収まる大きさにして中央に置きます。
- 破線の 1 本は、端が四角で、EasyUI の端の丸い 4 単位の線より 1 単位長くしました。見た目はほぼ同じです。GPUI の path には線の端の形の指定がありません。
- ラベルの太さは medium から bold に一度に変わります。framer-motion は `fontWeight` を間の太さを通して動かします。
- 状態の帯の `backdrop-blur` は、90% の不透明度の背景にしました。

### Depth Corridor（`depth-corridor`）

型: `DepthCorridor`・`DepthLayer`

- 3D の場面は、計算で投影しました。カードの `z`（と `perspective`）と `scale` で、中央からのずれと大きさを `perspective / (perspective - z)` 倍に縮め、rem の大きさも同じだけ小さくして描きます。rem で決めたものは、角丸や影も含めてすべて縮みます。1px の枠線は太さが変わりません。
- `rotateY` は出していません。GPUI では、奥行きの方向に回したカードを描けません。カードはポインターに合わせて動きます。
- 奥のカードの `filter: blur()` は出していません。不透明度だけで暗くなります。
- 操作の帯の `backdrop-blur-md` は、90% の不透明度の背景にしました。

### Expandable Data Row（`expandable-data-row`）

型: `ExpandableDataRow`・`DataRowItem`・`DataRowUser`・`DataRowStatus`・`DataRowMetadata`・`DataRowActivity`

- 広い表示と狭い表示は、ウィンドウの幅（768px、Tailwind の `md`）で切り替えます。EasyUI の `md:` が画面の幅で切り替えるのと同じです。
- 行の詳細は、測った高さまで開きます。framer-motion は `height: auto` まで動かします。
- ラベルの `tracking-wider` は、文字を 1 文字ずつ離して置いて出しました。
- 利用者の `avatar` と `role` は受け取りますが、EasyUI と同じく描きません。

### Not Found（`not-found`）

型: `NotFound`・`NotFoundIllustration`・`NotFoundSuggestion`

- 絵は canvas に描きます。色が 3 つ以上のグラデーションは、形を細い帯に分け、帯ごとにその位置でのグラデーションの色で塗りました。
- ガラスには `backdrop-filter` がありません。EasyUI が `backdrop-filter` の無いブラウザーに出す、不透明のグラデーションにしました。hover でぼかしが弱くなるところも無くなります。
- 「404」と X の影は、その形を少しずつ 4 回大きくして薄く重ねて描きました。周りの光のぼかした radial グラデーションと、ガラスの下の光は、ぼかした box shadow にしました。
- 線の角の丸い継ぎ目は、角を落とした継ぎ目の上に円を置いて出しました。
- 見出しのグラデーションは、文字を横の細い帯に分け、帯ごとにその位置でのグラデーションの色で描きました。
- 見出しの上のラベルの文字の間隔は、文字を 1 文字ずつ離して置いて出しました。見出しの `tracking-[-0.03em]` は出していません。
- ブラウザーが無いので、次のように変えました。
  - path は、ブラウザーの場所から読みません。
  - 「Go back」のボタンは、`on_back`・`on_secondary_action`・`secondary_action_label` のどれかがあるときだけ出ます。
  - リンクは、`LinkComponent` の代わりに `on_navigate` を呼びます。`on_navigate` が無ければ、`http(s)` のリンクをブラウザーで開きます。
  - `include_document_metadata` は、ウィンドウのタイトルを変えます。
- `headingLevel`・`LinkComponent`・`className`・`prefers-reduced-motion` は受けません。
- EasyUI では X の層が絵の全体を覆っているので、ガラスの `whileHover` の持ち上がりは起きません。ここでも作っていません。

### Payment Receipt Printer（`payment-receipt-printer`）

型: `PaymentReceiptPrinter`・`ReceiptItem`・`ReceiptAmount`・`ReceiptStatus`・`PaperTheme`

- GPUI には `z-index` が無いので、プリンターは、紙の出口の上に重ねて置いて、紙より上に描きます。
- プリンターの 3 色のグラデーションは、最初と最後の色の 2 色で描きました。違いは最大で 1 段階の濃さです。上端の光る線と、出口の中の線は、それぞれ 2 つのグラデーションにしました。どちらも、端に向かって薄くなります。
- 出口の内側の影は、上端に沿った暗いグラデーションにしました。
- 店名とバーコードの数字の文字の間隔は、文字を 1 文字ずつ離して置いて出しました。`tracking-tight` は出していません。
- `date` は文字で受けます。`Date` の書式は呼ぶ側が決めます。`className`・`printerClassName`・`receiptClassName`・`prefers-reduced-motion` は受けません。
- EasyUI と同じく、印刷のあと LED は、点滅が止まった明るさから一番明るいところまでを繰り返します（framer-motion は戻りの動きを繰り返します）。項目の `tag` も描きません。

### Pricing（`pricing`）

型: `Pricing`・`PricingTier`・`PricingFeature`・`PricingColumns`

- Pro のボタンの光（中央まで濃くなって、また薄くなる）は、2 つのグラデーションにしました。hover で横切る光の帯は、ボタンの長方形で切れます。角丸では切れません。
- 明るい表示の Pro のボタンは `#1A1A1A`、hover で `#2A2A2D` にしました。EasyUI のコメントに書かれた色です。class のとおり `bg-surface` にすると、白い面に白い文字が乗ります。
- ボタンの拡大・縮小は、幅と高さを変えて出しました。文字の大きさは変わりません。
- 見出しの上のラベルの文字の間隔は、文字を 1 文字ずつ離して置いて出しました。値段と見出しの負の間隔は出していません。
- フォーカスの枠・`className`・`prefers-reduced-motion` は受けません。EasyUI と同じく、機能の `description` は描きません。

### Pull to Refresh（`pull-to-refresh`）

型: `PullToRefresh`・`PullState`・`PullStatus`、見本の中身の `FinancialStatsCard`・`FinancialDataPoint`・`FinancialAction`

- 引っ張るのはマウスです。中身の上でボタンを押すと引き始めます。カードのタブ・グラフ・ボタンを押したときは引き始めません。children で渡した中身は、どこを押しても引き始めます。`R` のキーでも更新します（フォーカスがあるとき）。
- framer-motion は、値を追いかけるばねで中身を動かし、その値は手を離すとばねで戻ります。ここでも 2 つのばねを持ちます。手を離したときの戻りは、止まった状態から始まります。
- カードの値の切り替えは、2px のぼかしを付けずに重ねて入れ替えます。グラフの光（`feGaussianBlur`）は、下に薄く太い線を重ねて出しました。表示の丸い札には `backdrop-blur` がありません。
- カードのラベルの文字の間隔は、文字を 1 文字ずつ離して置いて出しました。タブの `tracking-wide` と値の負の間隔は出していません。
- カードのグラフは、EasyUI が引き伸ばすのと同じく、箱の幅 × 116px で描きます。円と線の形は保ちます。
- 読み上げ用のボタン・`className`・`prefers-reduced-motion` は受けません。

### Recovery Ledger（`recovery-ledger`）

型: `RecoveryLedger`・`LedgerEntry`・`LedgerDetails`・`LedgerVariant`

- 項目の詳細は、測った高さまで開きます。framer-motion は `height: auto` まで動かします。
- `timestamp` は文字で受けます。`Date` の書式は呼ぶ側が決めます。EasyUI が描かない `details.metadata` と、`className` は受けません。

### Selection Basket（`selection-basket`）

型: `SelectionBasket`・`SelectionAction`・`SelectionActionVariant`・`SelectionBasketMode`

- `Fixed` は、GPUI に `position: fixed` が無いので、`anchored` でツールバーをウィンドウの上に重ねて置きます。
- ツールバーの拡大・縮小は、rem の大きさを変えて出しました。余白と文字は rem で決めてあるので、一緒に大きさが変わります。アイコンも同じ割合で変えます。
- 操作の `icon` は `IconName` で受け、ボタンの文字の色で描きます（`currentColor` と同じ）。
- ツールバーに `backdrop-blur` はありません。操作の並びは横にスクロールせず、はみ出したところは切れます。リンクの下線に `underline-offset` はありません。`className` とフォーカスの枠は受けません。

### Wallet Card（`wallet-card`）

型: `WalletCard`

- 青い面の radial と linear のグラデーション、ポインターを追う光、斜めの光は、canvas で色を計算して描きます。高さ 2px の行に分け、行を幅 12px に分け、それぞれを両端の色の間のグラデーションで塗ります。面の角丸は、カードの黒で角を上から塗って出しました。
- 面の内側の光と影は、上端と下端の 1px の線にしました。トグルのつまみの radial グラデーションは、左上からの linear グラデーションにしました。トグルとボタンの内側の影は出していません。
- 面の下の青緑の光は描いていません。EasyUI では面の不透明なグラデーションの下にあり、見えません。
- ボタンの hover の `brightness-110` は、色を 10% 明るくして出しました。文字の間隔は出していません。`className`・フォーカスの枠・`prefers-reduced-motion` は受けません。
- EasyUI と同じく、光は、カードの中でのポインターの位置を面の角から測った位置に描きます。そのため、光はポインターの 84px 下に出ます。

## AGENTS.md で決まっていなかったところと、選んだこと

- **群の共通の部分**: `src/showcase.rs` を作り、`mod showcase;`（非公開）にしました。群の部品だけが使う関数を置いています。
  - `tailwind_transition`: Tailwind の `transition` の既定（cubic-bezier(0.4, 0, 0.2, 1)）
  - `pointer`・`Pointer`: hover と押している間の状態
  - `scale_box`・`RemScaled`: 拡大・縮小
  - `tracked_mono`・`tracked_text`: 文字の間隔
  - `duration_spring`: framer-motion の duration と bounce で決めるばね
  - `gradient_at`: 色が 3 つ以上のグラデーションの色の計算
  - `pulse_opacity`: Tailwind の `animate-pulse`

  理由: 2 つ以上の部品で同じ計算が要ったためです。共通の部分（`motion` など）は変えてはいけないので、群の中に置きました。
- **Batch Gesture Tray のフォーカス**: Escape を受けるための `FocusHandle` を、`window.use_keyed_state` の状態の中に持ちました。理由: 部品が `RenderOnce` のままで、キーを受けられるからです。`AGENTS.md` は、フォーカスの要る部品を `Entity` にするよう書いていますが、この部品は文字入力が無く、Escape だけを受けるので、`RenderOnce` のままにしました。
- **Airport Matrix Clock の時間帯**: 7 つの時間帯の規則をコードに書きました。理由: 依存のクレートを足すと `Cargo.lock` が変わり、`--locked` のコマンドが通らなくなるからです。
- **Density Lens の中身**: 要素を作る関数で受けます。理由: GPUI の要素は 1 回しか描けないので、拡大した写しのためにもう一度作る必要があります。
- **Not Found の gallery**: `.path("/components/not-found")` を渡しました。理由: easyui.site の見本は、ブラウザーの場所（そのページの path）を出しています。見本と同じく `include_document_metadata(false)` にしました。
- **Pricing の明るい表示の Pro のボタン**: 上の「EasyUI との違い」に書いたとおり、EasyUI のコメントの色にしました。
- **Pull to Refresh の操作**: タッチの代わりにマウスでドラッグします。手を離したときの速さが 0.35 px/ms を超えたときも、更新を始めます（EasyUI の速さの判定と同じ値）。
- **EasyUI の動きを、そのまま写したところ**: Payment Receipt Printer の LED の繰り返しと、Wallet Card の光の位置は、EasyUI でもそう動くので、直さずに写しました。

## 共通の部分への要望

統合する側で、次のものを共通の部分に入れるか、検討をお願いします。今は `src/showcase.rs` にあります。

- `motion` に、Tailwind の `transition` の既定（150ms、cubic-bezier(0.4, 0, 0.2, 1)）を表す値。群 showcase のほぼすべての部品が、hover の色の切り替えに使っています。
- `motion` に、framer-motion の duration と bounce で決めるばね（`duration_spring`）と、transition を書かないときの既定（`x`・`y` はばね 500/25、`scale` はばね 550/30、そのほかは 0.3 秒の `[0.25, 0.1, 0.35, 1]`）。
- hover と押している間の状態を、部品の id から作った key で持つ関数（`pointer`）。`whileHover`・`whileTap` を写すたびに要ります。
- 色が 3 つ以上のグラデーションの色の計算（`gradient_at`）。`gpui::linear_gradient` は 2 色までなので、canvas で描くときに要ります。
- 文字の間隔（letter-spacing）を出す要素（`tracked_text`）。文字を 1 文字ずつ離して置きます。
