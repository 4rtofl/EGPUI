# 群 showcase の報告

群 showcase の 14 個の部品を、GPUI 0.2.2 で作り直しました。部品ごとに 1 つの commit があります（ブランチ `feat/showcase`）。

- `AGENTS.md`「確かめる」の 4 つのコマンドが通ります。
- 各部品の gallery のページを 5 秒動かし、落ちないことと、ログに panic が無いことを確かめました。
- 既定の表示で通らない状態（開いた行、印刷の途中、hover、押している間など）は、初めの状態を一時的に書き換えてもう一度動かし、確かめたあとで元に戻しました。
- gallery のページの中身は、easyui.site の見本ではなく `src/components/docs/detail/demos/items/<slug>.demo.tsx` に合わせました（統合する側のセッションの指示）。selection-basket だけは、`docs/detail/demos/selection-basket.demo.tsx` に合わせています。

2 回目の作業で、`feat/easyui-all`（b75e527）を取り込み、Tab で止まる要素・フォーカスの枠・キーの操作を EasyUI に合わせました。共通の部分の `motion` に入った値の写しも、群の中から消しました。部品ごとに直したことは「キーボードとフォーカス」の節にあります。

## キーボードとフォーカス

Tab で止まる要素は、元の DOM の順に並べました。枠は、元の class のとおりに描きます。書いていない枠は、ページの `:focus-visible` の枠（2px の `indicator_active`、2px 外）です。

| 部品 | Tab で止まる要素（順に） | 枠とキー |
|---|---|---|
| Airport Matrix Clock | 各行の × → 国 → 都市 → Add | × は行が 1 つのとき、Add は足せないとき、Tab で止まりません。国と都市は `<select>` のキーで操作します（「EasyUI との違い」） |
| Animated Number | なし | gallery のページの 5 つのボタンを、Tab で止まるようにしました |
| Batch Gesture Tray | 各項目 → Select all → トレイの操作 → 閉じる | 項目は Enter と Space で選択を切り替えます（元の `onKeyDown`）。項目と操作の枠は `focus-visible:ring-2` です。Escape は、どこにフォーカスがあっても選択を外します（元の `window` の `keydown`） |
| Density Lens | なし | |
| Dependency Trace | なし | |
| Depth Corridor | 箱 → 各カード → 前へ → 各点 → 次へ | 箱の枠は、Tab で来たとき `ring-2` の `indicator_active`、押して来たとき白の 20% です。矢印のキーでカードを移ります（元の `onKeyDown`） |
| Expandable Data Row | 各行の見出し → 開いた行の操作 | 見出しは `.focus-ring`（1px の `accent_ring`、1px 外）。左右の枠は、表の `overflow-hidden` で切れます（EasyUI と同じ） |
| Not Found | ホーム → 戻る → 各候補 | 開いたときに見出しにフォーカスを移します（元の `headingRef.current?.focus()`）。見出しは Tab で止まりません（`tabIndex={-1}`） |
| Payment Receipt Printer | Replay Print → Copy Order | `.focus-ring`。Replay Print は、印刷の間 Tab で止まりません |
| Pricing | 各カードのボタン | ボタンは `focus-visible:ring-2 ring-offset-2`、カードは `focus-within:ring-2 ring-offset-2` を 0.3 秒で出します |
| Pull to Refresh | 箱 → カードのタブ → Deposit → Transfer → 読み上げ用のボタン | 箱は `disabled` のとき Tab で止まりません。`R` で更新します。タブは `.focus-ring` |
| Recovery Ledger | 各項目の Revert → 開くボタン | 開くボタンは `.focus-ring`。どれかを戻している間は、Revert が Tab で止まりません |
| Selection Basket | Select all → 各操作 → 消す | 操作と消すボタンは `.focus-ring` |
| Wallet Card | 支払いのボタン | `focus-visible:outline-2 outline-white outline-offset-3`。押せない間は Tab で止まりません |

ボタンの Enter と Space は、GPUI がキーを離したときに `on_click` を呼びます。

## 部品ごとの型と、EasyUI との違い

### Airport Matrix Clock（`airport-matrix-clock`）

型: `AirportMatrixClock`・`AirportMatrixCity`・`AirportMatrixCountry`・`AirportMatrixFormat`

