# buttons 群の報告

buttons 群の 21 部品を、EasyUI の値（props と既定値・variant・size・状態・色・余白・角丸・影・アニメーション）を写して作りました。部品ごとに gallery のページを、EasyUI の docs の見本（`docs/detail/demos/items/<slug>.demo.tsx`、inline のものは `docs/detail/demos/<slug>.demo.tsx`）と同じ中身で作りました。

統合する側に頼みたいことは 2 つです（「統合する側に頼みたいこと」の節）。共通の部分（`motion`・`icon`・`icon_names`・`theme`・`tailwind`・`assets`・`button`・gallery の `main.rs`）は変えていません。`src/lib.rs` と `examples/gallery/pages/mod.rs` には自分の行を足しただけです（`PAGES` の Button の項目は、項目が増えたので `cargo fmt` が複数行に組み直しました。中身は変えていません）。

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

### 2. gallery で URL の画像を読めるようにする（要るなら）

Avatar Stack の見本は、unsplash の URL の写真を使います。gallery の `main.rs` の `Application` に HTTP の client が無いので、GPUI の `img` は写真を読めず、部品は頭文字（`Elena` なら `E`）を出します。写真まで見本と同じにするなら、`main.rs` で HTTP の client を渡してください。部品の側は変えなくて済みます。

### Button について

この群の部品は、どれも中で `egpui::Button` を使っていません。`button` で直したいところは見つかっていません。

## 群の中で共通にした部分: `src/pressable.rs`

いくつもの部品が使う処理を、`src/pressable.rs` に置きました。`lib.rs` には `mod pressable;`（crate の外には出さない）で足してあります。名前は、ほかの群の共通の部分とぶつからないように選びました。ほかの群に同じ働きのものがあれば、統合する側でまとめてください。

- `css_transition`: Tailwind の `transition`（cubic-bezier(0.4, 0, 0.2, 1)）の `Tween`
- `child_id`: 部品の id から、中の状態の key を作る
- `pointer`・`track_pointer`: hover と押している間の状態を `use_keyed_state` に持つ
- `scaled`・`scaled_xy`: 親を満たす `absolute` の層を、中心を保って縮める（`scale` の代わり）
- `bounds`・`measure`・`local`: 要素の位置を `canvas` の prepaint で測る
- `follow_pointer`: 押したまま動かす間、ウィンドウのどこでのマウスの動きと離した操作も受ける（EasyUI が `window` に付ける `pointermove`・`pointerup`）
- `paint_ring`: 角丸の枠を細かく分け、それぞれを位置で決めた色で塗る（Neon Edge Button と Rainbow Button の縁）

## 決めたこと

`AGENTS.md` から決まらなかったところは、次のように決めました。

- **`scale` の代わり**: 大きさを変える動きは、地・枠・影を描く `absolute` の層（`pressable::scaled`）に掛け、文字とアイコンの大きさは変えていません。文字の大きさまで変えると、文字の折り返しと幅が毎フレーム変わるからです。例外として、Book Call Button と、Avatar Stack の丸と名札は、文字も含めて大きさが変わって見える部品なので、文字の大きさも変えています。
- **Entity にした部品**: キー操作を EasyUI が自分で受けている部品は、`AGENTS.md` のとおり `Entity`（`Render`）にしました。Split Button・Drag to Confirm・Liquid Toggle・Torque Dial・SpringSelect・Branching Submenu です。OriginDropdown は、キー操作が Escape だけで、trigger と menu の中身を子として受けるので、`RenderOnce` にして、フォーカスの handle を `use_keyed_state` に持たせました。
- **Entity の値**: Entity は描くたびに props を渡し直せないので、値を Entity の中に持ち、親が持つときは `set_value`・`set_confirmed` で書き換える形にしました。
- **ブラウザの機能で GPUI に無いもの**: フォーカスしたときの輪（`focus-visible:ring`・`.focus-ring`）と `prefers-reduced-motion` は、どの部品にも付けていません（`Button` と同じです）。部品ごとの節には、目立つところだけ書いています。
- **gallery での確かめ方**: クリックや hover が要る動き（打つ・開く・閉じる・入れ替わる）は、一時的に最初からその状態になるように変えて 5 秒動かし、元に戻してから commit しました。

