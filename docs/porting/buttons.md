# buttons 群の報告

buttons 群の 21 部品を、EasyUI の値（props と既定値・variant・size・状態・色・余白・角丸・影・アニメーション）を写して作りました。部品ごとに gallery のページを、EasyUI の docs の見本（`docs/detail/demos/items/<slug>.demo.tsx`、inline のものは `docs/detail/demos/<slug>.demo.tsx`）と同じ中身で作りました。

そのあと、キーボードでの操作とフォーカスの枠を EasyUI と同じにしました（「キーボードとフォーカス」の節）。共通の部分（`focus`・`motion`・`tailwind`・`theme`・`icon`・`button`・`lib.rs`・gallery の `main.rs` と `pages/mod.rs`）は、この段では変えていません。

## 統合する側に頼みたいこと

### 1. `IconName` に Lucide のアイコンを 7 つ足す

Morphing Icon の見本（`morphing-icon.demo.tsx`）が使う次の 7 つが、`src/icon_names.rs` にありません。gallery の `examples/gallery/pages/morphing_icon.rs` では、いまある近いアイコンで代えています。足したら、そのページの `ACTIONS` と CTA のアイコンを元の名前に戻してください。

| 見本のアイコン | gallery で代えたアイコン |
|---|---|
| `Bookmark` | `Save` |
| `BookmarkCheck` | `Check` |
| `Volume2` | `Music` |
| `VolumeX` | `X` |
| `Sun` | `Sparkles` |
| `Moon` | `Clock` |
| `Play` | `Film` |

`Pause`・`Lock`・`Unlock`（`LockOpen`）は、もともとあります。

### 2. gallery で URL の画像を読めるようにする（入れた）

Avatar Stack の見本は、unsplash の URL の写真を使います。統合で、gallery の `main.rs` に、システムの `curl` で取る HTTP の client（`examples/gallery/http.rs`）を渡しました。gallery は写真を出します。HTTP の client を渡さないアプリでは、部品は頭文字（`Elena` なら `E`）を出します。

### 3. `focus` に足してほしいもの

部品の側で代わりの処理を書いたもの、書けなかったものです。

- **マウスでフォーカスしたあとのキー**: Chrome は、マウスでフォーカスした要素でも、そのあとキーを押すと `:focus-visible` を当てます。`focus::is_focus_visible` は、Tab と `focus_from_key` で移ったときだけ真なので、この場合に枠が出ません。キーを押したら、フォーカスのある要素を「キーで移った」と記録する処理を、gallery の一番外の `on_key_down` か `focus` に足してください。
- **Tab の並びと `deferred`**: GPUI の Tab の並びは描く順で決まり、`deferred` の要素は最後に入ります。OriginDropdown は、trigger と項目の `on_key_down` で Tab を受けて、ブラウザーの順（trigger・項目・次の要素）に移しています。Split Button の menu の項目は、Tab で止めていません。`deferred` の中の tab stop を、描いた場所の順に入れる仕組みがあれば、どちらも代わりの処理が要らなくなります。
- **disabled になった要素のフォーカス**: ブラウザーは、フォーカスのある `<button>` が disabled になるとフォーカスを外します。GPUI で描かれない handle にフォーカスを移すと、キーが dispatch tree の根に送られ、gallery の一番外の Tab が届かないおそれがあります。このため Morphing Button と Drag to Confirm は、フォーカスを持ったまま枠を消し、キーを無視しています。フォーカスを外したあとも Tab が次の要素へ移る関数があれば、そちらに換えられます。
- **Enter の click の時**: ブラウザーの `<button>` は、Enter を押したときに click を起こします。GPUI の div は、Enter を離したときに起こします（Space はどちらも離したとき）。部品の側では変えていません。
- **`focus_visible`・`outline` を crate の外へ**: `focus::focus_visible` と `focus::outline` は `pub(crate)` なので、gallery のページが自分で作ったボタン（Rainbow Button の variant の切り替え、Badge の数を増やすボタンなど）に枠を描けません。この段では、gallery の見本のボタンは変えていません（Tab で止まりません）。
- **枠線のある要素の外の枠**: GPUI は `absolute` の子を親の枠線の内側に置くので、`focus::outline` を枠線のある要素の子にすると、枠線の幅だけ内側に描かれます。部品の側では `pressable::border_box` の層に入れて、外へずらしています。

### Button について

この群の部品は、どれも中で `egpui::Button` を使っていません。見た目と動きが部品ごとに違い、`Button` の variant では写せないからです。`button` で直したいところは見つかっていません。

## キーボードとフォーカス

部品ごとに、次の 3 つを EasyUI とブラウザーに合わせました。

- **Tab で止まる要素**: 元の `<button>`（disabled でないもの）と `tabIndex` が 0 の要素を、元と同じ順で tab stop にしました。`tabIndex={-1}`（SpringSelect の一覧）は、クリックでだけフォーカスを取ります。disabled の `<button>` は、Tab でもクリックでもフォーカスを取りません（mouse down で `prevent_default` します）。
- **フォーカスの枠**: 元の class と `src/styles/index.css` の決まりのとおりに描きました。`.focus-ring`（1px の `accent-ring` を 1px 外）、`:where(button, [tabindex]):focus-visible`（2px の `indicator-active` を 2px 外。部品の `outline-none` より強く、`focus-visible:outline-none` より弱い）、Tailwind の `ring-*`（`box-shadow 0 0 0 Npx`）です。枠が `transition` で動く部品は、動く中身（`transition-colors` なら色だけ、`transition-all` なら幅と offset も、`transition-shadow` なら ring）を写しました。色は、元の文字の色（`currentColor`）から動きます。
- **キーの操作**: ブラウザーが `<button>` に付ける操作（Enter と Space で click。Space を押している間は `:active`）と、framer-motion が Enter を押している間を `whileTap` とみなす動きを写しました。元のソースの `onKeyDown`（Split Button・Drag to Confirm・Liquid Toggle・Torque Dial・SpringSelect・Branching Submenu）と、`document` の Escape（SpringSelect・OriginDropdown。`cx.observe_keystrokes` で受けます）も写しました。