- ドットの文字は幅 20px（高さ 28px）、文字の間は 2px にしました。EasyUI の `clamp(10px, 3.4vw, 20px)` と `clamp(0.5px, 0.2vw, 2px)` の最大の値です。GPUI には画面の幅を基にした長さ（`vw`）がありません。
- 時刻は、都市のある 7 つの時間帯の規則をコードに書いて計算します。EasyUI は、ブラウザーの `Intl.DateTimeFormat` に聞いています。インド・UAE・日本は夏時間がありません。米国は 2007 年からの規則、英国は 1996 年からの規則で切り替えます。
- 国と都市を選ぶところは、ボタンを押すと下に一覧が開く形にしました。EasyUI はブラウザーの `<select>` を使っています。キーは、Windows の Chrome の閉じた `<select>` と、開いた一覧に合わせました。
  - 閉じているとき: 上と下のキーで前と後ろの選択肢を選びます。Enter・Space・Alt+下で一覧を開きます。
  - 開いているとき: 上・下・Home・End で印を動かし、Enter と Space で選びます。Escape と Tab で閉じます。
  - 文字のキーで選択肢に飛ぶことはできません。
- 国と都市の枠の色は、フォーカスがあっても変えません。EasyUI には `accent-blue` の色が無く、`focus-visible:border-accent-blue` は easyui.site で色を付けていません。
- `tracking-[0.18em]`・`tracking-[0.12em]`（文字の間隔）は、ラベルの文字を 1 文字ずつ離して置いて出しました。
- `prefers-reduced-motion` は読みません。aria のラベルも付けません。

### Animated Number Morph（`animated-number`）

型: `AnimatedNumber`

- 数字の列の幅と高さ（`w-[0.58em]`・`h-[1.15em]`）は、数を描く文字の大きさから計算しました。GPUI には `em` の長さがありません。
- `tracking-tight` は `text::TrackedText` で、字ごとに間隔を空けて描きました。
- `aria-label` は付けません。

### Batch Gesture Tray（`batch-gesture-tray`）

型: `BatchGestureTray`・`BatchItem`・`BatchAction`・`BatchActionColor`

- framer-motion の `whileHover`・`whileTap` の拡大・縮小は、項目とボタンの箱の幅と高さを、中心を保ったまま変えて出しました。中の文字の大きさは変わりません。トレイが出るときの `scale: 0.96` も、中心を保って幅を狭めます。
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
- 見出しの上のラベルの文字の間隔は、文字を 1 文字ずつ離して置いて出しました。見出しの `tracking-[-0.03em]` は、縦のグラデーションで塗るので、字ごとに間隔を空けて描き、行も部品の中で折っています（`text::TrackedText` は 1 色で塗るため）。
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
- 店名とバーコードの数字の文字の間隔は、文字を 1 文字ずつ離して置いて出しました。プリンター名と店名の下の文の `tracking-tight` は `text::TrackedText` で描きました。
- `date` は文字で受けます。`Date` の書式は呼ぶ側が決めます。`className`・`printerClassName`・`receiptClassName`・`prefers-reduced-motion` は受けません。
- EasyUI と同じく、印刷のあと LED は、点滅が止まった明るさから一番明るいところまでを繰り返します（framer-motion は戻りの動きを繰り返します）。項目の `tag` も描きません。

### Pricing（`pricing`）

型: `Pricing`・`PricingTier`・`PricingFeature`・`PricingColumns`

- Pro のボタンの光（中央まで濃くなって、また薄くなる）は、2 つのグラデーションにしました。hover で横切る光の帯は、ボタンの長方形で切れます。角丸では切れません。
- 明るい表示の Pro のボタンは `#1A1A1A`、hover で `#2A2A2D` にしました。EasyUI のコメントに書かれた色です。class のとおり `bg-surface` にすると、白い面に白い文字が乗ります。
- ボタンの拡大・縮小は、幅と高さを変えて出しました。文字の大きさは変わりません。
- 見出しの上のラベルの文字の間隔は、文字を 1 文字ずつ離して置いて出しました。値段と見出しの `tracking-[-0.035em]` も `text::TrackedText` で描き、見出しは `wrap()` で折り返します。見出しの箱は、見本と同じ block の箱です。
- `className`・`prefers-reduced-motion` は受けません。EasyUI と同じく、機能の `description` は描きません。

### Pull to Refresh（`pull-to-refresh`）

型: `PullToRefresh`・`PullState`・`PullStatus`、見本の中身の `FinancialStatsCard`・`FinancialDataPoint`・`FinancialAction`

- 引っ張るのはマウスです。中身の上でボタンを押すと引き始めます。カードのタブ・グラフ・ボタンを押したときは引き始めません。children で渡した中身では、押すとフォーカスを取る要素（ボタンなど）の上で押したときに引き始めません。EasyUI は `button` の中で押したときに引き始めません。
- framer-motion は、値を追いかけるばねで中身を動かし、その値は手を離すとばねで戻ります。ここでも 2 つのばねを持ちます。手を離したときの戻りは、止まった状態から始まります。
- カードの値の切り替えは、2px のぼかしを付けずに重ねて入れ替えます。グラフの光（`feGaussianBlur`）は、下に薄く太い線を重ねて出しました。表示の丸い札には `backdrop-blur` がありません。
- カードのラベルの文字の間隔は、文字を 1 文字ずつ離して置いて出しました。タブの `tracking-wide`、値と変化と引いたときの文の負の間隔も、`text::TrackedText` で描きました。
- カードのグラフは、EasyUI が引き伸ばすのと同じく、箱の幅 × 116px で描きます。円と線の形は保ちます。
- 読み上げ用のボタン（`sr-only`）は、中身の後ろに置いた見えない要素にしました。Tab で止まり、Enter と Space で更新します。GPUI には読み上げのための仕組み（accessibility tree）が無いので、ボタンの文は読まれません。
- `className`・`prefers-reduced-motion` は受けません。

