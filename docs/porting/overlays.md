# 群 overlays の報告

群 overlays の 19 部品と、その土台の Dialog（EasyUI の `src/lib/AccessibleDialog.tsx`）を、ブランチ `feat/overlays` に部品ごとに commit しました。

- `AGENTS.md` の 4 つのコマンド（`cargo fmt --all`・`cargo clippy … -D warnings`・`cargo test …`・`cargo build --example gallery …`）は、最後の commit で通ります。
- 19 部品の gallery のページを、それぞれ `./target/debug/examples/gallery <slug>` で 5 秒動かし、落ちないことと、ログに panic が無いことを確かめました。開いた状態・状態の変わる途中など、gallery の最初の表示に出ない状態も、手元で一時的に書き換えて同じように動かしました（書き換えは commit していません）。
- 画面は撮れないので、見た目は確かめていません。値が読み取れないところは、easyui.site を Chrome で開いて測りました（Notification Stack の card の位置、DirectionalTooltip の位置、Intro Loader の ESC の印の余白）。

## 決めたことと理由

### gallery の中身は、部品のページの demo に合わせた

`AGENTS.md` は gallery の中身を `src/components/registry/previews/items/<slug>.tsx` に合わせるよう書いています。ただ、このファイルは部品の一覧に出る小さな見本で、`https://easyui.site/components/<slug>` に出るのは `src/components/docs/detail/demos/items/<slug>.demo.tsx` です（その中から `demos/<名前>.demo.tsx` を読むものもあります）。部品のページで見るものと同じにするほうが確かめやすいので、demo のほうに合わせました。統合のセッションにもこのことを送ってあります。

demo から足したのは 1 つだけです。Sheet のページに、左・上・下から出す 3 つのボタンの節を足しました。demo は右から出すものだけで、上下の sheet を取っ手で引く動きを確かめられないためです。

### GPUI でできないことの代わり

- **`scale`**: GPUI は `div` と中の文字を拡大・縮小できません。部品ごとに、見た目への影響が大きいものだけを別のやり方で描き、残りは opacity と位置の動きだけにしました（部品ごとの節に書きました）。
  - 大きさで描いたもの: Notification Stack の card、Notification Bell の数の印、Loader の点と輪、Orbital Loading Ring の中心、Payment Status の印、Interactive Timeline の ping、Intro Loader の挨拶（文字の大きさ）
  - 描かないもの: SettleModal・Morphing Dialog・Undo Toast・VelocityToast・DirectionalTooltip・Peek Card・Focus Mode の card など、文字を含む面の 0.94〜1.04 倍の変化
- **回転**: GPUI は `svg` だけを回せます。回る弧や輪（Loader の arc、Payment Status の spinner、Orbital Loading Ring の点）は `canvas` で描くか、点の位置を角度から計算しました。
- **`height: "auto"` へのアニメーション**: 中身を `absolute` に置いて `canvas` で高さを測り、外側の高さを進み具合に合わせて変えます（`src/overlay.rs` の `auto_height`）。測るのは描いている間なので、最初から開いている中身は、最初の 1 フレームだけ閉じて描かれます。
- **`AnimatePresence initial={false}`**: `motion::presence` は最初のフレームから入る動きをするので、最初の状態を動かさないもの（accordion の中身など）は `motion::animate` で進み具合を持ちました。
- **`window` へのキーの listener**: Intro Loader と Focus Mode の Esc は、`cx.intercept_keystrokes` で窓のキー入力を先に受けて扱います。どこにフォーカスがあっても効きます。
- **ブラウザーの下ろし（download）**: Payment Status の Download は、`on_download_receipt` が無いとき、保存先を聞いてから `receipt-<id>.txt` を書きます。

### EasyUI のままにしたところ

- Stack Unfold Panel は、`on_expanded_change` を渡すと、押しても自分の開いている card を変えず、新しい id を親に渡すだけです。EasyUI の `toggleCard` がそう作られているためです。親は受け取った id を `expanded_ids` で渡し返します。
- Morphing Shape Loader の `Circle`・`Hexagon`・`Pentagon` は、EasyUI の計算どおり、同じ八角形です。
- Intro Loader の `show_lang_badge` と Peek Card の `actions`・`avatar` は、EasyUI と同じく受け取るだけで描きません。