## 群の中で共通にした部分: `src/pressable.rs`

いくつもの部品が使う処理を、`src/pressable.rs` に置きました。`lib.rs` には `mod pressable;`（crate の外には出さない）で足してあります。名前は、ほかの群の共通の部分とぶつからないように選びました。ほかの群に同じ働きのものがあれば、統合する側でまとめてください。

- `child_id`: 部品の id から、中の状態の key を作る
- `pointer`・`track_pointer`: hover と押している間の状態を `use_keyed_state` に持つ
- `scaled`・`scaled_xy`: 親を満たす `absolute` の層を、中心を保って縮める（`scale` の代わり）
- `bounds`・`measure`・`local`: 要素の位置を `canvas` の prepaint で測る
- `follow_pointer`: 押したまま動かす間、ウィンドウのどこでのマウスの動きと離した操作も受ける（EasyUI が `window` に付ける `pointermove`・`pointerup`）
- `paint_ring`: 角丸の枠を細かく分け、それぞれを位置で決めた色で塗る（Neon Edge Button と Rainbow Button の縁）
- `focus_handle`: 部品の id から作った key で、フォーカスの handle を `use_keyed_state` に持つ
- `key_press`・`track_key_press`（`TAP_KEYS`・`ACTIVE_KEYS`・`CLICK_KEYS`）: フォーカスのある要素でキーを押している間の状態を持つ（`whileTap` と `:active`）
- `css_outline`・`css_ring`（`OutlineTransition`）: CSS の outline と ring を、`transition` の動きつきで描く
- `border_box`: 枠線のある親の、枠線の外までを覆う `absolute` の層

## 決めたこと

`AGENTS.md` から決まらなかったところは、次のように決めました。

- **`scale` の代わり**: 大きさを変える動きは、地・枠・影とフォーカスの枠を描く `absolute` の層（`pressable::scaled`）に掛け、文字とアイコンの大きさは変えていません。文字の大きさまで変えると、文字の折り返しと幅が毎フレーム変わるからです。例外として、Book Call Button と、Avatar Stack の丸と名札は、文字も含めて大きさが変わって見える部品なので、文字の大きさも変えています。
- **Entity にした部品**: キー操作を EasyUI が自分で受けている部品は、`AGENTS.md` のとおり `Entity`（`Render`）にしました。Split Button・Drag to Confirm・Liquid Toggle・Torque Dial・SpringSelect・Branching Submenu です。OriginDropdown は、trigger と menu の中身を子として受けるので、`RenderOnce` にして、フォーカスの handle を `use_keyed_state` に持たせました。
- **Entity の値**: Entity は描くたびに props を渡し直せないので、値を Entity の中に持ち、親が持つときは `set_value`・`set_confirmed` で書き換える形にしました。
- **フォーカスの消え方**: フォーカスのある要素が消えると（menu が閉じる、submenu が入れ替わる）、ブラウザーではフォーカスが外れ、次の Tab は消えた要素のあった場所から進みます。OriginDropdown と Branching Submenu は、その場所に置いた Tab で止まらない要素にフォーカスを移して、同じ順に進むようにしました。
- **`prefers-reduced-motion`**: どの部品にも付けていません（`Button` と同じです）。部品ごとの節には、目立つところだけ書いています。
- **gallery での確かめ方**: クリックや hover が要る動き（打つ・開く・閉じる・入れ替わる）は、一時的に最初からその状態になるように変えて 5 秒動かし、元に戻してから commit しました。

## 部品ごと

### Book Call Button

- モジュール: `src/book_call_button.rs`、gallery: `examples/gallery/pages/book_call_button.rs`（`-- book-call-button`）
- 型: `BookCallButton`

EasyUI との違い:

- framer-motion の `scale`（hover の 1.01 と押した 0.975）は、ボタンの中のすべての長さ（カプセルの位置・文字の大きさ・
  アイコン・フォーカスの枠）に掛けて、中心を保って大きさを変えています
- 電話のアイコンの `scale` と `rotate` は、`canvas` で点を回して描いています
- 文字の `tracking-[-0.045em]`（字の間を詰める）は、GPUI に無いので付けていません
- 根の `box-shadow: inset 0 0 0 3px #111` は、EasyUI でも上に重なる黒い層に隠れて見えないので、描いていません
- `prefers-reduced-motion` はありません

### Liquid Ripple Button

- モジュール: `src/liquid_ripple_button.rs`、gallery: `examples/gallery/pages/liquid_ripple_button.rs`（`-- liquid-ripple-button`）
- 型: `LiquidRippleButton`・`LiquidRippleButtonVariant`

EasyUI との違い:

- hover の 1.02 倍と押したときの 0.97 倍は、地・枠・影・波・波紋・フォーカスの枠に掛けて中心を保って大きさを変え、
  文字とアイコンの大きさは変えていません
- 水面の光る線の 3 色のグラデーション（透明・`cyan-300/80`・透明）は、2 色のグラデーションを左右に 2 つ並べて
  描いています
- 文字の `drop-shadow-sm` と `tracking-tight` は、GPUI に無いので付けていません
- `prefers-reduced-motion`（波と波紋を出さない）はありません

### Magnetic Button

- モジュール: `src/magnetic_button.rs`、gallery: `examples/gallery/pages/magnetic_button.rs`（`-- magnetic-button`）
- 型: `MagneticButton`・`MagneticButtonVariant`・`MagneticButtonSize`

EasyUI との違い:

- 引き寄せる動き（`x`・`y`）は、`relative()` の `left`・`top` を動かしています
- 押したときの 0.96 倍は、地・枠・影・フォーカスの枠に掛けて中心を保って大きさを変え、中身の大きさは変えていません
- hover の光り（`blur-sm` の掛かった 3 色のグラデーション）は、ぼかさずに、2 色のグラデーションを左右に 2 つ並べて
  描いています

### Morphing Button

- モジュール: `src/morphing_button.rs`、gallery: `examples/gallery/pages/morphing_button.rs`（`-- morphing-button`）
- 型: `MorphingButton`・`MorphingButtonStatus`・`MorphingButtonVariant`