### Recovery Ledger（`recovery-ledger`）

型: `RecoveryLedger`・`LedgerEntry`・`LedgerDetails`・`LedgerVariant`

- 項目の詳細は、測った高さまで開きます。framer-motion は `height: auto` まで動かします。
- `timestamp` は文字で受けます。`Date` の書式は呼ぶ側が決めます。EasyUI が描かない `details.metadata` と、`className` は受けません。

### Selection Basket（`selection-basket`）

型: `SelectionBasket`・`SelectionAction`・`SelectionActionVariant`・`SelectionBasketMode`

- `Fixed` は、GPUI に `position: fixed` が無いので、`anchored` でツールバーをウィンドウの上に重ねて置きます。
- ツールバーの拡大・縮小は、rem の大きさを変えて出しました。余白と文字は rem で決めてあるので、一緒に大きさが変わります。アイコンも同じ割合で変えます。
- 操作の `icon` は `IconName` で受け、ボタンの文字の色で描きます（`currentColor` と同じ）。
- ツールバーに `backdrop-blur` はありません。操作の並びは、はみ出す間は見本と同じく横にスクロールし、下に easyui.site のスクロールバー（`scrollbar::Scrollbar`）を出します。Tab でフォーカスした操作の所までは、スクロールしません。両端のボタンのフォーカスの枠は切れます。リンクの下線に `underline-offset` はありません。`className` は受けません。

### Wallet Card（`wallet-card`）

型: `WalletCard`

- 青い面の radial と linear のグラデーション、ポインターを追う光、斜めの光は、canvas で色を計算して描きます。高さ 2px の行に分け、行を幅 12px に分け、それぞれを両端の色の間のグラデーションで塗ります。面の角丸は、カードの黒で角を上から塗って出しました。
- 面の内側の光と影は、上端と下端の 1px の線にしました。トグルのつまみの radial グラデーションは、左上からの linear グラデーションにしました。トグルとボタンの内側の影は出していません。
- 面の下の青緑の光は描いていません。EasyUI では面の不透明なグラデーションの下にあり、見えません。
- ボタンの hover の `brightness-110` は、色を 10% 明るくして出しました。文字の間隔は `text::TrackedText` で描きました。`className`・`prefers-reduced-motion` は受けません。
- EasyUI と同じく、光は、カードの中でのポインターの位置を面の角から測った位置に描きます。そのため、光はポインターの 84px 下に出ます。

## 見本との見た目の比較

3 回目の作業で、14 個の部品を easyui.site の見本と並べて比べ、違う所を直しました。見本を正にして、gallery を同じ形にしています。

- 比べ方: gallery の窓を `EGPUI_SHOT` で写し、画素の色と位置を読みました。見本は Chrome で開き、`getBoundingClientRect()`・`getComputedStyle()` で大きさと色を測り、拡大した画面を写して文字の段の上下を読みました。暗い色と明るい色の両方で比べています。
- 状態（開いた行、hover、選んだ項目、次のカード）は、初めの状態を一時的に書き換えて写し、写したあとで元に戻しました（commit していません）。
- 見本は、この Mac の「視差効果を減らす」の設定のままだと動きを止めた形で出るので、`matchMedia` を書き換えた窓で開きました。見本の `dark` の class は、14 個とも `<html>` にだけあり、明るい色でも見本は明るい色で出ます。

### 全体に残る違い

- **字の間隔**: easyui.site の body は `letter-spacing: -0.011em` です。GPUI には letter-spacing が無いので、文は見本より少し広く、折り返す位置が 1 語ずれる所があります（Density Lens の段落、Expandable Data Row の Recent Activity）。字ごとに離して描いた所（`tracking-*` の付いた小さな文字と、Not Found の見出し）だけは、見本と同じ間隔です。
- **欄の幅**: 見本の欄は 840px、gallery のページの欄は 916px です。`w_full` の部品（Pricing のカードなど）は、gallery の方が広くなります。
- **easyui.site の CSS が足す字体**: easyui.site は `p` と `h1`〜`h6` を Geist にし、`h*` の色を `text-primary` にします。`font-mono` の中の `p` も Geist で出るので、Payment Receipt Printer の紙の文は、見本に合わせて Geist にしました。
- **CSS で見えなくなるもの**: 見本の CSS のために見えなくなっている所は、元の意図のとおりに見せました。Payment Receipt Printer の店名（暗い色では、白い紙の上に `text-primary` で出ます）、Pricing の明るい色の Pro のボタン（白地に白い字）、Pull to Refresh の選んだ期間の丸い地（`-z-10` がカードの地の後ろに回ります）の 3 つです。字体の違いは見本に合わせています。
- **半透明の地とぼかしのある影**: GPUI は影を要素の下にも塗るので、半透明の地は影の色の分だけ暗くなります。Selection Basket の操作の並び（地 95%・影 0 20 50 黒 60%）、Batch Gesture Tray のトレイ（地 95%・影 0 20 50 黒 40%）、Density Lens の拡大鏡（地 90%・影 0 8 32 黒 60%）、Depth Corridor の奥のカード（地 90%・`shadow-md`）が当たります。