### commit について

`Notification Stack を作る`（`16a6d8e`）の時点では、`src/overlay.rs` の `keyframes` がまだどこからも使われていないため、その commit だけを取り出すと clippy が `dead_code` で止まります。次の `Notification Bell を作る` で使い、そこからは通ります。

## 2 回目のセッション（Command Menu・Spotlight Search）へ: Dialog の使い方

`src/dialog.rs` の `Dialog` が、`AccessibleDialog` に当たります。重ねて出す背景、背景を押すと閉じる、Esc で閉じる、Tab のフォーカスを中に閉じ込める、閉じたら元のフォーカスに戻す、を受け持ちます。使い方の例と注意（毎フレーム描くこと、開くのはクリックなどから）は、`src/dialog.rs` のモジュールの doc に書きました。`DialogPlacement::Top { top, side }` で、上に寄せて出せます（Command Menu の `pt-[10vh]` のような出し方）。

## 共通の部分への提案（統合する側で直してほしいところ）

直さずに、群の中の `src/overlay.rs`（crate の外には出していません）に置いたものがあります。ほかの群でも使えそうなものは、共通の部分へ移すことを考えてください。

1. **framer-motion の既定の transition**: `transition` を書かない値に framer-motion が使う動き（x・y・rotate は spring 500/25/1、opacity と色は 0.3 秒の tween `[0.25, 0.1, 0.35, 1]`、`duration` だけのときは easeInOut の tween）を、`overlay.rs` の `TRANSFORM_SPRING`・`VALUE_TWEEN`・`tween()` にしました。`motion` に置くと、どの群も同じ値を使えます。
2. **`keyframes()`・`delayed()`**: framer-motion の keyframes（`times` なし、区間ごとに easing）と、`repeat: Infinity` に `delay` を付けた繰り返しの位置です。`motion` に置けます。
3. **`auto_height()`**: `height: 0` から `"auto"` への動きです（上の「代わり」の節）。accordion のような部品は、ほかの群にもありそうです。
4. **`motion::presence` に `initial={false}` に当たる指定が無い**: 最初の状態を動かさない指定があると、`motion::animate` で代用しなくて済みます。
5. **`Icon` の色を hover で変えられない**: `group-hover:text-white` のように、親の hover でアイコンの色を変えるところが多くあります。`Icon` は `Svg` を返さないので、`overlay.rs` の `icon_svg()`（`Svg` を作り、`text_color` と `group_hover` を使えるようにする）で描きました。`Icon` に hover の色の指定があるとよいです。
6. **文字の行の高さ**: GPUI の `text_xs()` などは文字の大きさだけを変え、行の高さは GPUI の既定（文字の大きさの約 1.618 倍）のままです。Tailwind の `text-xs` は行の高さも 16px にします。そのため、文字のある部品は、easyui.site より少し縦に長くなります。この群では `leading-relaxed` などクラスで行の高さを指定しているところだけを合わせました。共通の部分（`tailwind` か gallery の `main.rs`）で揃えるかを決めてほしいです。

## 部品ごと

型はどれも `egpui::<モジュール>::` の下にあり、主なものは crate の root にもあります。

### Dialog（`dialog`）— `AccessibleDialog` の移し替え

- 型: `Dialog`、`DialogPlacement`
- EasyUI との違い
  - 背景の `backdrop-blur-sm`（背景の下をぼかす）を描きません。GPUI に `backdrop-filter` が無いためです。背景は暗くする色だけです。
  - popup に `focus-visible` の輪がありません。GPUI はキーボードによるフォーカスとクリックによるフォーカスを区別できません。
  - `label` と `popupId`（`aria-label`・`id`）を受け取りません。GPUI に accessibility tree がありません。
  - Tab は GPUI の tab stop（`FocusHandle::tab_stop(true)`）の間を移ります。ブラウザーではどの `button` も tab stop ですが、GPUI ではフォーカスを持つ要素だけです。
  - Dialog の中の要素は、Dialog より上に描けません（中の tooltip やメニュー）。GPUI は後回しにした描画（`deferred`）を入れ子にできません。

