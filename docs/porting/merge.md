## merge-layout

ブランチ `feat/merge-layout`。各群が配置と測ることのために作った関数を、共通のモジュールにまとめ、gallery のページを easyui.site の Preview の欄と同じ置き方にした。新しいモジュールはどれも、EasyUI の部品を使う人には要らないので `pub(crate)` にした（`mod layout;`・`mod pointer;`・`mod photo;`）。

### まとめたもの

#### 1. 画面の幅の境目: `tailwind::BREAKPOINT_SM`・`MD`・`LG`・`XL`・`2XL`

- 37 ファイルで、画面の幅と 640・768・1024・1280 を比べていた所を `BREAKPOINT_*` にした。群ごとの定数 `expandable_search::SM`・`expandable_data_row::{SM, MD}`・`product_tour::SMALL` は消した。
- 数のまま残したもの: 最初の幅や props の既定値として 640・768 を使う所（Live Line Chart・Bar Chart・Candlestick Chart の最初の幅、Bookshelf の既定の幅、Photo Box の `max_w`、Story Card の `max_w`、Data Table の `card_breakpoint` の既定値）。画面の幅の境目と同じ数でも、意味が違う。

#### 2. 位置の無い absolute: `.absolute().size_full()` を `.absolute().inset_0()` に

- 親に重ねるつもりの 37 か所（24 ファイル）を換えた。
- 換えなかったもの: Combobox の一覧（`w_full` で流れの中に置くつもりのもの）と、大きさを付けていない absolute の 37 か所。
- 142 ページの最初の画像は、時刻で動くページを除いて同じ。大きさだけを測る所は、absolute の子の % の大きさが padding の内側で決まるので変わらない。位置を測る所（Combobox の入力欄、Form の Select、Notification Bell、Peek Card、Radio の中心）は、親に padding が無い。Form の Select を開いた画像も同じ。

#### 3. 要素の bounds を測る canvas: `layout::Measured`・`measure`・`on_bounds`・`write_bounds`・`Slots`

- `src/layout.rs` に、空の paint の canvas で bounds を受け取る関数をまとめた。
  - `on_bounds(f)`: 親に重ねた canvas で、描くたびに bounds を `f` に渡す。
  - `write_bounds(state, write)`: bounds を state に書き、変わったら `cx.notify()` と `window.request_animation_frame()` で描き直す（状態を作ったフレームでは notify だけでは描き直されないことがある）。
  - `Measured`（`new`・`bounds`・`bounds_or_default`・`is_measured`・`width`・`probe`）と `measure(window, cx, key)`: 1 つの要素の bounds を、前のフレームの値で使う。
  - `Slots`・`use_slots`・`slot_probe`・`slot_probe_in`: 番号の付いたいくつもの要素の bounds（navigation の `layoutId` の下地が使う）。
- 消した写し: `pressable::{bounds, measure}`、`chart::{probe, Measured, measured, measure}`、`card_canvas::measure`、`nav_layout::{Measured, use_measured, measure, measure_in}`、`schedule_planner::measure`、`focus_mode::measure`、`payment_receipt_printer::measure`。ほかに、部品の中で直に書いていた 51 か所の canvas を `on_bounds` か `write_bounds` にした。
- 元にしたのは chart の `Measured`（state を keyed state に持ち、変わったときだけ描き直す）。

#### 4. height を 0 から auto へ動かす関数: `layout::auto_height`

- `overlay::auto_height` を `layout` に移し、呼ぶ 11 ファイルの import を換えた。同じことをしていた `advanced_data_table::grow` を消した（drawer は `min_h` で、`box-sizing: border-box` の padding と枠の分を残す）。

#### 5. `layoutId` の動き: `layout::animate_bounds`・`glide`

- `nav_layout::{animate_bounds, Glide, glide}` を `layout` に移した。
- x・y・幅・高さを 1 つずつばねで動かしていた 4 か所を `animate_bounds` にした: Schedule Planner の表示のタブ、Model Picker の行の下地、chart の `SegmentedControl` の下地、Calendar の選んだ日の下地。クリックして 900ms 後の画像は前後で同じ。

#### 6. hover と押した状態、drag の間の移動: `pointer::Pointer`・`Hover`・`follow`

- `src/pointer.rs` に置いた。
  - `Pointer`（`new`・`of`・`track`・`track_press`・`hover_listener`・`pick`・`scale`）: 要素の上に pointer があるかと、左のボタンを押しているか。消した写し: `pressable::{Pointer, pointer, track_pointer}`、`showcase::{Pointer, pointer}`、`nav_layout::Press`。
  - `Hover`（`new`・`colors`・`mix`・`listener`）: CSS の `:hover` と、それへ動く transition。`nav_layout::Hover` を移した。
  - `follow(on_move, on_up)`: drag の間、window のどこでも pointer の移動と離すのを受ける。消した写し: `pressable::follow_pointer`、`overlay::track_pointer`、Sheet・Sidebar・Pull To Refresh の canvas。
- showcase の `Pointer` は要素の大きさも測っていたので、大きさを使う 7 か所（Batch Gesture Tray の 2 か所・Not Found の 3 か所・Wallet Card・Financial Stats Card）は `layout::Measured` で測るようにした。
- `follow` の `on_up` は左のボタンを離したときだけ呼ぶ（`pressable::follow_pointer` と同じ）。`overlay::track_pointer` と 3 つの canvas は、どのボタンを離しても呼んでいた。ブラウザの `pointerup` は最後のボタンを離したときに来るので、左で始めた drag には左だけの方が近い。
- hover・押している間・離した後（Button・Floating Action Dock・Batch Gesture Tray・Wallet Card）と、drag の途中と離した後（Pull To Refresh・Drag To Confirm・Notification Stack・Sheet）を `EGPUI_SCRIPT` で写し、前後で同じ。Floating Action Dock の hover の後の形は、前後どちらの build でも回ごとに同じ数通りの形のどれかになる。

