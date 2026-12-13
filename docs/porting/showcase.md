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

- 数字の列の幅は、その書体の `0` の幅（JetBrains Mono で 0.6em）にしました。EasyUI は `w-[0.58em]` です。GPUI には `em` の長さがありません。
- `tracking-tight` は出していません。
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
- `className`・`prefers-reduced-motion` は受けません。EasyUI と同じく、機能の `description` は描きません。

### Pull to Refresh（`pull-to-refresh`）

型: `PullToRefresh`・`PullState`・`PullStatus`、見本の中身の `FinancialStatsCard`・`FinancialDataPoint`・`FinancialAction`

- 引っ張るのはマウスです。中身の上でボタンを押すと引き始めます。カードのタブ・グラフ・ボタンを押したときは引き始めません。children で渡した中身では、押すとフォーカスを取る要素（ボタンなど）の上で押したときに引き始めません。EasyUI は `button` の中で押したときに引き始めません。
- framer-motion は、値を追いかけるばねで中身を動かし、その値は手を離すとばねで戻ります。ここでも 2 つのばねを持ちます。手を離したときの戻りは、止まった状態から始まります。
- カードの値の切り替えは、2px のぼかしを付けずに重ねて入れ替えます。グラフの光（`feGaussianBlur`）は、下に薄く太い線を重ねて出しました。表示の丸い札には `backdrop-blur` がありません。
- カードのラベルの文字の間隔は、文字を 1 文字ずつ離して置いて出しました。タブの `tracking-wide` と値の負の間隔は出していません。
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
- ツールバーに `backdrop-blur` はありません。操作の並びは横にスクロールせず、はみ出したところは切れます。両端のボタンのフォーカスの枠も切れます。リンクの下線に `underline-offset` はありません。`className` は受けません。

### Wallet Card（`wallet-card`）

型: `WalletCard`

- 青い面の radial と linear のグラデーション、ポインターを追う光、斜めの光は、canvas で色を計算して描きます。高さ 2px の行に分け、行を幅 12px に分け、それぞれを両端の色の間のグラデーションで塗ります。面の角丸は、カードの黒で角を上から塗って出しました。
- 面の内側の光と影は、上端と下端の 1px の線にしました。トグルのつまみの radial グラデーションは、左上からの linear グラデーションにしました。トグルとボタンの内側の影は出していません。
- 面の下の青緑の光は描いていません。EasyUI では面の不透明なグラデーションの下にあり、見えません。
- ボタンの hover の `brightness-110` は、色を 10% 明るくして出しました。文字の間隔は出していません。`className`・`prefers-reduced-motion` は受けません。
- EasyUI と同じく、光は、カードの中でのポインターの位置を面の角から測った位置に描きます。そのため、光はポインターの 84px 下に出ます。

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
- **gallery のページの枠**: Selection Basket と Animated Number のページのボタンの枠は、ページの中で div を描いて出しました。理由: `focus::outline`・`focus_visible` は `pub(crate)` で、examples から呼べないからです。
- **Airport Matrix Clock の時間帯**: 7 つの時間帯の規則をコードに書きました。理由: 依存のクレートを足すと `Cargo.lock` が変わり、`--locked` のコマンドが通らなくなるからです。
- **Density Lens の中身**: 要素を作る関数で受けます。理由: GPUI の要素は 1 回しか描けないので、拡大した写しのためにもう一度作る必要があります。
- **Not Found の gallery**: `.path("/components/not-found")` を渡しました。理由: easyui.site の見本は、ブラウザーの場所（そのページの path）を出しています。見本と同じく `include_document_metadata(false)` にしました。
- **Pricing の明るい表示の Pro のボタン**: 上の「EasyUI との違い」に書いたとおり、EasyUI のコメントの色にしました。
- **Pull to Refresh の操作**: タッチの代わりにマウスでドラッグします。手を離したときの速さが 0.35 px/ms を超えたときも、更新を始めます（EasyUI の速さの判定と同じ値）。
- **EasyUI の動きを、そのまま写したところ**: Payment Receipt Printer の LED の繰り返しと、Wallet Card の光の位置は、EasyUI でもそう動くので、直さずに写しました。

## 共通の部分への要望

統合する側で、次のものを共通の部分に入れるか、検討をお願いします。今は `src/showcase.rs` にあります。

- `focus::outline`・`focus_visible`・`focus_ring` を `pub` にすること。gallery のページのボタン（Selection Basket の Select all、Animated Number の 5 つのボタン）が、同じ枠を自分で描いています。
- `motion::Easing` に、Tailwind の `ease-out`（cubic-bezier(0, 0, 0.2, 1)）。今の `Easing::EASE_OUT` は CSS の `ease-out`（0, 0, 0.58, 1）で、Pricing は自分で定数を持っています。
- hover と押している間の状態を、部品の id から作った key で持つ関数（`pointer`）。`whileHover`・`whileTap` を写すたびに要ります。
- 色が 3 つ以上のグラデーションの色の計算（`gradient_at`）。`gpui::linear_gradient` は 2 色までなので、canvas で描くときに要ります。
- 文字の間隔（letter-spacing）を出す要素（`tracked_text`）。文字を 1 文字ずつ離して置きます。