### SettleModal（`settle_modal`）

- 型: `SettleModal`、`SettleModalSize`
- EasyUI との違い
  - panel の `scale`（0.94 → 1.02 → 1）と中身の `scale`（0.98 → 1）を描きません。panel と中身は、EasyUI の tween で現れながら 8px・4px 上がります。
  - 閉じると panel はすぐ消えます。easyui.site でも同じです。`AccessibleDialog` が `AnimatePresence` なしに外すので、EasyUI のコードの `exit` は動きません。
  - 背景はぼかしません。ほかは Dialog の違いと同じです。

### Morphing Dialog（`morphing_dialog`）

- 型: `MorphingDialog`、`OpenDialog`
- EasyUI との違い
  - panel に共有レイアウト（`layoutId`）の動きがありません。easyui.site にもありません。trigger のどの要素も panel と `layoutId` を共有していないので、panel は開く場所にそのまま現れます。
  - 閉じると panel はすぐ消えます。easyui.site でも同じです。
  - trigger に `aria-expanded`・`aria-controls`・`aria-haspopup` がありません。
  - 背景はぼかしません。ほかは Dialog の違いと同じです。

### Sheet（`sheet`）

- 型: `Sheet`、`SheetSide`、`SheetHeader`、`SheetTitle`、`SheetDescription`、`SheetBody`、`SheetFooter`
- EasyUI との違い
  - 開いているかは親が持ちます（`open` と `on_open_change`）。`defaultOpen`・`SheetTrigger`・`SheetClose` はありません。自分のボタンのクリックで開け閉めします。
  - 左・右から出す sheet は引けません。EasyUI でも touch でしか引けず、GPUI に touch の入力がありません。上・下から出す sheet は、EasyUI と同じく取っ手をマウスで引けます。
  - 背景をぼかしません（`backdrop-blur-[2px]`）。
  - 閉じるボタンは押している間に縮まず（`active:scale-95`）、`focus-visible` の輪がありません。
  - `role="dialog"`・`aria-labelledby`・`aria-describedby` を付けません。
  - Tab は、Dialog と同じく GPUI の tab stop の間を移ります。
  - gallery のフォームの欄は、文字入力の部品（群 `inputs` が作る `TextInput`）が無いので、枠と文字だけで描きました。

### Undo Toast（`undo_toast`）

- 型: `UndoToast`、`UndoToastVariant`、`UndoToastPosition`
- EasyUI との違い
  - toast の `scale`（現れるとき 0.96、消えるとき 0.94）を描きません。`springSnappy` で、16px 動いて現れ、10px 動いて消えます。
  - Undo の後に文が変わると、toast はすぐ新しい大きさになります。GPUI に `layout` アニメーションがありません。
  - `role="status"`・`aria-live` を付けません。ボタンに `focus-ring` がありません。

### VelocityToast（`velocity_toast`）

- 型: `VelocityToast`、`VelocityToastVariant`、`VelocityToastPosition`
- EasyUI との違い
  - toast の `scale`（現れるとき 0.94、消えるとき 0.96）を描きません。`springSnappy` で、22px 動いて現れ、12px 動いて消えます。
  - `role="status"`・`aria-live` を付けません。閉じるボタンに `focus-ring` がありません。

### Notification Stack（`notification_stack`）

- 型: `NotificationStack`、`NotificationItem`、`NotificationKind`、`sample_notifications()`
- EasyUI との違い
  - card の `scale`（後ろの card ほど小さく、現れるとき 0.95、消えるとき 0.9）は、card の幅と高さを真ん中を保って縮めて描きます。中身は縮めず、card の外にはみ出た分を切ります。
  - 外すほど引かずに離した card は、0〜100px の範囲の離した位置に止まり、その後に勢いで動きません（framer-motion の `dragMomentum`）。
  - 重ねているときも、幅は `max-w-sm`（384px）までいっぱいです。easyui.site では、重ねているとき見出しの幅になります。