EasyUI との違い:

- 押したときの 0.97 倍は、地・枠・影・フォーカスの枠に掛けて中心を保って大きさを変え、中身の大きさは変えていません
- 成功と失敗の中身が出入りするときの `scale`（0.8 倍から）は、ボタンの幅が動かないように付けず、opacity だけで
  出入りさせています
- 中身の上下の動き（`y`）は、`relative()` の `top` を動かしています
- フォーカスのあるボタンが読み込み中（disabled）になると、ブラウザーはフォーカスを外します。ここではボタンが
  フォーカスを持ったまま枠を消し、キーを受けなくなります。次の Tab は、ブラウザーと同じくボタンの次へ移ります

### Neon Edge Button

- モジュール: `src/neon_edge_button.rs`、gallery: `examples/gallery/pages/neon_edge_button.rs`（`-- neon-edge-button`）
- 型: `NeonEdgeButton`

EasyUI との違い:

- 縁を回る光（回転する `conic-gradient`）は、`canvas` で 1px の角丸の枠を細かく分け、それぞれをボタンの中心から
  見た角度の色で塗って描いています
- 押したときの 0.98 倍（`active:scale`）は、縁・地・フォーカスの枠に掛けて中心を保って大きさを変え、中身の大きさは
  変えていません
- `prefers-reduced-motion`（光を止めて薄くする）はありません

### PressButton

- モジュール: `src/press_button.rs`、gallery: `examples/gallery/pages/press_button.rs`（`-- press-button`）
- 型: `PressButton`・`PressButtonVariant`・`PressButtonSize`

EasyUI との違い:

- 押したときに横と縦で違う倍率に縮む動き（`scaleX`・`scaleY` と `whileTap` の `scale: 0.97`）は、地・枠・フォーカスの
  枠に掛けて中心を保って大きさを変え、中身の大きさは変えていません

### Rainbow Button

- モジュール: `src/rainbow_button.rs`、gallery: `examples/gallery/pages/rainbow_button.rs`（`-- rainbow-button`）
- 型: `RainbowButton`・`RainbowButtonVariant`・`RainbowButtonSize`

EasyUI との違い:

- 縁を流れる 5 色のグラデーション（`background-size: 200%` の `background-position` を動かすもの）は、`canvas` で縁を
  細かく分け、それぞれをその位置の色で塗って描いています
- 下の光り（`blur(12px)` の掛かったグラデーション）は、横に 16 に分けた帯の `BoxShadow` の blur で描いています
- hover の `brightness-110` は、描く色の明るさを 1.1 倍にしています
- 押したときの 0.98 倍（`active:scale`）は、地・縁・光り・フォーカスの輪と枠に掛けて中心を保って大きさを変え、
  中身の大きさは変えていません
- `asChild`（子の要素にボタンの見た目を移す）は、GPUI では子の要素の型が決まらないので、ありません
- `prefers-reduced-motion` はありません

### Typewriter Button

- モジュール: `src/typewriter_button.rs`、gallery: `examples/gallery/pages/typewriter_button.rs`（`-- typewriter-button`）
- 型: `TypewriterButton`・`TypewriterButtonVariant`

EasyUI との違い:

- 1 文字ごとに鳴らすタイプライターの音（`soundEnabled`・`soundVolume`、Web Audio で作る音）は、GPUI に音を出す
  仕組みが無いので、ありません
- hover の 1.02 倍と押したときの 0.97 倍は、地・枠・影・フォーカスの輪に掛けて中心を保って大きさを変え、文字の
  大きさは変えていません。hover で 1px 上がる動き（`y: -1`）は、`relative()` の `top` を動かしています

### Split Button

- モジュール: `src/split_button.rs`、gallery: `examples/gallery/pages/split_button.rs`（`-- split-button`）
- 型: `SplitButton`（Entity）・`SplitButtonOption`・`SplitButtonSize`・`SplitButtonVariant`

EasyUI との違い:

- フォーカスとキー操作（menu の上下・Home・End・Enter・Space・Escape・Tab）のために、`Entity`（`Render`）です。
  `cx.new(|cx| SplitButton::new("Deploy", cx).options(…))` で作ります
- menu で Tab を押すと、EasyUI では menu が閉じる途中の最初の項目にフォーカスが移り、menu が消えるとフォーカスが
  外れます（次の Tab は Split Button の次の要素へ移ります）。ここでは、すぐに Split Button の次の要素へ移します。
  menu の項目は Tab で止まりません（GPUI は menu を最後に描くので、項目が Tab の並びの最後に入るからです）
- menu の項目のアイコン（EasyUI の `icon` は ReactNode）は、`IconName` で受けます
- menu の `scale`（0.96 倍から、右上を中心に）は、menu の地・枠・影に掛け、項目の大きさは変えていません。上下の
  動き（`y`）は `relative()` の `top` を動かしています
- 押したときの 0.98 倍（`active:scale`）は、それぞれのボタンの地とフォーカスの輪に掛け、中身の大きさは変えていません
- ボタンの影（`shadow-*`）は、EasyUI でもボタンを包む `overflow-hidden` に切られてほとんど見えないので、描いて
  いません
- `prefers-reduced-motion` はありません

### Drag to Confirm

- モジュール: `src/drag_to_confirm.rs`、gallery: `examples/gallery/pages/drag_to_confirm.rs`（`-- drag-to-confirm`）
- 型: `DragToConfirm`（Entity）・`DragConfirmActionType`・`DragConfirmVariant`・`DragConfirmSize`

EasyUI との違い:

- つまみにフォーカスして Enter・Space・→ で確定するために、`Entity`（`Render`）です。
  `cx.new(|cx| DragToConfirm::new(cx).label(…))` で作ります
- `icon`・`confirmedIcon`（EasyUI では ReactNode）は、`IconName` で受けます
- 確定したときの振動（`haptic`、`navigator.vibrate`）は、GPUI に無いので、ありません
- つまみの `whileDrag` の 1.04 倍と `whileTap` の 0.96 倍、確定の文字の 0.94 倍からの出方は、つまみの地と枠、
  文字の opacity で表し、アイコンと文字の大きさは変えていません（確定のアイコンは `Icon::scale` で 0 倍から出ます）