### 部品ごとの結果

#### Airport Matrix Clock

- 同じだったこと: 箱 575×287、見出しの行 40px、下の欄 79.5px（ラベル 13.5px・選ぶ欄 33px）、点の大きさ（半径 0.34・升 20×28）、色（暗い色 #202020・明るい色 #F5F5F5）。
- 直したこと: 行が 49px（見本 55.5px）でした。見本の点の文字は `inline-flex` で、CSS の行の基準線に乗ります。その下に、地の字（Geist 16px・行の高さ 1.5）の下がり分 6.5px が付きます。時刻と都市の列の下に 6.5px を足し、行を 55.5・55.5・54.5px にしました。
- 残る違い: なし。

#### Animated Number Morph

- 同じだったこと: カードの幅、数字の行 55.2px、下の行の位置、ボタンの高さ 30px、色。
- 直したこと（gallery のページ）: カードが 177.5px（見本 173.2px）でした。見本の「LIVE PRODUCTION ARR」は `span` なので、カードの 16px の字の 24px の行に乗ります。inline の要素なので、`space-y-3` の下の余白も付きません。その行を 24px にし、数字の下にだけ 12px を空けました。下のカードの「Simulate Ticker」は、親の `text-xs` の行の高さの比 4/3 を受け継ぐので、その行に 4/3 を指定しました（下のカード 95.5px、見本 95.3px）。
- 残る違い: 数字の欄は 0.6em（見本は `w-[0.58em]`）で、`tracking-tight` もありません。そのため $12,450 が 7px 広くなります。理由: GPUI に em の長さと letter-spacing が無いからです。「LIVE PRODUCTION ARR」は見本より 1.5px 上に出ます。CSS では 11px の字が 16px の字の基準線に乗りますが、GPUI は行の中央に置くからです。

#### Batch Gesture Tray

- 同じだったこと: 項目 512×60.5px と間 6px、2 つ選んだ形（暗い色・明るい色）の項目の地・枠・ring、トレイ 512×48px、ボタン、選んだ数の表示。
- 直したこと: 選んだ項目の `ring-1`・Tab で来たときの `ring-2` と、トレイのボタンの `ring-2` を、spread の影から枠の外の線（`focus::outline_with_border`）に換えました。影で描くと、要素の下も塗るからです。
- 残る違い: トレイの半透明の地（「全体に残る違い」）。

#### Density Lens

- 同じだったこと: カード 576×196 の位置・色・影、見出しの行、拡大鏡（140px の円、#4A4A4A の ring、影 0 8 32 黒 60%、位置）、明るい色。
- 直したこと（gallery のページ）: 3 つの node の箱が 16px に潰れ、カードが 161px（見本 196px）でした。taffy 0.9 は、grid の項目が overflow を隠す（`truncate`）と、行の高さを 0 にします。`truncate` を項目の中の文の div に移し、カード 195px、node 165×33px にしました。拡大鏡の `ring-1` は、枠の外の線に換えました。
- 残る違い: 段落の折り返す位置（字の間隔）。拡大鏡のすりガラス（`backdrop-filter`）は、半透明の地で描きます（前からの違い）。

#### Dependency Trace

- 同じだったこと: 箱 576×320、点の段（中心 58・160・262px）、下の欄（Hover node to trace dependencies）542×29px、hover した点と線の色・太さ、薄くなる点と線。元の色は theme に関係なく固定で、明るい色でも同じです。
- 直したこと: なし。
- 残る違い: なし。

#### Depth Corridor

- 同じだったこと: 箱 576×384、前のカード 320×110.5（上から 137px）、奥の 3 枚の位置・大きさ・opacity、下の欄（前へ・点・次へ）150×38px、点、明るい色、2 枚目に進んだあとの形。
- 直したこと: カードの説明と状態の行を中央に寄せました。見本のカードは `<button>` なので、ブラウザーの既定で文が中央に寄ります。カードの focus の枠を、カードの枠の外に出しました。
- 残る違い: 奥のカードの `filter: blur` と `rotateY` は描きません（前からの違い）。箱の `ring-2` は spread の影のままです。箱は overflow を隠し、地は不透明なので、外の 2px だけが見えるからです。