### Notification Bell（`notification_bell`）

- 型: `NotificationBell`、`Notification`
- EasyUI との違い
  - 揺れるのは bell のアイコンだけで、周りのボタンは揺れません。GPUI は `svg` だけを回せます。
  - ボタンは hover で大きくならず、押しても縮みません（`whileHover`・`whileTap`）。panel は開け閉めで `scale`（0.95）しません。panel は現れながら 8px 動きます。
  - 数の印は、大きさ・文字・縁を真ん中から大きくして出し入れします。
  - panel の後ろをぼかしません（`backdrop-blur-xl`）。panel は窓の中に収まるように動きます。
  - ボタンに `focus-visible` の輪・`aria-expanded`・`aria-label` がありません。

### DirectionalTooltip（`directional_tooltip`）

- 型: `DirectionalTooltip`、`TooltipSide`、`TooltipAlign`
- EasyUI との違い
  - tooltip の `scale`（現れるとき 0.94、消えるとき 0.96）を描きません。`springSnappy` で現れながら動きます。
  - trigger がキーボードのフォーカスを得ても出ません。trigger はどんな要素でもよく、GPUI は Tab でフォーカスを渡さないためです。
  - `role="tooltip"`・`aria-describedby` を付けません。
  - overlay（Sheet・Dialog）の中の tooltip は、その overlay の後の要素の下に描かれます。
  - 位置は EasyUI のままです。四方の `margin: offset` のため、中央揃えの tooltip も辺に沿って `offset` だけずれます（上下なら右へ、左右なら下へ）。easyui.site で測って同じことを確かめました。

### Peek Card（`peek_card`）

- 型: `PeekCard`、`PeekCardData`、`PeekCustomer`、`PeekAction`、`PeekPlacement`
- EasyUI との違い
  - card の `scale`（0.96）を描きません。現れるとき 6px、消えるとき 4px 動きます。
  - trigger がキーボードのフォーカスを得ても出ず、`focus-ring` がありません。
  - `actions` と customer の `avatar` は、EasyUI と同じく受け取るだけで描きません。

### Loader（`loader`）

- 型: `Loader`、`LoaderVariant`
- EasyUI との違い
  - arc は `canvas` で描き、毎フレーム少しずつ回します（薄い輪と、円周の約 3 分の 1 の弧。どちらも大きさの 3/40 の太さ）。
  - 点と輪の `scale` は、真ん中を保って大きさを変えて描きます。輪の縁は 1px のままです。
  - 遅れて始まる点と輪も、最初から周期の途中にいます。framer-motion では、遅れの間は動かない姿（元の大きさ、不透明）で出ます。
  - `label` は描きません（EasyUI では読み上げ用の `sr-only` と `role="status"`）。

### Orbital Loading Ring（`orbital_loading_ring`）

- 型: `OrbitalLoadingRing`、`OrbitalVariant`
- EasyUI との違い
  - 軌道の `div` を回さず、点ごとに、その時の角度から円の上の位置を計算して置きます。薄い 2 本の軌道（外は点線、内は実線）は `canvas` で描きます。
  - 中心の `scale`（0.96〜1.04）は大きさを変えて描きます。
  - システムが動きを減らすよう求めても動き続けます。GPUI は `prefers-reduced-motion` を読みません。
  - `label` は描きません。

### Morphing Shape Loader（`morphing_shape_loader`）

- 型: `MorphingShapeLoader`、`ShapeKind`
- EasyUI との違い
  - 輪郭は `canvas` で描きます。辺ごとに端を切った線で描き、角ごとに点を置いて、丸い角と端にします（GPUI の線に丸い角が無いためです）。
  - システムが動きを減らすよう求めても動き続けます（EasyUI ではそのとき最初の形を 85% の不透明度で止めて出します）。
  - `filled` の塗りは、形の枠に 135° の向きで 95% から 55% の不透明度に変わります。EasyUI は枠の対角線に沿います。
  - `label` は描きません。

### Intro Loader（`intro_loader`）