- 溝の内側の影（`shadow-[inset_…]`）は、GPUI に内側の影が無いので、描いていません
- 画面の読み上げ用の隠れたボタン（`sr-only`）は、1px の見えない要素で、つまみの次に Tab で止まり、Enter と Space で
  確定します。フォーカスのある隠れたボタンが確定で disabled になると、ブラウザーはフォーカスを外します。ここでは
  フォーカスを持ったままキーを受けなくなり、次の Tab はブラウザーと同じくその次へ移ります

### Liquid Toggle

- モジュール: `src/liquid_toggle.rs`、gallery: `examples/gallery/pages/liquid_toggle.rs`（`-- liquid-toggle`）
- 型: `LiquidToggle`（Entity）

EasyUI との違い:

- フォーカスとキー操作（Space・Enter・矢印）のために、`Entity`（`Render`）です。
  `cx.new(|cx| LiquidToggle::new(cx).width(88.).height(44.))` で作ります
- 塊の放射状のグラデーション（`radialGradient`、中心 35%・35%、半径 85%、opacity 1 から 0.75）は、GPUI に無いので、
  塊を中心のほうへ縮めた形を 6 枚重ねて、中心ほど濃くしています
- 動いている間に塊を伸ばす量は、EasyUI と同じく 1 フレーム（GPUI では描く 1 回）の進みの 6 倍です
  （群 merge-input で、1 フレームを 60 分の 1 秒とする形から換えました）
- `offLabel`・`onLabel` は読み上げ用の名前で、画面に出ないので、ありません
- `prefers-reduced-motion` はありません

### StretchSwitch

- モジュール: `src/stretch_switch.rs`、gallery: `examples/gallery/pages/stretch_switch.rs`（`-- stretch-switch`）
- 型: `StretchSwitch`

EasyUI との違い:

- 押している間の横 1.18 倍・縦 0.86 倍は、つまみの中心を保って幅と高さを変えています

### Torque Dial

- モジュール: `src/torque_dial.rs`、gallery: `examples/gallery/pages/torque_dial.rs`（`-- torque-dial`）
- 型: `TorqueDial`（Entity）

EasyUI との違い:

- フォーカスとキー操作（矢印・Home・End）のために、`Entity`（`Render`）です。
  `cx.new(|cx| TorqueDial::new(48., cx).unit("%"))` で作ります
- EasyUI の `value` は親だけが持ち、`onChange` で親が書き換えます。ここではダイアルが値を持ち、回すと自分の値を
  変えてから `TorqueDial::on_change` で知らせます。親は `TorqueDial::set_value` で書き換えられます
- 手を離したあとの惰性は、EasyUI と同じく描くたびに 0.92 倍に弱めます
  （群 merge-input で、60 分の 1 秒ごとに弱める形から換えました）
- 目盛りの弧とつまみの印は `canvas` で描いています。印の小さな影（`shadow-xs`）はありません

### SpringSelect

- モジュール: `src/spring_select.rs`、gallery: `examples/gallery/pages/spring_select.rs`（`-- spring-select`）
- 型: `SpringSelect`（Entity）・`SpringSelectOption`

EasyUI との違い:

- フォーカスとキー操作（↓・↑・Enter・Space・Escape）のために、`Entity`（`Render`）です。
  `cx.new(|cx| SpringSelect::new(cx).options(…))` で作ります
- 一覧の `scale`（0.98 倍から）は、一覧の地・枠・影に掛け、項目の大きさは変えていません。上下の動き（`y`）は
  上の余白を動かしています
- 選んでいる値を親が持つときは、`SpringSelect::value` で渡し、`SpringSelect::set_value` で書き換えます

### OriginDropdown

- モジュール: `src/origin_dropdown.rs`、gallery: `examples/gallery/pages/origin_dropdown.rs`（`-- origin-dropdown`）
- 型: `OriginDropdown`・`OriginDropdownItem`・`DropdownSide`

EasyUI との違い:

- GPUI は menu を最後に描くので、menu の項目は Tab の並びの最後に入ります。trigger と項目が Tab を受けて、
  ブラウザーと同じく trigger・項目・その次の要素の順に移します。次の要素から Shift+Tab で戻ると、最後の項目を
  飛ばして trigger に移ります
- フォーカスのある項目が menu ごと消えると、ブラウザーではフォーカスが外れます。ここでは trigger の後ろにある、
  Tab で止まらない要素にフォーカスを移します。次の Tab と Shift+Tab は、ブラウザーと同じく、Origin Dropdown の
  次の要素と trigger へ移ります
- 項目の `icon`（EasyUI では ReactNode）は、`IconName` で受けます
- menu の `scale`（0.96 倍から）は、menu の地・枠・影に掛け、項目の大きさは変えていません。出てくる向きの動き
  （`x`・`y`）は余白を動かしています
- EasyUI の左右の `origin-right-top`・`origin-left-top` は Tailwind に無い名前で効かず、ブラウザでは中心から
  大きくなります。ここでも左右は中心からにしています

### Branching Submenu

- モジュール: `src/branching_submenu.rs`、gallery: `examples/gallery/pages/branching_submenu.rs`（`-- branching-submenu`）
- 型: `BranchingSubmenu`（Entity）・`BranchingSubmenuItem`・`BranchingSubmenuChild`

EasyUI との違い:

- フォーカスとキー操作（↓・↑・→・Enter・Escape）のために、`Entity`（`Render`）です。
  `cx.new(BranchingSubmenu::new)` で作ります
- フォーカスのある右の項目が消えると（Escape で閉じたときや、左の項目にマウスを載せたとき）、ブラウザーでは
  フォーカスが外れます。ここでは部品の最後にある、Tab で止まらない要素にフォーカスを移し、キーを無視します。
  次の Tab と Shift+Tab は、ブラウザーと同じく、部品の次の要素と左の最後の項目へ移ります