#### Expandable Data Row

- 同じだったこと: 表 672×530、見出しの行 41.5px、欄の位置（Status 290・Revenue 398・Date Added 505px）、開いた行の 3 列の位置と幅、操作のボタン 127px、行の位置、状態の表示（Active・Pending・Paused）の色、明るい色（行の間の #1F1F1F の線も見本どおり）。
- 直したこと: 見出しの「Details」が 2 行（Detai / ls）に折れていました。見本は欄（37.8px）より広い語を折らずに欄の左から書き、右にはみ出します。GPUI は語の途中でも折るので、折らずに左から書くようにしました。操作のボタンの focus の枠を、枠の外に出しました。
- 残る違い: Recent Activity の文の折り返す位置（字の間隔）。

#### Not Found

- 同じだったこと: 絵 460×360、「ERROR 404」・見出し・説明・path・ボタンの間隔、明るい色。
- 直したこと: 絵の canvas が 852×0 の大きさで並び、絵が大きくずれていました。taffy は、`max_w` の箱の中の `size_full` を、`max_w` で狭める前の幅で並べます。canvas を `absolute` の `inset_0` にし、列（`max_w` 576px の flex）を block の div で包みました。見出しは `-0.03em` の字の間隔で字ごとに描き、見本と同じ 1 行（559.5px）に収めました。gallery のページに `on_back` を渡し、「Go back」を出しました（見本は、ブラウザーに戻れる履歴があるので出ます）。`filter: blur` の 2 か所を `gaussian_shadow` にしました。Go back と候補のカードの focus の枠を、枠の外に出しました。
- 残る違い: ガラスの `backdrop-filter` のぼかし（前からの違い）。

#### Payment Receipt Printer

- 同じだったこと: 「Payment Complete」の欄 57px・プリンター 79px・間 12px、色、枠、ボタン、明るい色。
- 直したこと: 紙の文（店名の下の文・品の説明・お礼・AUTH の行）を Geist にし、店名を Geist の太字にしました（easyui.site の `p`・`h3` の字体）。ボタンの focus の枠を、枠の外に出しました。
- 残る違い: 品の説明は斜体になりません。assets に Geist の斜体の書体が無いからです（Chrome は字を傾けて斜体を作ります）。

#### Pricing

- 同じだったこと: カードの高さ 489px、中の余白 41px、区切りの線、文字の大きさ・太さ・色、ボタンの位置、明るい色。
- 直したこと: カードの `focus-within` の枠を、カードの枠の外に出しました。
- 残る違い: カードの幅（404px と 432px）。欄の幅の違いです。明るい色の Pro のボタンの字は、元のコメントの #1A1A1A のままです（「全体に残る違い」）。

#### Pull to Refresh

- 同じだったこと: カード 360×332.5、各段の位置（値・変化・グラフ・期間・数値。差は 0.5px 以内）、色、明るい色。
- 直したこと: なし。選んだ期間の丸い地を見せる判断を、部品の doc に書きました。
- 残る違い: 選んだ期間の丸い地（「全体に残る違い」）。値の negative tracking が無いので、$43,128 が 6px 広くなります。

#### Recovery Ledger

- 同じだったこと: 箱 512×370、見出しの行 46px、項目の位置（87・191・292px）と高さ、開いた項目 145.5px とコードの箱 34px、色（暗い色・明るい色）。
- 直したこと: Revert の focus の枠を、枠の外に出しました。
- 残る違い: なし。

#### Selection Basket

- 同じだったこと: 箱 576×340、行 42px の位置、色（暗い色・明るい色）、選んだ行の白い字、ボタン。
- 直したこと: 操作と消すボタンの focus の枠を、枠の外に出しました。
- 残る違い: 操作の並びは 52px、見本は 58px です。見本は、はみ出した並びに Chrome がスクロールバーを出し、その分だけ高くなります。GPUI はスクロールバーの場所を取りません。

#### Wallet Card

- 同じだったこと: 箱 448×279、青い面（上から 84px、高さ 190px）、面の右の光の色、Use Wallet のボタン、文字、明るい色（カードは常に暗い色）。
- 直したこと: なし。
- 残る違い: $4,566.00 の字の間隔。

## 共通の部分をまとめたあとの比較

`feat/easyui-all` の 9f1bd08・f46b701 までを取り込んだ build で、14 個をもう一度 easyui.site の見本と比べました。

### 比べ方

