# 群 navigation の報告

群 navigation の 16 部品を、すべて作りました（ブランチ `feat/navigation`）。部品ごとにモジュールと gallery のページを作り、部品ごとに commit してあります。

あとから、16 部品のキーボードでの操作とフォーカスの枠を、EasyUI と同じにしました（[キーボードとフォーカス](#キーボードとフォーカス)）。

統合する側に頼みたいことは 3 つです。

1. 共通の `focus.rs` で、キーで移したフォーカスの記録を、マウスを押したときに消してほしい（[フォーカスの記録](#フォーカスの記録-srcfocusrs)）。今は、Tab で来た要素をあとでマウスで押し直すと、枠が出ます。
2. 共通の `icon_names` に、7 つのアイコンを足してほしい（[アイコン](#アイコン)）。今は近いアイコンで代えています。
3. 群の中だけで使っている `src/nav_layout.rs` の処理は、ほかの群でも使えます。共通の場所に移すかを決めてほしい（[群の共通モジュール](#群の共通モジュール-srcnav_layoutrs)）。

## キーボードとフォーカス

16 部品のうち、フォーカスを取る要素の無い Sticky Pages を除く 15 部品を直しました。

- Tab で止まる要素: EasyUI で Tab が止まる要素（disabled でない `<button>`、`href` のある `<a>`、`tabIndex={0}`）を、`tab_stop(true)` の `FocusHandle` で止まるようにしました。`tabIndex={-1}`・disabled・`inert` の要素は入れていません。Animated Tabs と Pill Navigation は、EasyUI と同じく今のタブ・今の項目だけが止まります（roving tabindex）。
- 枠: 元の class と `index.css` の決まりどおりに描きます。`focus-visible:ring-2 ring-*` は、その色の 2px の線を box に沿って描き、`outline-none` だけの要素には `index.css` の outline（2px の `--indicator-active`、2px 外）も描きます。`focus-ring` は `focus::focus_ring`、`focus-visible:outline-none` の要素は outline を描きません。
- キー: ボタンは Enter と Space で押せます（GPUI がフォーカスのある要素の `on_click` を呼ぶ）。リンク（`<a href>`）は Enter だけで動き、Space では動きません。元の `onKeyDown`（Animated Tabs の矢印・Home・End、Pill Navigation の矢印と Escape、Gooey Menu の開閉と矢印、Morphing Mega Menu の ArrowDown と Escape、Product Tour の Tab の閉じ込め）を写しました。キーで移したフォーカスには、`focus::focus_from_key` で枠を出します。
- `onFocus`: Breadcrumb（hover の背景）、Small Floating Dock（吹き出し）、Sidebar（hover の背景と、畳まれているときの吹き出し）、Morphing Mega Menu（panel を開く）は、フォーカスが来たときに、hover と同じ動きをします。フォーカスの変化は、描くたびに前のフレームと比べて見つけます。
- フォーカスを移す動き: Breadcrumb は「…」を押すと、出てきた最初の項目へ移します。Gooey Menu は開くと一覧へ、選ぶと trigger へ移します。Morphing Mega Menu は ArrowDown で panel の最初のリンクへ、Escape で trigger へ移します。Product Tour は開くと Next へ、閉じると開く前の要素へ移します。browser と同じく、キーで動かしたとき（とキーで来た要素から移したとき）だけ枠が出ます。

できないことは、部品ごとの「EasyUI との違い」に書きました。主なものは次の 2 つです。

- **Tab の順**: GPUI は、描いた順に Tab が止まります。後ろの要素より上に描くためにウィンドウの最後に描く要素（止まった Glass Navbar と Scroll Progress Navigation、Morphing Mega Menu の panel、Sidebar の引き出し、Product Tour のカード）は、Tab の順もページの最後になります。gallery のページでは、その後に Tab の止まる要素が無いので、順は EasyUI と同じです。Product Tour は EasyUI でも body の最後に置くので、同じ順です。
- **`inert`**: 描いた要素を Tab の並びから外す方法が GPUI に無いので、Morphing Mega Menu の選んでいない中身は、消えきって描かなくなるまで（0.18 秒）Tab で止まります。

あわせて、群に残っていた framer-motion と Tailwind の値の写しを `motion` の値に置き換えました（`Spring::FRAMER_SCALE`・`Spring::from_duration`・`Tween::FRAMER_DEFAULT`・`Tween::tailwind`・`Tween::ease_in_out`）。Tailwind の `transition-colors` で動く色は `motion::mix_css` で混ぜます。

## 確かめたこと

キーボードとフォーカスを直したあと（`feat/easyui-all` の b75e527 を取り込んだ上で）、全体で次を通しました。

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`（警告なし）
- `cargo test --locked --features gpui/runtime_shaders`（lib のテスト 206 件、doc のテスト 140 件が通過）
- `cargo build --example gallery --features gpui/runtime_shaders`
- 変えた 15 部品のページを `./target/debug/examples/gallery <slug>` で 1 つずつ開き、5 秒動かして、落ちないことと、ログに panic と error が無いことを確かめた

画面を撮れず、キーも送れないので、枠の見た目と、キーでの動きは確かめていません。

最初に 16 部品を作ったときは、最後の commit（Product Tour）のあとに、全体で次を通しました。

- `cargo fmt --all`（変わったファイルなし）
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`（警告なし）
- `cargo test --locked --features gpui/runtime_shaders`（lib のテスト 14 件、doc のテスト 21 件が通過）
- `cargo build --example gallery --features gpui/runtime_shaders`
- 16 部品のページを `./target/debug/examples/gallery <slug>` で 1 つずつ開き、5 秒動かして、落ちないことと、ログに panic と error が無いことを確かめた

画面は撮れないので、見た目は確かめていません。Product Tour は、開いた状態と、対象のある step（4 番目）から開いた状態でも、5 秒動かして落ちないことを確かめました（gallery のページを一時的に変えて確かめ、元に戻してあります）。

## 決めたこと

- **gallery の中身**: easyui.site の部品ページの実演（`src/components/docs/detail/demos/items/<slug>.demo.tsx`。中身が `INLINE_DEMO_COMPONENTS` を返すだけのときは `docs/detail/demos/<slug>.demo.tsx`）と同じにしました。AGENTS.md が挙げる `previews/items/<slug>.tsx` ではなく、easyui.site の部品ページに出る方を選びました。統合セッションの指示も同じで、指示が来る前からこの実演に合わせて作っていました。
- **スクロールで動く部品**（Scroll Progress Navigation・Sticky Pages・Glass Navbar）: スクロールする要素の `ScrollHandle` を受け、そのスクロール量で動かします。GPUI に `position: sticky` は無いので、置き場所の位置を毎フレーム測り、止まる位置までずらして描きます。後ろの要素より上に描くため（CSS の `z-index`）、ウィンドウの最後に、スクロールする要素の範囲で切り取って描きます。
- **Sticky Pages の角の丸み・影・枠線**: EasyUI のソースでは宣言だけで、easyui.site には描かれていません。部品の説明どおりに描きました（上の角を `rounded-t-3xl`、上向きの `shadow-2xl`、上の縁に `white/10` の 1px の線）。
- **ウィンドウ全体のキー**（Sidebar の ⌘B と Esc、Glass Navbar・Dynamic Island・Product Tour の Esc や矢印キー）: GPUI のキーの出来事はフォーカスのある要素の経路にしか届かないので、`App::observe_keystrokes` で受けます。
- **Product Tour の対象**: CSS の selector で要素を探せないので、対象の要素の子に `TourTarget::new(名前)` を置き、その名前を `TourStep::target` に渡す形にしました。

## 共通の部分に直してほしいこと

### フォーカスの記録（`src/focus.rs`）

`focus::is_focus_visible` は、キーで最後にフォーカスを移した要素（`KeyboardFocus`）を見ます。この記録は、マウスでほかの要素を押しても消えません。そのため、Tab で A に来て、マウスで B を押し、またマウスで A を押すと、A に枠が出ます（browser では、マウスで押した要素に枠は出ません）。ウィンドウでマウスを押したときに記録を消すと直ります。群の部品は、マウスで押したあとにフォーカスを移すとき、`window.focus` を使い、記録を残さないようにしてあります。

### アイコン

`src/icon_names.rs` に無いので、近いアイコンで代えています。足してもらえたら、gallery を EasyUI と同じアイコンに直せます。

| lucide の名前 | 使う所 | 今の代わり |
|---|---|---|
| `House`（`Home`） | Sidebar の gallery | `LayoutGrid` |
| `Inbox` | Sidebar の gallery | `Mail` |
| `Folder` | Sidebar の gallery | `FolderInput` |
| `Users` | Sidebar の gallery | `User` |
| `Settings` | Sidebar の gallery | `SlidersHorizontal` |
| `UserRound` | Gooey Menu の gallery | `User` |
| `CodeXml`（`Code2`） | Floating Action Dock・Small Floating Dock の gallery | `Code` |

### 群の共通モジュール `src/nav_layout.rs`

群の中の部品だけが使う private モジュールです。ほかの群でも使えるので、共通に置くかを決めてください。

- `use_measured`・`measure`・`measure_in`: 要素の位置と大きさを毎フレーム記録する。`measure_in` はスクロールする要素の中での位置を記録する
- `animate_bounds`: 測った位置と大きさへ、背景などを spring で動かす（framer-motion の `layoutId` の代わり）
- `glide`: 持ち主が変わる `layoutId`（Sidebar の今の項目の背景）を、前の持ち主の場所から動かす
- `Hover`: hover を keyed state に持ち、色を `Tween::TAILWIND` と `motion::mix_css` で移す（Tailwind の `transition-colors`）
- `Press`: マウスを押してから離すまでを keyed state に持つ（`whileTap` の代わり）
- `use_focus`: 部品の id から作った key で `FocusHandle` を、描かれている間だけ持つ
- `use_tab_stop`: `use_focus` の、Tab で止まる `FocusHandle`
- `focus_after_click`: 押したあとにフォーカスを移す。キーで押したときだけ枠を出す
- `is_link_click`: リンクの押し方か（Space で押したときは、リンクは動かない）
- `ring`: `focus-visible:ring-*`（box に沿った線）を描く
- `on_window_key`: フォーカスの場所によらず、ウィンドウのキーを受ける
- `sticky_offset`・`on_top`・`fixed`: CSS の `sticky`・`z-index`・`fixed` の代わり
- `presence_wait`・`presence_wait_from`: `AnimatePresence mode="wait"`（前の要素が消えてから次が入る）
- `capsule`: canvas に、回した角の丸い帯を描く
- スクロールを 0.45 秒の ease-in-out で動かす処理（`behavior: "smooth"` の代わり）

### GPUI で分かったこと

- `overflow_hidden` は、角の丸みでは切り取りません。Sidebar の gallery では、枠の角の丸みを `Sidebar` 自身にも付けて合わせました。
- `on_hover` は要素ごとに 1 つしか持てません。
- Tab の止まる順は、描いた順です（`FocusHandle::tab_index` を付けなければ）。`deferred` で最後に描く要素は、Tab の順も最後になります。
- `invisible()`（`visibility: hidden`）の要素は、大きさは測られ、描かれず、Tab でも止まりません。描いたまま Tab の並びから外す方法（`inert`）はありません。
- `track_focus` を付けた要素は、マウスを押すとフォーカスを取ります。

## 部品ごとの型と、EasyUI との違い

各モジュールの doc の「EasyUI との違い」と同じ内容です。

### Breadcrumb（`breadcrumb`）

型: `Breadcrumb`・`BreadcrumbItem`・`BreadcrumbSeparator`

- リンク（`<a>` と `as`）の代わりに、押されたリンクの `href` を `Breadcrumb::on_navigate` に渡す。
- 項目の `icon`（ReactNode）は `IconName` で受ける。文字の色に合わせて塗るため（GPUI の svg は親の文字の色を使わない）。
- hover の背景が項目の間を動く `layoutId` は、項目の位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- 隠れた項目を開いたとき、後ろの項目が新しい位置へ動く `layout="position"` は無い（すぐ新しい位置に出る）。
- `aria-*` は無い。

### Animated Tabs（`animated-tabs`）

型: `AnimatedTabs`・`AnimatedTabsVariant`・`TabItem`

- 選んだタブの背景が動く `layoutId` は、タブの位置を毎フレーム測り、背景の位置と大きさを spring で動かす。別の Animated Tabs と背景を共有する `layoutId` の prop は無い。
- タブの `icon`（ReactNode）は `IconName` で受け、タブの文字の色で塗る。
- `backdrop-blur-xl` は無い。
- `aria-*` と `role` は無い。
- `className`・`tabsContainerClassName` は無い。

### Hamburger Menu（`hamburger-menu`）

型: `HamburgerMenu`

- 3 本の線は `canvas` に描く。div は回せない（`rotate`）ので、線を回した形の角の丸い帯として描く。真ん中の線の `scaleX` は、帯の長さを縮めて描く。
- `label`（`aria-label`）は無い。

### Pill Navigation（`pill-navigation`）

型: `PillNavigation`・`PillNavigationChange`・`PillNavigationItem`・`PillSubItem`

- 選んだ項目の背景が動く `layoutId` は、項目の位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- 押したときに縮む `whileTap`（`scale: 0.96`・`0.95`）と、下の段が出入りするときの `scale: 0.96` は無い（div は拡大・縮小できない）。下の段は opacity と上下の位置だけが動く。
- 全体の大きさが変わるときの `layout` の動きは無い（すぐ新しい大きさになる）。
- 上の段の `shadow-inner`（内側の影）と、下の段の `backdrop-blur-md` は無い。`prefers-reduced-motion` は見ない。
- `aria-*` と `role` は無い。
- 子の項目の `badge` は、EasyUI でも描かれないので持たない。

### SlidePagination（`slide-pagination`）

型: `SlidePagination`

- 今のページの背景が動く `layoutId` は、ボタンの位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- `aria-*` と `className` は無い。

### Floating Action Dock（`floating-action-dock`）

型: `FloatingActionDock`・`DockItem`

- 押したときに縮む `whileTap`（`scale: 0.88`）は、ボタンの場所の大きさを保ったまま、中のボタンとアイコンを縮めて描く。ボタンの中の吹き出しと点は縮まない。
- 項目の `icon`（ReactNode）は `IconName` で受け、hover で文字の色に合わせて塗り替える。
- `backdrop-blur-md` と `aria-label` は無い。項目の `badge` は EasyUI でも描かれないので持たない。

### Small Floating Dock（`small-floating-dock`）

型: `SmallFloatingDock`・`SmallFloatingDockItem`・`SmallFloatingDockPosition`・`SmallFloatingDockSize`・`SmallFloatingDockVariant`

- `fixed` の代わりに、親の中で `absolute` に置く。親（`relative` にする）を画面いっぱいにすると `fixed` と同じになる。
- div は拡大・縮小できない（`scale`）ので、全体の `scale`（0.92・0.95・1）は、余白・ボタン・アイコン・文字の大きさを掛けて描き、中心が動かないように位置をずらす。ボタンの `whileHover`（`scale: 1.12`）と `whileTap`（`scale: 0.95`）は、ボタンの場所の大きさを保ったまま、中のボタンを大きさを変えて描く。吹き出しの `scale` と数の札の `scale` も同じ。
- `hideOnScroll` は、ページのスクロールの代わりに、`SmallFloatingDock::hide_on_scroll` に渡したスクロールする要素のスクロール量を見る。
- 項目の `icon`（ReactNode）は `IconName` で受け、ボタンの文字の色で塗る。
- `backdrop-blur-xl` と `aria-*` は無い。

### Stepper（`stepper`）

型: `Stepper`・`Step`・`StepPanels`・`StepperOrientation`

- 今の段の輪が段の間を動く `layoutId` は、丸の位置を毎フレーム測り、輪の位置と大きさを spring で動かす。
- 段の間の線が伸びる `scaleX`・`scaleY` は、線の幅・高さの割合を動かす。
- 済んだ段の✓（svg の `pathLength`）は、`canvas` に 2 本の角の丸い帯として、伸ばしながら描く。
- 横の向きで今の段のほかの名前を隠す `hidden sm:flex` は、ウィンドウの幅が 640px 未満のときに隠す。
- `aria-*`・`sr-only` の文と `className` は無い。

### Scroll Progress Navigation（`scroll-progress-nav`）

型: `ScrollProgressNav`・`NavSectionItem`・`ScrollProgressNavMode`・`ScrollProgressNavPosition`

- ページ（`window`）のスクロールは無いので、スクロールする要素の `ScrollHandle` を必ず受ける（`containerRef`）。節は `#id` で探す代わりに、その要素の子を順に節とする（`sections` の i 番目が i 番目の子）。
- 節へ・先頭へのスクロールの `behavior: "smooth"` は、0.45 秒の ease-in-out で offset を動かす（ブラウザーの速さは決まっていない）。途中で利用者がスクロールすると止まる。
- `mode` の `fixed` は、親の中の `absolute` に置く（親を画面いっぱいにすると `fixed` と同じ）。`sticky` は、スクロールする要素の上から 12px の所で止まるように、毎フレーム位置をずらす（親の下端では止まらない）。後ろの要素より上に描くため（`z-20`）、ウィンドウの最後に、スクロールする要素の範囲で切り取って描く。そのため Tab で移る順も、ページのほかの要素の後になる。
- 上の縁の進み具合の線は、丸い角で切り取る代わりに、角の丸みにかかる左右を除いて描く。
- 大きさが変わるときの `layout` の動きと、`transition-all` は無い。`backdrop-blur-md` と `aria-*` は無い。
- 768px 未満で小さな表示に変わる `md:` は、ウィンドウの幅で分ける。

### Sticky Pages（`sticky-pages`）

型: `StickyPages`・`StickyPage`・`StickyPageItem`

- GPUI に `position: sticky` は無いので、ページの置き場所の位置を毎フレーム測り、スクロールする要素の上端から `top_offset + 番号 × stack_offset` の所で止まるように、ページを下へずらして描く。ページの列の下端を越えては動かない（sticky と同じ）。スクロールする要素は `ScrollHandle` で受ける。止まる位置は、その要素の枠線の外側から測る。
- `rounded`・`shadow`・`border` は、EasyUI では宣言だけで描かれない。ここでは説明どおりに描く: 上の角を `rounded-t-3xl` で丸め、Tailwind の `shadow-2xl` を上向きにした影を付け、上の縁に `white/10` の 1px の線を引く。
- `pageHeight` は CSS の文字列の代わりに px で受け、既定はウィンドウの高さ（`100vh`）。
- `tracking-widest`・`tracking-tight`（字の間隔）は無い。`className` は無い。

### Glass Navbar（`glass-navbar`）

型: `GlassNavbar`・`GlassNavbarVariant`・`NavItem`

- リンク（`<a href>`・`brandHref`・`target="_blank"`）の代わりに、押されたリンクの `href` を `GlassNavbar::on_navigate` に渡す。
- `sticky` は、`GlassNavbar::scroll` に渡したスクロールする要素の上端で止まるように、毎フレーム位置をずらす（親の下端では止まらない）。止まったヘッダーは、後ろの要素より上に描くため（`z-50`）、ウィンドウの最後に、スクロールする要素の範囲で切り取って描く。そのため Tab で移る順も、ページのほかの要素の後になる。スクロールする要素を渡さないときは動かない。
- hover と今の項目の背景が動く `layoutId` は、項目の位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- 項目の `icon`（ReactNode）は `IconName` で受け、項目の文字の色で塗る。
- 狭い画面のメニューの `height: auto` への動きは、中身の高さを測って高さを動かす。開いている間に背景のスクロールを止める（`body` の `overflow: hidden`）動きは無い。
- `md:`（768px）・`sm:`（640px）は、ウィンドウの幅で分ける。640px 以上 768px 未満でメニューを開いたときは、`cta` をメニューの中に出さない（GPUI では 1 つの要素を 2 か所に描けない）。
- `backdrop-blur-md`・`tracking-tight` と `aria-*`・`className` は無い。

### Sidebar（`sidebar`）

型: `Sidebar`・`SidebarSection`・`SidebarItem`・`SidebarChild`・`SidebarTrigger`

- 項目の `icon`（ReactNode）は `IconName` で受け、項目の文字の色で 18px に描く。
- `header`・`footer` は、畳まれているかを受け取って要素を返す関数で受ける（`useSidebar` の代わり）。EasyUI は、畳まれているとき `header` の 2 つ目からの子を CSS で隠すが、GPUI では子を選んで隠せないので、関数の側で出し分ける。
- `className` は `Styled` で受け、広い画面の `aside` に足す。
- `md:`（768px）は、ウィンドウの幅で分ける。
- 今の項目の背景・子の点（`layoutId`）と hover の背景は、項目の位置を毎フレーム測って動かす。hover の背景は、hover したときの位置ではなく、その項目の今の位置へ動く。
- 狭い画面の引き出しを左へドラッグして閉じる動き（framer-motion の `drag`）は、マウスの位置を追って写す（3px 動いてから追い、`dragElastic` 0.5 で半分だけ動き、離したときに 80px より左か 400px/s より速く左へ動いていれば閉じ、そうでなければ spring 200/40 で戻る）。開いている間に背景のスクロールを止める動き（`body` の `overflow: hidden`）と、`backdrop-blur-[2px]` は無い。引き出しはウィンドウの最後に描くので、Tab で引き出しの項目へ移る順も、ページのほかの要素の後になる（EasyUI は `aside` のすぐ後）。
- ⌘B / Ctrl+B と Esc は、フォーカスの場所によらず受け取る（GPUI の `observe_keystrokes`）。
- `tabular-nums`・`aria-*` は無い。

### Gooey Menu（`gooey-menu`）

型: `GooeyMenu`・`GooeyMenuAlign`・`GooeyOptionColor`

- trigger の pill と落ちる panel を、SVG のフィルター（`feGaussianBlur` と `feColorMatrix` で、近い 2 つの形を液体のようにつなぐ）で描く代わりに、canvas に角の丸い 2 つの四角を描き、2 つの間が 0.95σ（σ はフィルターの `stdDeviation`）より狭い間は、間をくびれた形でつなぐ。くびれは間が広がるほど細くなる。フィルターで形の縁が少し内側に寄り、角が丸まる見た目は無い。
- panel の `scaleX`・`scaleY` は、大きさを掛けた四角として描く（CSS と同じく、角の丸みにも掛ける）。
- `trigger`（ReactNode）を渡したときの `triggerClassName`・`triggerStyle` は、渡す要素の側で大きさと余白を決める。pill の角の丸み（EasyUI は trigger の `border-radius` を測る）は `GooeyMenu::trigger_radius` で渡す。trigger の大きさを測るまでの最初のフレームは、pill と panel を描かない。
- `optionClassName` は、項目ごとの文字の色と hover の色を返す `GooeyMenu::option_color` で受ける。
- 外を押すと閉じる動きは、ウィンドウのマウスを押す出来事で受ける。
- `tracking-[0.1px]`・`useReducedMotion`・`aria-*` と、`className`・`style`・`triggerLabel` は無い。

### Morphing Mega Menu（`morphing-mega-menu`）

型: `MorphingMegaMenu`・`MegaMenuItem`・`MenuLink`・`MenuIcon`

- panel が閉じるときの `scale` 0.97（開くときは 0.97 から 1）は無く、opacity だけで出入りする。trigger を押したときの `active:scale-[0.97]` も無い。
- 中身が入れ替わるときの `filter: blur(2px)` は無い（opacity と x だけ）。
- 45° 回した四角の矢印は、canvas にひし形として描く（上の 2 辺に線を引き、上の角を丸める）。
- panel と矢印は、後ろの要素より上に描くため（`z-50`・`z-20`）、ウィンドウの最後に描く。
- 選んでいない中身は、選んでいる中身の後ろに描き、マウスの出来事を受けない。閉じきった panel は大きさを 0 にして、マウスの出来事を受けない（閉じる途中の 0.12 秒は受ける）。
- リンク（`href`）の代わりに、中身の無い項目を押すと `MorphingMegaMenu::on_navigate` にその `href` を渡す。`MenuLink` は `MenuLink::on_click` で受ける。
- `MenuLink` のアイコン（EasyUI の部品の中の SVG の path）は、同じ path の SVG を画像として描く。
- panel をウィンドウの最後に描くので、Tab で panel のリンクへ移る順も、ページのほかの要素の後になる（EasyUI は trigger の並びのすぐ後）。
- 選んでいない中身と閉じた panel の中身（`inert`）は、消えきるまでの 0.18 秒（閉じるときは 0.12 秒）は Tab で止まる。消えきった後は描かず、Tab で止まらない。
- メニューの中の、フォーカスを取らない所を押しても閉じない（EasyUI はフォーカスが body へ移って閉じる）。
- `sm:`（640px）は、ウィンドウの幅で分ける。`className` と `useReducedMotion`・`aria-*` は無い。

### Dynamic Island（`dynamic-island`）

型: `DynamicIsland`・`DynamicIslandState`・`DynamicIslandSocialItem`・`DynamicIslandSocialPlatform`・`DynamicIslandMetadataItem`

- 島の `layout` の動き（framer-motion は大きさを `scale` で動かすので、中身も伸び縮みする）は、島の幅と高さそのものを spring で動かす（中身は伸び縮みしない）。中身は島の中央に置き、島の外は切り取る。
- 中身の出入りの `scale`（0.95・0.98）は無く、opacity だけで出入りする。出ていく中身（`mode="popLayout"`）は、島の中央に重ねて置く。ボタンの `active:scale-95` も無い。
- avatar の `layoutId` は、中身の中の avatar の場所を毎フレーム測り、島の上に描いた avatar をそこへ spring で動かす。中の人のアイコンは、avatar の大きさの半分で描く（framer-motion では avatar と一緒に伸び縮みする）。
- `avatar` の画像は GPUI の `ImageSource` で受ける。`children`・`profileContent`・`shareContent`（ReactNode）は要素で受ける。
- リンク（`<a href>`）の代わりに、押されたリンクの `href` を `DynamicIsland::on_navigate` に渡す。`socials` のオブジェクトの形は無く、`DynamicIslandSocialItem` の並びで受ける。
- GitHub・X・LinkedIn・Instagram のアイコン（部品の中の SVG）は、同じ SVG を画像として描き、hover の色は 2 つの色の画像を重ねて移す。
- `title` の tooltip、`backdrop-blur-md`・`tracking-tight`・`aria-*`、`useReducedMotion`、`className`・`idPrefix` は無い。`sm:`（640px）は、ウィンドウの幅で分ける。

### Product Tour（`product-tour`）

型: `ProductTour`・`TourStep`・`TourTarget`・`TourPlacement`・`TourCloseReason`

- step の `target`（CSS の selector か要素を返す関数）の代わりに、対象の要素の子に `TourTarget` を置き、その名前を `TourStep::target` に渡す。`TourTarget` は、置かれた要素の位置を毎フレーム記録する。対象の角の丸み（EasyUI は `border-top-left-radius` を読む）は `TourTarget::radius` で渡す。
- 対象が見えないときに見える所までスクロールする動き（`scrollIntoView`、step の `scroll`）と、対象が現れるまで待つ動きは無い。まだ描かれていない対象の step は、対象の無い step と同じく画面の中央に出す。
- 暗い幕と穴（SVG の `mask`）は、canvas に、画面の四角と穴の角の丸い四角を 1 つの形（even-odd）として塗る。
- 幕はページを覆ってマウスとスクロールを受け取らせない（EasyUI は `wheel`・`touchmove` を止める）。
- カードの `scale` 0.96 と、中身の入れ替わりの `filter: blur(3px)` は無い。ボタンの `active:scale-[0.97]` も無い。
- `env(safe-area-inset-bottom)`・`useReducedMotion`・`tabular-nums`・`aria-*` は無い。
- `sm:`・`max-sm:`（640px）は、ウィンドウの幅で分ける。