- 選んだ項目の下地（framer-motion の `layoutId` で項目から項目へ動く）は、左の列の上に 1 枚置き、項目の位置と高さを
  測って `top` と `height` を springMorph で動かしています
- 右の枠の大きさの変化（`layout`）は、中身の高さを測って、枠の高さを springGentle で動かしています。外枠の位置の
  変化（`layout="position"`）はありません
- 右の中身が入れ替わるときの 0.98 倍（`scale`）は、文字の大きさを変えずに、opacity と上下の動きだけにしています
- `label`（読み上げ用の名前）は画面に出ないので、ありません
- `prefers-reduced-motion` はありません

### Morphing Icon

- モジュール: `src/morphing_icon.rs`、gallery: `examples/gallery/pages/morphing_icon.rs`（`-- morphing-icon`）
- 型: `MorphingIcon`

EasyUI との違い:

- `from`・`to`（EasyUI では ReactNode）は、`Icon` で受けます。回して縮める動き（`rotate`・`scale`）を
  GPUI でできるのが svg だけだからです

### Badge

- モジュール: `src/badge.rs`、gallery: `examples/gallery/pages/badge.rs`（`-- badge`）
- 型: `Badge`・`BadgeVariant`・`BadgeTone`

EasyUI との違い:

- EasyUI は children が文字か数のときだけ、変わると上下に入れ替えます。ここでは、入れ替える文字は
  `Badge::text` で、入れ替えない中身は `child` で渡します
- 数字の幅をそろえる `tabular-nums` はありません
- 点の `animate-ping` の 2 倍は、点の中心を保って幅と高さを変えています

### Avatar Stack

- モジュール: `src/avatar_stack.rs`、gallery: `examples/gallery/pages/avatar_stack.rs`（`-- avatar-stack`）
- 型: `AvatarStack`・`AvatarStackItem`・`AvatarStackSize`・`AvatarStackOverlap`

EasyUI との違い:

- 重なりの順（`z-index`）を描く順で表すために、丸は `absolute` で横に並べています。並びの幅は、丸の数と大きさと
  重なりから決めています
- hover した丸の 1.25 倍は、丸の中心を保って幅・高さと頭文字の大きさを変えています。名札の 0.85 倍からの出方も、
  名札の大きさと文字の大きさを変えています
- 名札の下の三角（`rotate-45` の四角）は `canvas` で描いています
- `src` の画像は GPUI の `img` で読みます。URL の画像は、アプリに HTTP の client があるときに読めます。読めない
  間は頭文字を出します

### Alert

- モジュール: `src/alert.rs`、gallery: `examples/gallery/pages/alert.rs`（`-- alert`）
- 型: `Alert`・`AlertTitle`・`AlertDescription`・`AlertTone`

EasyUI との違い:

- `icon`（EasyUI では ReactNode か `false`）は、`IconName` で受け、`Alert::no_icon` で消します
- 閉じるときに高さを 0 にする動き（`height: "auto"` から 0）は、前のフレームで測った高さから縮めています
- 閉じる button を押したときの 0.95 倍は、button の地とフォーカスの輪と枠に掛け、× の大きさは変えていません

### Skeleton

- モジュール: `src/skeleton.rs`、gallery: `examples/gallery/pages/skeleton.rs`（`-- skeleton`）
- 型: `Skeleton`・`SkeletonText`・`SkeletonAvatar`・`SkeletonReveal`

EasyUI との違い:

- 大きさと形は、EasyUI の `className` のかわりに、`Skeleton` の `Styled` のメソッド（`h_4()`・`rounded_full()`
  など）で決めます
- 光の帯（透明・白・透明の 3 色のグラデーション）は、GPUI のグラデーションが 2 色なので、左右の半分に分けて
  `canvas` で描いています。角丸の内側だけに出すように、半分ずつ角丸の四角として塗り、帯の中央で切っています
- `SkeletonReveal` の中身が出るときのぼかし（`blur(4px)` から）はありません。opacity と上下の動きだけです

## 見本との見た目の比較

21 部品のページを gallery で写し（`EGPUI_SHOT`、暗い色と明るい色）、easyui.site の見本を Claude in Chrome で開いて、`getBoundingClientRect()`・`getComputedStyle()` の値と、写した画像の画素の位置と色を比べました。見本は、`prefers-reduced-motion` を偽にした window で開いています（この Chrome は reduce が真で、見本が動きの無い形で出るため）。

比べたこと:

- 止まった形（置き方・大きさ・色・字・枠・角・影・アイコン）: 21 部品のすべて
- 開いた形・入れた形: Split Button・Spring Select・Origin Dropdown のメニュー、Liquid Toggle の入れた形、Skeleton の読み込み中の形、Avatar Stack の hover（名札と持ち上がった丸）、Press Button の hover。gallery の側は、初めの値を変えた一時的な build で写しました（commit していません）
- 動き: 終わりの形と、transition の値（spring・時間・遅延・ease）を元のソースと比べました。見本と gallery の時計をそろえられないので、動きの途中の形は画素で比べていません

数は、見本の値と gallery の値が 0.5px（画像の 1 画素）以内で同じものを「同じ」と書いています。

### 全体に残る違い

- 字の間隔: 見本の `tracking-*`（`letter-spacing` が -0.176px など）は GPUI に無く、字の入った要素の幅が見本より 1〜6px 広くなります（字の数 × その値）
- 丸い角で切ること: GPUI の `overflow_hidden` は四角で切ります。丸い角の中に収める必要のある所は、部品の中で形を合わせて描きました（Liquid Ripple Button・Avatar Stack）
- GPUI の影は要素の下も塗ります。半透明の地や地の無い要素では、影の色の分だけ中の色が変わります（Liquid Ripple Button の波紋の輪、Morphing Icon のページの帯）
- 内側の影（`shadow-inner`）は GPUI に無いので、付けていません（Avatar Stack のページの箱）

### 部品ごと