## 部品ごと

### Book Call Button

- モジュール: `src/book_call_button.rs`、gallery: `examples/gallery/pages/book_call_button.rs`（`-- book-call-button`）
- 型: `BookCallButton`

EasyUI との違い:

- framer-motion の `scale`（hover の 1.01 と押した 0.975）は、ボタンの中のすべての長さ（カプセルの位置・文字の大きさ・
  アイコン）に掛けて、中心を保って大きさを変えています
- 電話のアイコンの `scale` と `rotate` は、`canvas` で点を回して描いています
- 文字の `tracking-[-0.045em]`（字の間を詰める）は、GPUI に無いので付けていません
- 根の `box-shadow: inset 0 0 0 3px #111` は、EasyUI でも上に重なる黒い層に隠れて見えないので、描いていません
- フォーカスでカプセルが広がる動き（`onFocus`・`onBlur`）と、`prefers-reduced-motion` はありません

### Liquid Ripple Button

- モジュール: `src/liquid_ripple_button.rs`、gallery: `examples/gallery/pages/liquid_ripple_button.rs`（`-- liquid-ripple-button`）
- 型: `LiquidRippleButton`・`LiquidRippleButtonVariant`

EasyUI との違い:

- hover の 1.02 倍と押したときの 0.97 倍は、地・枠・影・波・波紋に掛けて中心を保って大きさを変え、文字とアイコンの
  大きさは変えていません
- 水面の光る線の 3 色のグラデーション（透明・`cyan-300/80`・透明）は、2 色のグラデーションを左右に 2 つ並べて
  描いています
- 文字の `drop-shadow-sm` と `tracking-tight` は、GPUI に無いので付けていません
- `prefers-reduced-motion`（波と波紋を出さない）はありません

### Magnetic Button

- モジュール: `src/magnetic_button.rs`、gallery: `examples/gallery/pages/magnetic_button.rs`（`-- magnetic-button`）
- 型: `MagneticButton`・`MagneticButtonVariant`・`MagneticButtonSize`

EasyUI との違い:

- 引き寄せる動き（`x`・`y`）は、`relative()` の `left`・`top` を動かしています
- 押したときの 0.96 倍は、地・枠・影に掛けて中心を保って大きさを変え、中身の大きさは変えていません
- hover の光り（`blur-sm` の掛かった 3 色のグラデーション）は、ぼかさずに、2 色のグラデーションを左右に 2 つ並べて
  描いています

### Morphing Button

- モジュール: `src/morphing_button.rs`、gallery: `examples/gallery/pages/morphing_button.rs`（`-- morphing-button`）
- 型: `MorphingButton`・`MorphingButtonStatus`・`MorphingButtonVariant`

EasyUI との違い:

- 押したときの 0.97 倍は、地・枠・影に掛けて中心を保って大きさを変え、中身の大きさは変えていません
- 成功と失敗の中身が出入りするときの `scale`（0.8 倍から）は、ボタンの幅が動かないように付けず、opacity だけで
  出入りさせています
- 中身の上下の動き（`y`）は、`relative()` の `top` を動かしています

### Neon Edge Button

- モジュール: `src/neon_edge_button.rs`、gallery: `examples/gallery/pages/neon_edge_button.rs`（`-- neon-edge-button`）
- 型: `NeonEdgeButton`

EasyUI との違い:

- 縁を回る光（回転する `conic-gradient`）は、`canvas` で 1px の角丸の枠を細かく分け、それぞれをボタンの中心から
  見た角度の色で塗って描いています