- 止まった形は、前と同じく `EGPUI_SHOT` で暗い色と明るい色を写し、墨（字や線の画素）の幅と位置を、見本の拡大した画面と比べました。新しい shot.rs の画像には title bar が入りません。
- 動きの途中は、`EGPUI_SCRIPT` の `at` で押した時刻から決まった時刻に写し、各画像の値を見本の時刻に読み替えました。写った形は押してから約 70ms 後のものですが、この遅れは起動ごとに 0〜100ms ばらつきます（load average 11〜16）。そこで、何回か写して、時刻の進み方が見本と同じかを見ました。50ms より細かい差は決められません。
- 窓を開いてすぐの入りの動き（Pricing・Not Found）は、runtime_shaders の build では最初のフレームが遅く、写せる頃には動き終わっています。この 2 つは、元のコードの値と gallery のコードの値を比べました。
- 見本の CSS の transition と animation は、この Mac の「視差効果を減らす」で 0.01ms になります（`src/styles/index.css` 88 行目の `@media (prefers-reduced-motion: reduce)`）。framer-motion は前と同じく `matchMedia` を書き換えた窓で、CSS は自分の tab の中だけ CSSOM からその規則を消して測りました。

### 全体のこと

- **字の間隔**: 部品の `tracking-*` は、1 行の文も折り返す文も「…」で切る文も、共通の `text::TrackedText` で描きました。easyui.site の body・`p`・`h*` の間隔（-0.011em など）は、統合のセッションの決めたとおり描いていません。そのため、`tracking-*` の無い文は見本より 1〜5px 広いままです（Depth Corridor の説明は 3px、Payment Receipt Printer の TOTAL: は 1px）。
- **ease の無い keyframes**: framer-motion は、transition に `ease` の無い keyframes を ease-out（0, 0, 0.58, 1）で動かします。scale は区切りごとに、opacity は 1 周に 1 回掛けます。Dependency Trace の輪を見本で 1 フレームごとに測り、この形がずれ 0.0005 以内で合いました。前の作業では ease-in-out にしていました。
- **`TrackedText::wrap()` を `flex_col().items_center()` の箱で使うとき**: 0d02144 では、見出しが折り返さずに箱をはみ出しました（136ce8f では 1 行目が 598px で、見本の 659.5px より狭く折れました）。Pricing の見出しは、見本と同じ block の箱に入れて折り返させました。f46b701（eca0984）のあとも同じ所で折れます。

### 部品ごとの結果

#### Airport Matrix Clock

- 同じだったこと: 箱 576×287、文字と点、Add を押した次のフレームで行が出て箱が 343px になること（見本 342.5px、高さの動き無し）。
- 直したこと: なし。
- 残る違い: なし。

#### Animated Number Morph

- 同じだったこと: +$1,000 で桁の列が動く速さ（50ms で 0.50〜0.59、250ms で 0.94〜0.96。見本の約 120・320ms の値）。
- 直したこと: 数字の列を文字の大きさの 0.58em にし、`tracking-tight` を描きました。数字の墨の幅が 191px になりました（見本 191.5px、前は 198px）。字ごとの位置の差は 1.5px 以内です。
- 残る違い: なし。

#### Batch Gesture Tray

- 同じだったこと: 項目とトレイの形、トレイが出る動き（0・50・100・150ms の位置と濃さが、見本の約 75・125・175・225ms の値）。
- 直したこと: 題の `truncate tracking-tight` を `TrackedText::truncate()` で描きました。4 つの題の墨の幅が、見本と 0.5px 以内になりました（前は 6〜7px 広かった）。
- 残る違い: トレイの半透明の地（前の比較と同じ）。

#### Density Lens

- 同じだったこと: 形（前の画像との差は「STATUS: HEALTHY」の字の縁の画素だけ）、レンズの幅 140px、ばね（450・28・0.2）で幅と opacity が同じに進むこと。
- 直したこと: なし。
- 残る違い: 前の比較と同じです。

#### Dependency Trace

- 同じだったこと: 形（前の画像との差 0）。
- 直したこと: 選んだ点の輪の大きさと濃さを、ease-out にしました（上の「ease の無い keyframes」）。
- 残る違い: なし。

#### Depth Corridor

- 同じだったこと: 行の間（0.5px 以内）、「次へ」のカードの動き（`springSmooth`。起動ごとのばらつき ±40ms の中で合う）。
- 直したこと: 題の `tracking-tight` を描きました。題の墨の幅が見本と同じ 134.5px になりました。
- 残る違い: 説明と緑の行が 3〜5px 広い（body の間隔を描かないため）。

#### Expandable Data Row

- 同じだったこと: 形（前の画像との差 0）、2 行目を押したときの 2 行目と 3 行目の動き（0ms 18%・50ms 55%・250ms 90%。0〜250ms で見本の時刻も 239ms 進む）。
- 直したこと: なし。
- 残る違い: なし。

#### Not Found