- **Book Call Button**: 同じ: 306x96、カプセル（10px 内側、36%）、`#82ff22`。直したこと・残る違い: 無し
- **Liquid Ripple Button**: 同じ: 183x48・129x48、間 12、地・枠・波の色。直したこと: 波が丸い角の外に出ていたので、丸い角の内側の形に合わせて `canvas` で描くようにしました。上半分の白い光り（sheen）が角の外に四角く出ていたので、上の角を丸めました。水面の線の影を `theme::shadow` に換えました。残る違い: 押したときの波紋の輪は四角で切られ、丸い角の外に少し出ます。輪の光り（影）は、輪の内側も塗ります
- **Magnetic Button**: 同じ: 202x52、字との間 16、色。直したこと・残る違い: 無し
- **Morphing Button**: 同じ: 147.5x38・120x38、間 12、emerald-400・rose の色。直したこと・残る違い: 無し
- **Neon Edge Button**: 同じ: 164x44、地と字の色。影のぼけ方が CSS の 2 倍でしたが、共通の部分（`theme::shadow`）で直りました。残る違い: 無し
- **PressButton**: 同じ: 127.3x40・82.5x40、間 12、色。hover（1 つ目は `opacity-90` で #dcdcdd、2 つ目は地 #1c1c1f・枠 #343438）も同じでした。直したこと・残る違い: 無し
- **Rainbow Button**: 同じ: 208.6x40・218.9x40、間 16、字の太さ 600、縁の帯。直したこと: 下の光り（`filter: blur(12px)`）を `theme::gaussian_shadow` で描くようにしました（`blur` の値は Gaussian の標準偏差です）。残る違い: 見本では光りが `z-index: -1` で、地の色の付いた親（見本の箱）の後ろに描かれて見えません。GPUI は子を親の背景の後ろに描けないので、gallery では光りが見えます
- **Typewriter Button**: 同じ: 箱 438x104、ボタン 181.5x38・174.5x38、色。直したこと・残る違い: 無し
- **Split Button**: 同じ: 121.8x40・148.5x42・119x40、間 16、red-600/90、仕切り、開いたメニューの位置（グループの右端にそろい 8px 下）・角・項目の高さ 36・色。直したこと: 開いたメニューが 160x116 で、項目が 152 幅でした（見本は 160x118、項目 150 幅）。地を absolute の要素で描いていて、枠の 1px が大きさに入っていなかったので、余白を 5px にしました
- **Drag to Confirm**: 同じ: 帯 512x46.7、舞台 512x160、溝 384x48、字 12px 500、色。直したこと・残る違い: 無し
- **Liquid Toggle**: 同じ: 88x44、地と枠、玉の radial（1 から 0.75）。入れた形も、玉の中心が左から 66px で、「ON」が玉の下から透けて見えるのが同じでした。直したこと・残る違い: 無し
- **StretchSwitch**: 同じ: 行の幅 177.2・142.8、行 34.9、間 16、スイッチ 36x20、色。直したこと・残る違い: 無し
- **Torque Dial**: 同じ: つまみ 120・85、色。直したこと: 名前の行が 15px で、箱が見本より 9px 低かった（265 と 274）ので、名前を 16px の字の行（24px）の中に置くようにしました
- **SpringSelect**: 同じ: 名前 12px 500、間 6、ボタン 384x40、開いた一覧（6px 下、384x103、地 surface）。直したこと・残る違い: 無し
- **OriginDropdown**: 同じ: ボタン 114.6x36・105.9x36、開いたメニュー（ボタンの左にそろい 8px 下、200x137.7、字の位置）。直したこと・残る違い: 無し
- **Branching Submenu**: 同じ: 576x237、項目 180x53、右の板 358x211、字の位置、色。直したこと・残る違い: 無し
- **Morphing Icon**: 同じ: 色（theme の値）。直したこと（gallery のページ）: CTA が 168x36（見本 167.1x38）、帯が 262x62（見本 272x70.5）でした。地を absolute の要素で描いていて枠の 1px が大きさに入っていなかったので、余白に足しました。帯のボタンは `inline-block` で、20px のアイコンが 16px の字の行に乗る高さ（26.5px）にしました。残る違い: 帯の地は `surface-raised/90` に `shadow-lg` を付けていて、GPUI では影が地の下も塗るので、地がわずかに暗くなります
- **Badge**: 同じ: 3 つの札（93・90.4・72.1 x24、間 12）、数の札 111.2x38、枠 544x82、色。直したこと・残る違い: 無し
- **Avatar Stack**: 同じ: 箱 512x140、丸 44（32px ずつずれる）、操作の帯、hover の名札（丸の上 36px、高さ 22）と持ち上がった丸（55px、6px 上）。直したこと: 写真が丸の上下にはみ出していました（GPUI の `ObjectFit::Cover` は画像を丸より大きな四角に描き、丸で切りません）。読んだ画像の真ん中の正方形を切り出して描くようにしました。名札の下の三角が名札から離れて丸の右上に出ていたので（canvas に `top`・`left` が無く、名札の字の後ろに置かれていた）、名札の下の真ん中に置きました。hover の `ring-2` を spread の影から `focus::outline` の枠に換えました。残る違い: ページの箱の `shadow-inner` は付けていません
- **Alert**: 同じ: 3 つの知らせ（544x76、間 12）、アイコン 16、字 14/20、閉じるボタン 28x28、Review のボタン、暗い色と明るい色の地・枠・字の色。直したこと・残る違い: 無し
- **Skeleton**: 同じ: 止まった形（ボタン、416x98 の札）と、読み込み中の形（416x104、丸 48、棒 209.3x16・314x14・194.7x14、地 neutral-800/70・neutral-200/70、光の帯の白 7%・65%）。直したこと・残る違い: 無し

### 群の部品にまとめて入れた直し

- `top`・`left` の無い `absolute` の canvas を 14 か所見つけ、`top_0().left_0()` を足しました（Split Button・Drag to Confirm・Torque Dial・SpringSelect・OriginDropdown・Branching Submenu・Alert・Skeleton と Rainbow Button のページ）。GPUI の `div` は block で並べるので、親が flex でないときは、前の子の後ろの位置に置かれ、描く位置と測る範囲（メニューの外を押したかを決める範囲など）がずれます。Torque Dial は、足す前と足した後の画像が同じでした