#### 7. 丸い写真: `photo::square_photo`・`picture`・`cut`

- Avatar Stack の `square_photo`（読んだ写真の真ん中の正方形を切って `img` に渡す。`ObjectFit::Cover` の `img` は、はみ出した絵全体の角を丸めるので丸く切れない）を `src/photo.rs` に移した。
- `image` を dev-dependencies から dependencies に移し、BMP を通さずに BGRA の画素から `RenderImage` を作る（`photo::picture`・`photo::cut`）。gpui が image 0.25 を既定の features で使っているので、入る crate は増えず、Cargo.lock は変わらない。
- `square_photo` に換えた所: Avatar Stack、Dynamic Island のアバター、Money Card の `face`（写真の address のとき）。Cards の `card_canvas::corner_cut`（Stacked Cards・Story Cards の写真の角）は `photo::cut` にした。gallery の画像は前後で同じ（Dynamic Island と Money Card の gallery は写真を渡していない）。

#### 8. gallery の置き方: `examples/gallery/main.rs` の `stage`

- easyui.site の Preview の欄（`relative min-h-[360px] sm:min-h-[440px] p-2 sm:p-8 flex items-center justify-center overflow-hidden` の中の `w-full flex items-center justify-center`）を写した。ページは中身の幅に縮み、欄の真ん中に来る。640px 未満の窓では 360px・p-2 にする。Morphing Mega Menu だけ `overflow-hidden` を付けない（サイトと同じ）。`deferred` の popover は content mask を持たないので、欄の外へ出ても切られない。
- 外したページ側の包み: Reveal Card（`docs/porting/cards.md` の 5）、FAQ、Prompt Input。中身の幅に縮んだ包みの中で `w_full` の見本が細くなっていた。
- `page()`（いくつもの見本を縦に並べる列）は、幅いっぱいで中身を真ん中に置く形（`w_full`・`items_center`）にした。幅の無いままだと、中の `w_full` の見本が中身の幅に縮む（Activity Feed・Animated File Upload）。
- Form のカードは `w(448).max_w_full()` にした（CSS の `w-full max-w-md` と同じ幅）。`items_center` の列の中では、taffy 0.9 がカードの中の `full_width` のボタンを `max_w` で狭める前の幅で並べ、ボタンがカードの外まで伸びた。

### まとめなかったもの

- `chart::follow`: 同じ働きの写しが無い（`overlay::SpringValue` は drag で動かす値で、働きが違う）。
- `nav_layout::use_focus` など focus の関数: merge-input の範囲（統合するセッションの答え）。
- `data::truncated`・`data::watch_overflow` の空の paint の canvas: merge-text と merge-input の範囲。`layout::on_bounds` に換えられる。
- Expandable Data Row・Recovery Ledger・Payment Status・Particle Delete の高さの動き: 中身を流れの中に置いたまま、測った 2 つの高さの間を動かす。0 から測った高さへ動かす `auto_height` と形が違う。
- Branching Submenu の下地: 列の幅いっぱい（`left_0`・`right_0`）で top と高さだけを動かす。`animate_bounds` にすると x と幅も動く。
- `card_canvas::flag`: bool を 1 つ持つだけで、測ることと関係が無い。
- window の pointer の移動を受けるほかの所（Hanging・chart の `on_pointer_move`・Candlestick Chart・Not Found・Cursor Follower・Morphing Blob・Dependency Trace）: drag の間だけ受ける `follow` と違い、描いた bounds と比べて hover を決める。
- `canvas_2d::bmp`・`bmp_image`（merge-paint の範囲）: AI Image Reveal と Car Smoke Page Transition が BMP で `RenderImage` を作っている。`photo::picture` に換えられる。
- 角の丸い四角の写真（Circular Orbit のタイル、Prompt Input の添付の小さな絵）: `ObjectFit::Cover` と `rounded` で、丸い写真と同じく角がはみ出した絵の角で丸まる。正方形なので `photo::square_photo` と `rounded` で直せる。丸い写真の範囲の外なので換えなかった。
- 自分で `div().flex().justify_center()` などに包んでいて、新しい置き方でも形の変わらないページ（Calendar・Chat・Model Picker など）の包み: 今は要らないが、残した。

### 残る違い

- gallery の欄は 980px 幅（窓 1200px から左の一覧 220px を引いた幅）。easyui.site の欄は、窓 1272px で 904px。サイトの欄に JS で 980px を指定して 34 ページの見本の位置と幅を測り、gallery の画像に描かれた見本の左の端と比べた（Bar Chart・Live Line Chart は x=106・幅 768、FAQ・Expandable Data Row は x=154・幅 672、Animated File Upload・Funnel Chart は x=234・幅 512 など）。合わなかった 4 ページ（FAQ・Prompt Input・Activity Feed・Animated File Upload）と、ボタンがカードの外へ伸びた Form は、上のとおり直した。
- 欄の上の段（Copy Prompt のボタン）と、欄の角丸の枠は描かない。gallery は page の区画全体を欄の地の色（`#18181B`・`#F1F1F2`）にしている。
- `page()` のページは、サイトに無い見本を下に並べるので、欄より高くなり、上から並ぶ。各見本は中身の幅で真ん中に来る。
- `docs/porting/buttons.md`（丸い画像）と `docs/porting/cards.md` の 5・9 に書かれた頼みは、このブランチで済ませた。その書類は群の報告なので変えていない。