- 押したときの 0.98 倍（`active:scale`）は、縁と地に掛けて中心を保って大きさを変え、中身の大きさは変えていません
- `prefers-reduced-motion`（光を止めて薄くする）はありません

### PressButton

- モジュール: `src/press_button.rs`、gallery: `examples/gallery/pages/press_button.rs`（`-- press-button`）
- 型: `PressButton`・`PressButtonVariant`・`PressButtonSize`

EasyUI との違い:

- 押したときに横と縦で違う倍率に縮む動き（`scaleX`・`scaleY` と `whileTap` の `scale: 0.97`）は、地と枠に掛けて
  中心を保って大きさを変え、中身の大きさは変えていません

### Rainbow Button

- モジュール: `src/rainbow_button.rs`、gallery: `examples/gallery/pages/rainbow_button.rs`（`-- rainbow-button`）
- 型: `RainbowButton`・`RainbowButtonVariant`・`RainbowButtonSize`

EasyUI との違い:

- 縁を流れる 5 色のグラデーション（`background-size: 200%` の `background-position` を動かすもの）は、`canvas` で縁を
  細かく分け、それぞれをその位置の色で塗って描いています
- 下の光り（`blur(12px)` の掛かったグラデーション）は、横に 16 に分けた帯の `BoxShadow` の blur で描いています
- hover の `brightness-110` は、描く色の明るさを 1.1 倍にしています
- 押したときの 0.98 倍（`active:scale`）は、地・縁・光りに掛けて中心を保って大きさを変え、中身の大きさは変えて
  いません
- `asChild`（子の要素にボタンの見た目を移す）は、GPUI では子の要素の型が決まらないので、ありません
- `prefers-reduced-motion` はありません

### Typewriter Button

- モジュール: `src/typewriter_button.rs`、gallery: `examples/gallery/pages/typewriter_button.rs`（`-- typewriter-button`）
- 型: `TypewriterButton`・`TypewriterButtonVariant`

EasyUI との違い:

- 1 文字ごとに鳴らすタイプライターの音（`soundEnabled`・`soundVolume`、Web Audio で作る音）は、GPUI に音を出す
  仕組みが無いので、ありません
- hover の 1.02 倍と押したときの 0.97 倍は、地・枠・影に掛けて中心を保って大きさを変え、文字の大きさは変えて
  いません。hover で 1px 上がる動き（`y: -1`）は、`relative()` の `top` を動かしています

### Split Button

- モジュール: `src/split_button.rs`、gallery: `examples/gallery/pages/split_button.rs`（`-- split-button`）
- 型: `SplitButton`（Entity）・`SplitButtonOption`・`SplitButtonSize`・`SplitButtonVariant`

EasyUI との違い:

- フォーカスとキー操作（menu の上下・Home・End・Enter・Space・Escape・Tab）のために、`Entity`（`Render`）です。
  `cx.new(|cx| SplitButton::new("Deploy", cx).options(…))` で作ります
- menu の項目のアイコン（EasyUI の `icon` は ReactNode）は、`IconName` で受けます
- menu の `scale`（0.96 倍から、右上を中心に）は、menu の地・枠・影に掛け、項目の大きさは変えていません。上下の
  動き（`y`）は `relative()` の `top` を動かしています
- 押したときの 0.98 倍（`active:scale`）は、それぞれのボタンの地に掛け、中身の大きさは変えていません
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
- 画面の読み上げ用の隠れたボタン（`sr-only`）はありません

### Liquid Toggle

- モジュール: `src/liquid_toggle.rs`、gallery: `examples/gallery/pages/liquid_toggle.rs`（`-- liquid-toggle`）
- 型: `LiquidToggle`（Entity）

EasyUI との違い:

- フォーカスとキー操作（Space・Enter・矢印）のために、`Entity`（`Render`）です。
  `cx.new(|cx| LiquidToggle::new(cx).width(88.).height(44.))` で作ります