### 共通の部分に頼みたいこと（見た目の比較から）

- `AGENTS.md` の「GPUI 0.2.2 に無いもの」の表に、「`absolute` の要素は `top`・`left` も付ける（付けないと、block の親では前の子の後ろに置かれる）」を足すとよいと思います
- 丸い画像（`object-cover` の丸いアバターなど）は、ほかの群でも同じことが起きると思います。Avatar Stack の `square_photo`（読んだ画像の真ん中の正方形を BMP にして `img` に渡す）を共通の部分に移すと、ほかの群でも使えます
- 字の間隔・丸い角で切ること・内側の影・子を親の背景の後ろに描くことは、GPUI 0.2.2 に無いので、共通の部分でも直せないと思います。違いとして各群の報告に書くことになります

## 共通の部分をまとめたあとの比較

`feat/easyui-all` の 63deb53（共通の部分をまとめた 4 つのセッションの変更を含む）を取り込んだ build で、21 部品をもう一度 easyui.site の見本と比べました。比べたあとで d713c85（`TrackedText` の `wrap`・`truncate`）と 6b50ae3（`EGPUI_SCRIPT` の画像を別のスレッドで書く）も取り込み、字間を付けた 6 ページの画像が取り込みの前と同じであることを確かめました。群の文には、折り返す文や「…」で切る文に付いた `tracking-*` が無いので、`wrap`・`truncate` は使っていません。

比べ方:

- gallery のページは、easyui.site の Preview の欄と同じく、`min-h 440`・`p-8` の欄の真ん中に置かれるようになりました。見本の欄は 892px 幅、gallery の欄は 980px 幅なので、位置は欄の真ん中からの x と、欄の上からの y で比べました
- 見本は、`prefers-reduced-motion` を偽にした tab で開き、`requestAnimationFrame` ごとに `getBoundingClientRect()`・`getComputedStyle()` を読んで、押してからの時刻ごとの値を取りました（11 部品）
- gallery は `EGPUI_SCRIPT` で押して写しました。動きの途中は、1 回の実行で 1 枚だけ写しました。1 回の実行で続けて写すと、2 枚目からは、書いた時刻よりさらに後の形が写るためです（6b50ae3 の build でも、Liquid Toggle を 50ms と 100ms に続けて写すと、2 枚目の玉は、1 回 1 枚で写した 200〜300ms の位置まで進んでいました。2 回とも同じでした）
- gallery の画像には、書いた時刻より 55〜75ms 後の形が写りました（Liquid Toggle・StretchSwitch・Book Call Button・Alert・Badge の 5 部品で同じずれでした。load average は 8〜50）。動きの途中は、このずれを足した時刻の見本の値と比べました

### 全体に残る違い

- body の字間: easyui.site は `body`・`p` に `letter-spacing: -0.011em`（16px で -0.176px。子の文はこの px を受け継ぎます）を付けていて、EGPUI は付けていません（共通の部分の決まりで、`src/lib.rs` の crate doc にあります）。`tracking-*` の無い文の幅が字の数 × 0.176px だけ広くなり、文で幅の決まる要素が 1〜13px 広くなります。下の部品ごとの「残る違い」の幅の差は、どれもこの分です
- 字の間隔のほかに、前の比較の「全体に残る違い」（丸い角で切ること・影が下も塗ること・内側の影）はそのまま残ります

### 部品ごと