- 同じだったこと: 文の段の間（ラベルから見出し 33px、見出しから説明 63.5px、説明から path 47.5px。見本 33・63・48px）、「×」の 8° の傾き、入りの動きの値（0.6s・ease [0.23, 1, 0.32, 1]・遅れ 0.15〜0.58s）。
- 直したこと: なし。前の画像から、絵が 2.5px、文が 0.5px 上に動きました（共通の部分の変更による）。
- 残る違い: なし。

#### Payment Receipt Printer

- 同じだったこと: 合計の行とバーコードの位置（0.5px 以内）、バーコード 200px、紙の進み方（450〜1300ms で、ease [0.16, 1, 0.3, 1] の 2.4s の曲線と同じ速さ）、明るい表示で POS-8000 が黒いプリンターの上で見えないこと（見本も rgb(10,10,10)）。
- 直したこと: プリンター名と店名の下の文の `tracking-tight` を描きました（墨の幅 49px・109px が見本と同じ）。LED の点滅を ease-out にしました。
- 残る違い: 紙が押してから動き出す時刻は、起動ごとのばらつき（押してから 300ms で、紙が 31〜64% 出ている）が大きく、見本と 100ms より細かく比べられませんでした。450〜1300ms の画像は、写る遅れを 150〜170ms とすると見本の曲線に乗ります（ほかの部品は約 70ms）。待ち時間 150ms・2.4s・ease は元のコードと同じなので、コードは変えていません。

#### Pricing

- 同じだったこと: 値段の墨の幅 84px、入りの動きの値（`springSmooth`、Pro は 0.05s 遅れ）。
- 直したこと: 値段と見出しの `tracking-[-0.035em]` を描きました。見出しの箱を、見本と同じ block の箱にしました。一時的に長い見出しを渡して写すと、1 行目 658.5px・2 行目 341px で、見本（659.5px・342.4px）と同じ所で折れました。gallery の見本には見出しがありません。
- 残る違い: なし。

#### Pull to Refresh

- 同じだったこと: 引いて離したあと 48px で止まり、1100ms と 380ms の待ちのあと、ばね（260・28・0.85）で戻ること（1800ms で 3px、見本 2007ms で 0px）。離した直後の戻り（80ms 64.5px・160ms 53px）も、写る遅れを足すと見本とそろいます。
- 直したこと: 値・変化・範囲のタブ・引いたときの文の `tracking-*` を描きました。値の墨の幅が、見本と同じ 177.5px になりました。
- 残る違い: なし。

#### Recovery Ledger

- 同じだったこと: 形、v3 を開いたとき v2 が 57px 下がること（見本 57.2px）と、その速さ（起動ごとのばらつきの中で合う）。
- 直したこと: なし。
- 残る違い: なし。

#### Selection Basket

- 同じだったこと: 外枠 340px、操作の並びが出る動き（0・50・100・150ms の画像が、見本の約 73・130・180ms の値）、明るい表示で選んだ行の名前が白いこと（見本も rgb(255,255,255)）。
- 直したこと: 操作の並びを `overflow-x-auto` と同じく横にスクロールさせ、はみ出す間は共通の `Scrollbar` を下に出しました。並びの高さが見本と同じ 58px、上端が外枠の上から 269px になりました。
- 残る違い: Tab でフォーカスした操作の所までスクロールしません。

#### Wallet Card

- 同じだったこと: 明るい表示の影（カードの下端から 2〜70px の濃さが 3 段階以内）、光の色（6 か所で 0〜6 段階以内）。前の画像との差は、共通の影の直しによるものです。
- 直したこと: ボタンの hover の 1px の浮き上がりと、押したときの 0.98 を、見本と同じく一度に変えました（Tailwind の `translate-*`・`scale-*` は CSS の `translate`・`scale` を使い、ボタンの `transition-[transform,filter,box-shadow]` に入らない）。明るさと影は 150ms のままです。文の `tracking-*` を描き、残高の墨の幅が見本と同じ 164px になりました。
- 残る違い: なし。

## AGENTS.md で決まっていなかったところと、選んだこと

- **群の共通の部分**: `src/showcase.rs` を作り、`mod showcase;`（非公開）にしました。群の部品だけが使う関数を置いています。
  - `tab_stop`: Tab で止まる要素の `FocusHandle` を、部品の id から作った key で持つ
  - `pointer`・`Pointer`: hover と押している間の状態
  - `scale_box`・`RemScaled`: 拡大・縮小
  - `tracked_mono`・`tracked_text`: 文字の間隔
  - `gradient_at`: 色が 3 つ以上のグラデーションの色の計算
  - `pulse_opacity`: Tailwind の `animate-pulse`

  理由: 2 つ以上の部品で同じ計算が要ったためです。共通の部分（`motion` など）は変えてはいけないので、群の中に置きました。