- 型: `IntroLoader`、`GreetingItem`、`default_greetings()`
- EasyUI との違い
  - ぼかしを描きません。周りの光は円の柔らかい `BoxShadow` で描き、挨拶と消える画面はぼけません。挨拶の `scale`（0.94〜1）は文字の大きさで描き、消える画面（1.02）と Replay Intro のボタン（0.95〜1）の `scale` は描きません。
  - 進み具合の線の 3 色のグラデーションは、2 色のグラデーションを 2 つ横に並べて描きます。
  - Esc は、窓のキー入力をほかより先に受けて扱います（EasyUI の `window` の listener と同じ働きです）。
  - システムが動きを減らすよう求めても挨拶を出します（EasyUI ではすぐ終わります）。
  - 挨拶を読み上げません（`aria-live`）。
  - 時間は、繰り返しの timer ではなく、始めた時刻から数えます。

### Payment Status（`payment_status`）

- 型: `PaymentStatus`、`PaymentLifecycleStatus`、`PaymentReceiptItem`、`PaymentAmount`
- EasyUI との違い
  - `processing` と `verifying` の spinner は `canvas` で描きます（薄い輪と、上の 4 分の 1 の明るい弧を回します）。
  - 印の `scale`（0.8〜1）は、印とアイコンの大きさを真ん中を保って変えて描きます。
  - Download は、`on_download_receipt` が無いとき、保存先を聞いて `receipt-<id>.txt` を書きます（ブラウザーは自分で downloads に置きます）。
  - `date` は文字で受け取ります。GPUI に書式を付ける `Date` がありません。
  - `focus-ring` と `title` の tooltip がありません。

### Focus Mode（`focus_mode`）

- 型: `FocusMode`、`FocusModeItem`、`default_items()`
- EasyUI との違い
  - focus した card の `scale`（1.02）を描きません。縁・影・ほかの card の不透明度は `springGentle` で変わります。
  - EasyUI の `layout` アニメーションは、`springGentle` で変わる 2 つの高さで描きます。grid の上の banner の分の空き、と card の Focus View ボタンが消える・戻るときの分の空きです。
  - Esc は、窓のキー入力をほかより先に受けて扱います。
  - 影は focus が変わるとすぐ変わります。framer-motion も、数の合わない 2 つの影は混ぜずにすぐ切り替えます。
  - card の縁は hover で明るくなりません。EasyUI では動かす `borderColor` が inline の style で、`hover:border-border-hover` より強いためです。
  - `focus-ring` と `title` の tooltip がありません。

### Smooth Accordion（`smooth_accordion`）

- 型: `SmoothAccordion`、`AccordionItem`
- EasyUI との違い
  - 中身の高さは描いている間に測ります。最初から開いている項目は、最初の 1 フレームだけ閉じて描かれます。
  - `focus-ring` と `aria-expanded` がありません。

### UnfoldAccordion（`unfold_accordion`）

- 型: `UnfoldAccordion`、`UnfoldAccordionItem`
- EasyUI との違い: Smooth Accordion と同じです。

### Stack Unfold Panel（`stack_unfold_panel`）

- 型: `StackUnfoldPanel`、`StackCard`、`StackUnfoldVariant`
- EasyUI との違い
  - 中身の高さは描いている間に測ります。最初から開いている card は、最初の 1 フレームだけ閉じて描かれます。
  - focus の輪と `aria-expanded`・`aria-controls` がありません。

### Interactive Timeline（`interactive_timeline`）

- 型: `InteractiveTimeline`、`TimelineItem`、`TimelineStatus`、`TimelineMetric`、`TimelineAuthor`
- EasyUI との違い
  - `animate-spin` はアイコンを回して、`animate-ping` は真ん中を保って大きさを変えて描きます。
  - 伸びる線の 3 色のグラデーション（青、80% の青、透明）は、2 色のグラデーションを 2 つ縦に並べて描きます。
  - 詳細の高さは描いている間に測ります。最初から開いている段は、最初の 1 フレームだけ閉じて描かれます。
  - focus の輪、card での Enter と Space（GPUI は Tab で card にフォーカスを渡しません）、`aria-*`、`title` の tooltip がありません。