- **Book Call Button**: 同じ: カプセル（中心から -143、上から 182、110x76）、hover の動き（カプセルの幅の広がり方と字の消え方が、見本と同じ spring の曲線）。直したこと: 字の `tracking-[-0.045em]` を `TrackedText` で付けました。「Book a call」は、見本の文の範囲 -34.8〜106.7 に対して、gallery の墨が 107.5 で終わります。残る違い: 無し
- **Liquid Ripple Button**: 同じ: 2 つのボタン（183x48・129x48、上から 196）。直したこと: `tracking-tight` を、既定の文（Water Ripple）に付け、gallery のページの文は `TrackedText::new(文, -0.025)` で渡しました。GPUI の字間は子に受け継がれないので、children の文は使う側で `TrackedText` にします（doc に書きました）。残る違い: 前の比較と同じ（押したときの波紋の輪）
- **Magnetic Button**: 同じ: 高さ 52、上から 178。残る違い: 幅 204（見本 202）。body の字間の分です
- **Morphing Button**: 同じ: 4 つのボタンの高さ 38、2〜4 つ目の幅 120、間 12。残る違い: 1 つ目の幅 150（見本 147.5）。body の字間の分です
- **Neon Edge Button**: 同じ: 164x44 の位置と色。残る違い: 無し
- **PressButton**: 同じ: 位置と高さ、上から 174・226。残る違い: 幅 130・84（見本 127.3・82.5）。body の字間の分です
- **Rainbow Button**: 同じ: 操作の帯（58.7 高、上から 42.7）と舞台（280 高）。帯の地は見本でも明るい表示で `#202020` のままでした。幅は欄の幅いっぱい（gallery 916、見本 828）で、欄の幅の違いの分です。残る違い: 前の比較と同じ（下の光り）
- **Typewriter Button**: 同じ: 字の出る間隔（初めに 30ms、あとは 65ms ごと。押してから 300ms の画像で 5 字、見本も 308ms で 5 字目）、打っている間の 120 の最小の幅。残る違い: 箱 446（見本 438）、ボタン 186・178（見本 181.5・174.5）。mono の文も body の字間を受け継ぐので、その分です
- **Split Button**: 同じ: 3 つのグループの位置（Deploy 122、高さ 40・42）、開いたメニュー（160x118、グループの右端にそろい 8px 下）。開く途中の大きさと濃さも、元の spring（400・25・0.5）の見本の値と同じでした。残る違い: Save Draft 151・Delete 121（見本 148.5・119）。body の字間の分です
- **Drag to Confirm**: 同じ: 帯 512x46.7、舞台 512x160、溝の位置。直したこと: 2 つの文に `tracking-tight` を付けました。「Slide to delete database →」は、見本の文の範囲 -71.2〜71.2 に対して、gallery の墨が -70.0〜70.5 です。残る違い: 無し
- **Liquid Toggle**: 同じ: 88x44、玉 35x35、入れた後の玉の左の端（中心から 5.5、見本 5.6）。玉の動きは、1 回 1 枚で 50・100・150・200・300ms に写すと進んだ割合が 0.69・0.85・0.92・0.98・1.0 で、見本の値（55ms 0.25、104ms 0.59、154ms 0.79、205ms 0.91、305ms 0.98）を約 65ms ずらした値と同じでした。残る違い: 無し
- **StretchSwitch**: 同じ: つまみの動き（18px、0・25・50・75ms で 0.39・0.64・0.81・0.89。見本は 53ms 0.34、103ms 0.69、153ms 0.88）と、色がすぐに変わること。残る違い: スイッチが 1.6〜2.4px 右（行の名前の文が body の字間の分だけ広いため）
- **Torque Dial**: 同じ: 箱の高さ 274、つまみ、上から 83。直したこと: 値（48%）に `tracking-tight` を付けました。見本の文の範囲 -12.1〜12.1 に対して、gallery の墨が -11.5〜12.5 です。残る違い: 箱の幅 471（見本 457.9）。69 字の説明の文が body の字間の分だけ広いためです
- **SpringSelect**: 同じ: ボタン 384x40（上から 211、見本 210.5）、開いた一覧。直したこと: 名前（Workspace）に `tracking-tight` を付けました。見本の文の範囲 -192.0〜-131.8 に対して、gallery の墨が -191.5〜-132.0 です。残る違い: 無し
- **OriginDropdown**: 同じ: 開いたメニュー、Tab で項目に移ったときの枠（`.focus-ring` の 1px の outline。角は丸めず、メニューの左の端より外に出ます。見本で Tab を押して同じ形を確かめました）。残る違い: ボタンの幅 117・108（見本 114.6・105.9）。body の字間の分です
- **Branching Submenu**: 同じ: 外の枠（576x237、上から 72〜309）、右の板（85〜296）、項目 180x53。残る違い: 無し
- **Morphing Icon**: 同じ: 帯 272x70.5。残る違い: CTA の幅 171（見本 167.1）。body の字間の分です
- **Badge**: 同じ: 数の札 112x38（見本 111.2）、数の地 red-500 と字 red-950（見本も同じ色）、数の入れ替わり（50ms で新しい数が 2px 下、100ms で 0.5px 下。見本の 115ms・165ms の値と同じ）。直したこと: 入れ替わる数に `tabular-nums` を付けました（`tw_tabular_nums`）。残る違い: 上の 3 つの札の幅 95・93・74（見本 93・90.4・72.1）。body の字間の分です
- **Avatar Stack**: 同じ: 箱 512x140（上から 92）、丸の並び、hover の名札が出る順（50ms で字の一部、100ms で字の全部）。残る違い: 操作の帯の幅 228・205（見本 224.6）。body の字間の分です
- **Alert**: 同じ: 3 つの知らせ（544x76、上から 94・182・270）、閉じる動き（2 つ目の知らせが欄の真ん中に寄りながら上がる位置が、50ms 145.5・100ms 144.5 で、見本の 121ms 146.4・171ms 144.7 と同じ）、閉じた後の形（2 つ目が上から 114、Reset のボタンが 294）。残る違い: Reset のボタンの幅 160（見本 155.3）。body の字間の分です
- **Skeleton**: 同じ: 札 416x98（上から 199）、読み込み中の札 416x104（上から 196）。残る違い: ボタンの幅 178（見本 173.2）。body の字間の分です

### キーと click で動かしたこと

21 部品のページを `EGPUI_SCRIPT` で、部品の上の click、Tab・Enter・Space・Escape・Tab・Shift-Tab、もう一度 click と Escape の順に動かしました。21 ページとも落ちずに最後まで動き、ログに panic はありませんでした。Tab の後の画像では、どのページでもフォーカスの枠か、選んだ形が出ていました。

### 統合する側に知らせたこと

- gallery の画像に、書いた時刻より 55〜75ms 後の形が写ること（5 部品で同じずれ）
- 6b50ae3 の build でも、1 回の実行で続けて写すと、2 枚目は 1 回 1 枚で写した形より 100〜200ms 先の形が写ること（Liquid Toggle の玉で、50ms と 100ms に続けて写すと、2 枚目の進んだ割合は 0.97。1 回 1 枚の 100ms は 0.85、200ms は 0.98、300ms は 1.0）。PNG を書く時間のほかに、窓の画素を読む時間がかかっているのではないかと思います
- body の字間は、群の部品では付けていません（共通の部分の決まりのとおりです）。幅の差は上のとおりです

## 確かめたこと

`AGENTS.md` の 4 つのコマンドを、最後の commit の上で通しました。

```sh
cargo fmt --all
cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings
cargo test --locked --features gpui/runtime_shaders
cargo build --example gallery --features gpui/runtime_shaders
```

- clippy は警告なしで通りました
- test は unit test 235 件と doc test 145 件がすべて通りました（crate 全体の数です。doc test の 2 件は ignore です。共通の部分をまとめたあとの build で数えました）
- `./target/debug/examples/gallery <slug>` を、21 部品のページでそれぞれ 5 秒動かし、どれも落ちずに動き続け、ログに panic はありませんでした
- 見本との比較で変えた 12 部品（Avatar Stack・Liquid Ripple Button・Rainbow Button・Torque Dial・Morphing Icon・Split Button・Alert・Branching Submenu・Drag to Confirm・OriginDropdown・Skeleton・SpringSelect）のページも、それぞれ 5 秒動かし、落ちずに動き続け、ログに panic はありませんでした
- 共通の部分をまとめたあとの build で、21 部品のページを `EGPUI_SCRIPT` で click・Tab・Enter・Space・Escape を送って動かし、どれも落ちず、ログに panic はありませんでした
- フォーカスの枠とキーの操作は、元のソースと index.css から読み取った動きを写したところまでです。easyui.site の画面と見比べた Tab の枠は、OriginDropdown の項目の枠だけです