- 塊の放射状のグラデーション（`radialGradient`、中心 35%・35%、半径 85%、opacity 1 から 0.75）は、GPUI に無いので、
  塊を中心のほうへ縮めた形を 6 枚重ねて、中心ほど濃くしています
- 動いている間に塊を伸ばす量は、EasyUI では 1 フレームの進みの 6 倍です。ここでは 1 フレームを 60 分の 1 秒として、
  画面の書き換えの速さによらず同じ量にしています
- `offLabel`・`onLabel` は読み上げ用の名前で、画面に出ないので、ありません
- `prefers-reduced-motion` はありません

### StretchSwitch

- モジュール: `src/stretch_switch.rs`、gallery: `examples/gallery/pages/stretch_switch.rs`（`-- stretch-switch`）
- 型: `StretchSwitch`

EasyUI との違い:

- ブラウザの `<button>` が持つ、フォーカスして Space・Enter で切り替える操作はありません（`Button` と同じ）
- 押している間の横 1.18 倍・縦 0.86 倍は、つまみの中心を保って幅と高さを変えています

### Torque Dial

- モジュール: `src/torque_dial.rs`、gallery: `examples/gallery/pages/torque_dial.rs`（`-- torque-dial`）
- 型: `TorqueDial`（Entity）

EasyUI との違い:

- フォーカスとキー操作（矢印・Home・End）のために、`Entity`（`Render`）です。
  `cx.new(|cx| TorqueDial::new(48., cx).unit("%"))` で作ります
- EasyUI の `value` は親だけが持ち、`onChange` で親が書き換えます。ここではダイアルが値を持ち、回すと自分の値を
  変えてから `TorqueDial::on_change` で知らせます。親は `TorqueDial::set_value` で書き換えられます
- 手を離したあとの惰性は、EasyUI では画面の 1 フレームごとに 0.92 倍に弱めます。ここでは 60 分の 1 秒ごとに
  弱めています
- 目盛りの弧とつまみの印は `canvas` で描いています。印の小さな影（`shadow-xs`）はありません
- フォーカスしたときの輪（`focus:ring-2`）はありません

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

- Escape で閉じる操作は、EasyUI では画面のどこにフォーカスがあっても効きます。ここでは trigger を押したときに
  部品にフォーカスを移し、部品にフォーカスがある間に効きます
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
- 閉じる button を押したときの 0.95 倍は、button の地に掛け、× の大きさは変えていません

### Skeleton

- モジュール: `src/skeleton.rs`、gallery: `examples/gallery/pages/skeleton.rs`（`-- skeleton`）
- 型: `Skeleton`・`SkeletonText`・`SkeletonAvatar`・`SkeletonReveal`

EasyUI との違い:

- 大きさと形は、EasyUI の `className` のかわりに、`Skeleton` の `Styled` のメソッド（`h_4()`・`rounded_full()`
  など）で決めます
- 光の帯（透明・白・透明の 3 色のグラデーション）は、GPUI のグラデーションが 2 色なので、左右の半分に分けて
  `canvas` で描いています。角丸の内側だけに出すように、半分ずつ角丸の四角として塗り、帯の中央で切っています
- `SkeletonReveal` の中身が出るときのぼかし（`blur(4px)` から）はありません。opacity と上下の動きだけです

## 確かめたこと

`AGENTS.md` の 4 つのコマンドを、最後の commit の上で通しました。

```sh
cargo fmt --all
cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings
cargo test --locked --features gpui/runtime_shaders
cargo build --example gallery --features gpui/runtime_shaders
```

- clippy は警告なしで通りました
- test は unit test 18 件と doc test 26 件がすべて通りました
- `./target/debug/examples/gallery <slug>` を、21 部品と `button` のページでそれぞれ 5 秒動かし、どれも落ちずに動き続け、ログに panic はありませんでした
- 画面は撮れないので、見た目は easyui.site と見比べていません