- **Batch Gesture Tray の Escape**: `cx.observe_keystrokes` で、部品のあるウィンドウのキーを聞きます。理由: EasyUI は `window` の `keydown` を聞いていて、フォーカスがどこにあっても選択を外します。聞く手続きの `Subscription` は `window.use_keyed_state` の状態に持つので、部品は `RenderOnce` のままです。
- **Tab で止まる要素の `FocusHandle`**: `window.use_keyed_state` に、部品の id から作った key で持ちます（`showcase::tab_stop`）。理由: 部品を `RenderOnce` のままにできるからです。文字入力の部品は群にありません。
- **Depth Corridor のカードの順**: カードは奥のものから描くので、GPUI の Tab の順（描いた順）では、元の DOM の順になりません。カードの前に、大きさの無い要素をカードの順に置き、それを Tab で止まる要素にしました。カードを押したときは、その要素にフォーカスを移します。理由: `tab_group` で順を変えると、group の中の要素が、ウィンドウの後ろのほかの要素より後ろに回るからです。
- **Pull to Refresh で引き始めないとき**: 押した要素がフォーカスを取ったとき（`window.default_prevented()`）は引き始めません。理由: EasyUI の `target.closest('button')` に近く、children で渡した中身のボタンでも同じに動くからです。
- **Not Found の見出しのフォーカス**: 開いたときに見出しにフォーカスを移しますが、枠は出しません。理由: easyui.site では、このページにはリンクを押して来るので、Chrome は `focus()` で移ったフォーカスに `:focus-visible` を付けません。`is_focus_visible` も、Tab で移ったときだけ真になります。
- **ring-offset の枠**: Tailwind の `ring-2 ring-offset-2 ring-offset-X` は、箱の外側に、2px の X の帯と、その外の 2px の色の帯を描きます。`focus::outline` を 2 つ重ねて描きました。
- **gallery のページの枠**: Selection Basket のページの Select all の枠は、ページの中で div を描いて出しました。理由: 作ったときは `focus::outline`・`focus_visible` が `pub(crate)` で、examples から呼べなかったからです。Animated Number のページは、3 回目の作業で `focus::outline_with_border` に換えました。
- **Airport Matrix Clock の時間帯**: 7 つの時間帯の規則をコードに書きました。理由: 依存のクレートを足すと `Cargo.lock` が変わり、`--locked` のコマンドが通らなくなるからです。
- **Density Lens の中身**: 要素を作る関数で受けます。理由: GPUI の要素は 1 回しか描けないので、拡大した写しのためにもう一度作る必要があります。
- **Not Found の gallery**: `.path("/components/not-found")` を渡しました。理由: easyui.site の見本は、ブラウザーの場所（そのページの path）を出しています。見本と同じく `include_document_metadata(false)` にしました。
- **Pricing の明るい表示の Pro のボタン**: 上の「EasyUI との違い」に書いたとおり、EasyUI のコメントの色にしました。
- **Pull to Refresh の操作**: タッチの代わりにマウスでドラッグします。手を離したときの速さが 0.35 px/ms を超えたときも、更新を始めます（EasyUI の速さの判定と同じ値）。
- **EasyUI の動きを、そのまま写したところ**: Payment Receipt Printer の LED の繰り返しと、Wallet Card の光の位置は、EasyUI でもそう動くので、直さずに写しました。

## 共通の部分への要望

統合する側で、次のものを共通の部分に入れるか、検討をお願いします。今は `src/showcase.rs` にあります。

- gallery の Selection Basket の Select all は、focus の枠を、ページの中で div を描いて出しています。`focus::focus_visible` が examples から呼べるようになったので、換えられます。
- `motion::Easing` に、Tailwind の `ease-out`（cubic-bezier(0, 0, 0.2, 1)）。今の `Easing::EASE_OUT` は CSS の `ease-out`（0, 0, 0.58, 1）で、Pricing は自分で定数を持っています。
- hover と押している間の状態を、部品の id から作った key で持つ関数（`pointer`）。`whileHover`・`whileTap` を写すたびに要ります。
- 色が 3 つ以上のグラデーションの色の計算（`gradient_at`）。`gpui::linear_gradient` は 2 色までなので、canvas で描くときに要ります。
- 文字の間隔（letter-spacing）を出す要素（`tracked_text`）。文字を 1 文字ずつ離して置きます。

3 回目の作業で、次の 3 つを統合のセッションに送り、共通の部分に入りました。

- `focus::outline_with_border`（6a2afd0）: 枠のある箱では、`focus::outline` が枠の幅だけ内側に描かれていました。taffy は absolute の子を枠の内側から置くからです。
- gallery の画像を sRGB で保存すること（5a905e3）: 画像が Display P3 の値のまま保存され、彩度の高い色が薄く写っていました（#00d492 が #60d197）。
- grid の項目の overflow（Density Lens）と、easyui.site の `p`・`h*` の字体のことを、ほかの群に送ってもらいました。
