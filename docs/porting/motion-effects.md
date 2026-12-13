# 群 motion-effects の報告

EasyUI の 12 部品を、ブランチ `feat/motion-effects` で GPUI 0.2.2 に移しました。部品ごとに commit してあります。push と PR の作成はしていません。

## 確かめたこと

最後の commit で、次の 4 つが通りました。

```sh
cargo fmt --all
cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings
cargo test --locked --features gpui/runtime_shaders
cargo build --example gallery --features gpui/runtime_shaders
```

12 部品の gallery のページを、`./target/debug/examples/gallery <slug>` でそれぞれ 5 秒動かしました。どれも落ちずに動き続け、ログに panic はありませんでした。Wave Transition は、ページを一時的に 1.2 秒ごとに切り替わるようにして、波が走っている間も落ちないことを確かめました（確かめたあと元に戻しました）。画面は撮れないので、見た目は確かめていません。

2 回目の作業（キーボードとフォーカス）のあとも、同じ 4 つと 12 ページの 5 秒の実行を通しました。キーの動きは、gallery のページに一時的に `Window::dispatch_keystroke` でキーを送る処理を入れて、フォーカスの移り先と値を記録して確かめ、そのあと処理を外しました。

- Text Scramble Decoder: 再生ボタンで解き始めるとフォーカスが行に移り、そこから Tab で次へ進む
- Meteors・Scroll Velocity Text: range が →・←・Home・End・Page Up で 1 段・端・幅の 10 分の 1 動く。スクロールの箱が Page Down・↓・End・Home・Space・Shift+Space でスクロールする
- Wave Transition: 画面が inert になると、中のフォーカスが箱に移る。Tab は inert の画面に入ると、その先の要素へ進む

`dispatch_keystroke` は key down だけを送り、`Window::modifiers` も変えないので、Enter・Space で押すこと（GPUI は key up で click を呼ぶ）と、Shift+Tab で inert の画面を戻る向きに越えることは、GPUI のソースを読んで確かめただけです。画面は撮れないので、枠の見た目は確かめていません。

gallery の中身は、統合のセッションの連絡に従って `src/components/docs/detail/demos/items/<slug>.demo.tsx`（Thinking Orb は `docs/detail/demos/thinking-orb.demo.tsx`、Meteors・Glitch Text・Scroll Velocity Text はそこから読む `docs/sections/NewComponentsShowcase.tsx`）に合わせました。見本の `sm:` の大きさは、gallery の幅が広いので `sm:` の側の値にしました。

## 部品

### Butterfly（`butterfly`）

- 作った型: `Butterfly`・`ButterflyVariant`・`AsciiSide`・`ButterflyBehavior`（`src/butterfly/mod.rs`、ASCII の翼は `src/butterfly/ascii.rs`）
- EasyUI との違い
  - SVG と `<pre>` は `canvas` に描く。3 色の `linearGradient` の線は、色の境目で切って 2 色ずつのグラデーションで描く
  - `vector-effect: non-scaling-stroke` の線の太さは、窓の上の px のまま描く。線の端（`strokeLinecap="round"`）は丸くない
  - ASCII の字は、字の場所を -35° と揺れの分だけ回して置き、字そのものは回さない（GPUI の字は回せない）
  - ASCII の `background-clip: text` のグラデーションは、字ごとに、字の中心の位置の 1 色にした
  - 画面の外や裏のタブで止まる動き（`IntersectionObserver`・`visibilitychange`）と、`prefers-reduced-motion` で止まる動きは無い
  - `aria_label` は読み上げ用で、GPUI には読み上げが無いので使わない
- easyui.site と同じに写したところ（EasyUI の不具合に見えるが、easyui.site の見た目を正とする決まりに従ってそのままにした）
  - 動き出すと、左の線の翼は、外側の `scale(-1 1)` と内側の `scale(-s …)` で 2 回反転して右側に描かれる。easyui.site でも、翼は右側だけに描かれ、線の翼と ASCII の翼が重なる（Chrome で transform の値と見た目を確かめた）
  - 触角は、`transform` 属性の `rotate(a 98 78)` に CSS の `transform-origin: 98px 78px` が重なり、(196, 156) の周りで回る（右は (204, 156)）。easyui.site で、同じ 2 つを持つ要素を作って位置を測って確かめた
- gallery: 見本の `sm:grid-cols-2` は、いつも 2 列にした

### Circular Orbit（`circular-orbit`）

- 作った型: `CircularOrbit`・`OrbitItem`（`src/circular_orbit.rs`）
- EasyUI との違い
  - `scale` は、タイルの幅・高さ・角丸・影を掛けて代えた
  - タイルの `rotate`（±4°）と、遠いタイルの `filter: blur` は無い（GPUI の div と画像は回せず、ぼかせない）
  - 見出しの `tracking-[-0.065em]` は無い
  - 見出しの大きさ（`text-5xl sm:text-7xl md:text-8xl`）は、画面の幅の代わりに窓の幅で選ぶ
  - `className`・`containerClassName`・`titleClassName` は無い
  - 画像は GPUI の `img` で読む。アプリが http client を渡していないと読めず、タイルの地の色だけが出る（gallery は `examples/gallery/http.rs` の client を渡すので、画像が出る）
  - `prefers-reduced-motion` で止まる動きは無い

### Cursor Follower（`cursor-follower`）

- 作った型: `CursorFollower`（`src/cursor_follower.rs`）
- EasyUI との違い
  - `position: fixed` は、`deferred` の中の `anchored` で代えた。`anchored` は窓からはみ出す位置を窓の内側へ寄せるので、窓の端では、元のように半分はみ出さずに端で止まる
  - 動いている間の拡大（`scale: 1.15`）は、枠の大きさと既定の中の点の大きさを変えて代えた。`children` の文字やアイコンは大きくならない
  - 窓からポインターが出たとき（`mouseleave`）と、窓が前面でなくなったとき（`blur`）に隠す。GPUI の macOS では、ポインターが窓を出たことは窓が前面にある間だけ分かる
  - `prefers-reduced-motion` でばねを省く動きは無い

### Evil Eye（`evil-eye`）

- 作った型: `EvilEye`（`src/evil_eye.rs`）
- EasyUI との違い
  - SVG は `canvas` に描く。3 色以上の `linearGradient` は色の間ごとの帯に分けて塗り、`radialGradient` は 1 色ずつの輪を重ねて塗る
  - 紐の点線の丸い端（`strokeLinecap="round"` の `strokeDasharray="3 3"`）は、端の丸みの分を長くした点線（4.6 と 1.4）で代えた
  - 層が回る中心は、easyui.site で測った値にした。framer-motion は、コードに書いた `transformOrigin` の代わりに `50% 50%` と `transform-box: fill-box` を付けるので、各層は自分の外形の中心で回る（紐 (179.97, 46)・金具 (180, 169)・円盤 (180, 280)）
  - `caption` は画面の外の読み上げ用で、GPUI には読み上げが無いので使わない
  - `prefers-reduced-motion` で止まる動きは無い

### Glitch Text（`glitch-text`）

- 作った型: `GlitchText`・`GlitchVariant`・`GlitchTrigger`・`GlitchIntensity`（`src/glitch_text.rs`）
- EasyUI との違い
  - 文字は `canvas` に 1 字ずつ描く。大きさは、同じ文字を透明にした要素で決める
  - `skewX` は、文字を横に 10 本の帯に分け、帯ごとに横へずらして代えた
  - `scaleX` は、字の大きさを変えずに、字の間隔を中心から広げ縮めして代えた
  - `clip-path`（slice の帯）は、`with_content_mask` の帯で代えた
  - `filter: blur` と `text-shadow` は、同じ文字を少しずつずらして薄く重ねて代えた
  - `mix-blend-mode`（`screen`・`difference`）は無い。色の層はふつうに重ねる
  - pulse の `color` の `"inherit"` は、元の文字の色との間を補間する
  - `tracking-wider`（scramble）と `as`（HTML の要素の名前）は無い
  - `prefers-reduced-motion` で止まる動きは無い
- gallery
  - 見本の文字の入力欄は `TextInput` で、入れた文字を Glitch Text に渡す（空なら `EASYUI KINETIC MOTION`）。フォーカスがある間は、`focus-visible:ring-2 focus-visible:ring-[var(--indicator-active)]` の 2px の ring を出す（easyui.site で、`focus:ring-1 focus:ring-white` より後に来て勝つことを確かめた）
  - `tracking-widest` と `break-all` は無い

### Meteors（`meteors`）

- 作った型: `Meteors`（`src/meteors.rs`）
- EasyUI との違い
  - CSS の `@keyframes`（`rotate(angle) translateX(-600px)`）は、毎フレーム `canvas` に、回した位置で流れ星の頭と尾を描いて代えた
  - `prefers-reduced-motion` で流れ星を消す動きは無い（GPUI はこの設定を読めない）
- gallery: 見本の数の `input type="range"`（10〜40）は、Chrome の暗い表示の range を easyui.site で測って写した（下の「キーボードとフォーカス」）。`<label>` の文字をクリックしても range にフォーカスは移らない

### Morphing Blob（`morphing-blob`）

- 作った型: `MorphingBlob`（`src/morphing_blob.rs`）
- EasyUI との違い
  - `filter: blur(10px)` は、輪郭を外と内へ広げた形を 12 枚、縁がぼけて見える濃さで重ねて代えた
  - 2 色の `linearGradient`（`0% 0%` から `100% 100%`）は、GPUI の 135° の `linear_gradient` で代えた
  - `prefers-reduced-motion` で止まる動きは無い

### Nimbu Mirchi（`nimbu-mirchi`）

- 作った型: `NimbuMirchi`（`src/nimbu_mirchi.rs`）
- EasyUI との違い
  - SVG は `canvas` に描く。3 色以上の `linearGradient` は色の間ごとの帯に分けて塗り、`radialGradient` は 1 色ずつの輪を重ねて塗る
  - 層が回る中心は、Evil Eye と同じ理由で、easyui.site で測った各層の外形の中心にした（唐辛子 (173.54, 147.83)・レモン (184, 345)・下の糸 (171, 483)）
  - `caption` は画面の外の読み上げ用で、GPUI には読み上げが無いので使わない
  - `prefers-reduced-motion` で止まる動きは無い

### Scroll Velocity Text（`scrollvelocitytext`）

- 作った型: `ScrollVelocityText`（`src/scrollvelocitytext.rs`）
- EasyUI との違い
  - `letter-spacing` と `transform: scale3d` は、`canvas` に 1 字ずつ、間を空けて大きくして描いて代えた。並べるときの大きさは、休んでいるときの文字の大きさのままにする（元は字の間の分だけ箱が広がる）
  - スクロールを読むのは、`scrollContainerRef` の代わりに `scroll_handle` で渡した要素。渡さないときは、窓の `scroll` の代わりに、窓のどこかで回したホイールの量を読む
  - `transformOrigin` は CSS の文字列の代わりに、幅と高さに対する割合（0 から 1）で受ける
  - `as`（HTML の要素の名前）と、`prefers-reduced-motion` で止まる動きは無い
- gallery
  - Intensity の `input type="range"`（0.5〜2.5、0.1 刻み）は、Meteors と同じ range にした
  - スクロールの箱は、Chrome と同じく Tab で止まり、キーでスクロールする（下の「キーボードとフォーカス」）
  - 上の説明の札の `sticky` は、GPUI に無いので、スクロールと一緒に動く
  - `scrollBy({ behavior: 'smooth' })` は、0.4 秒の `EASE_IN_OUT` で `ScrollHandle::set_offset` を動かして代えた

### Text Scramble Decoder（`text-scramble-decoder`）

- 作った型: `TextScrambleDecoder`・`ScrambleTrigger`（`src/text_scramble_decoder.rs`）
- EasyUI との違い
  - 解いている間の文字の光り（`drop-shadow-[0_0_8px_rgba(52,211,153,0.35)]`）は無い（GPUI は文字に影を付けられない）
  - `tracking-tight`（字の間を詰める）は無い（GPUI に `letter-spacing` が無い）
  - 解き始めて disabled になった再生ボタンからは、browser と同じくフォーカスが外れる。移る先は、ページの代わりに、文字とボタンの行（Tab で止まらない）にした（GPUI は描かれた要素にしかキーを送らないので、行が受けて窓へ送る）
  - `prefers-reduced-motion` で解く動きを省く動きは無い

### Thinking Orb（`thinking-orb`）

- 作った型: `ThinkingOrb`・`ThinkingOrbState`（`src/thinking_orb.rs`）
- EasyUI との違い
  - `<canvas>` の 2D は、`gpui::canvas` で代えた。粒は丸い quad、`shadowBlur` は丸い `BoxShadow`、`createRadialGradient` は 1 色ずつの輪を重ねて描く
  - 中心の光りの `shadowBlur`（光りの円の形をぼかした影）は、光りの中ほどの大きさの丸い影で代えた
  - `dark` を渡さないときは、`document.documentElement` の `dark` の代わりに `Theme::is_dark` で決める
  - 画面の外で止まる動き（`IntersectionObserver`）と、`prefers-reduced-motion` で止まる動きは無い

### Wave Transition（`wave-transition`）

- 作った型: `WaveTransition`・`WaveType`・`WavePalette`・`WaveSource`（`src/wave_transition.rs`）
- EasyUI との違い
  - `clip-path: ellipse()` は無い。次の画面は、楕円の代わりに四角で切り抜く。四角の角は、はじめは色の波の輪の外側の縁に置き、終わりに近づくほど楕円の外接の四角に近づける
  - 2 つの画面の `scale`（元の画面が縮み、次の画面が 1.06 倍から戻る動き）は無い
  - 色の波の `filter: blur(7px)` は無い。`saturate(1.35)` は色に掛けた。`conic-gradient` と `mask-image` は、角度と半径で分けた小さな四角形を 1 つずつ塗って代えた
  - 縁の光り（`inset` の `box-shadow`）は、内側へ少しずつ薄くなる角丸の枠を重ねて代えた
  - `source`（React の ref）は `WaveSource` で受ける。波が出る要素の中に `WaveSource::marker` を置く
  - 2 つの画面は CSS grid で重なる。ここでは、元の画面が大きさを決め、次の画面はその上に同じ大きさで重ねる
  - `inert` は、フォーカスとポインターだけを写す。Tab は inert の画面の中で止まらず、inert になった画面の中にあったフォーカスは、ページの代わりに Wave Transition の箱に移る（GPUI は描かれた要素にしかキーを送らないので、箱が受けて窓へ送る）。次の画面が出ている間は、元の画面にポインターが届かない。戻る途中の次の画面は、inert でもポインターを受け、その下の元の画面には届かない
  - `aria-hidden` は読み上げ用で、GPUI には読み上げが無いので使わない
  - `prefers-reduced-motion` で短くなる動きは無い
- gallery: 受け取る人の丸の `shadow-inner`（内側の影）は、GPUI の影に `inset` が無いので無い

## キーボードとフォーカス

12 部品の元のソースで、browser がフォーカスを渡す要素を持つのは Text Scramble Decoder の再生ボタンだけです。ほかの部品の要素は、`role="img"`・`role="region"`・`onClick` のある `span` などで、Tab で止まりません。Wave Transition は、2 つの画面に `inert` を付けます。

- Text Scramble Decoder の再生ボタン（`trigger="manual"` のとき）: disabled でない間だけ tab stop にし、Enter と Space で解き直す。Tab で移ってきたときだけ、`.focus-ring:focus-visible` の 1px の `accent_ring`・1px 外の枠を出す（`index.css` の全体の決まりより `.focus-ring` が勝つ）。`transition-all` なので、枠は、`.focus-ring` の `outline: none` が残す太さ 3px・文字の色・外へ 0px から、150ms かけてそこへ動く。`active:scale-[0.95]` と、hover の色の `transition-all`（150ms）も足した
- Wave Transition: 上の「EasyUI との違い」のとおり

gallery の見本の `<button>` も tab stop にしました（Glitch Text・Meteors・Scroll Velocity Text・Thinking Orb・Wave Transition）。並びは見本の DOM の順です。

- ボタンの枠は、見本に focus の class が無いので、`index.css` の `:where(button):focus-visible`（2px の `indicator_active`、2px 外）。Wave Transition の Confirm の `focus-visible:outline-[#3B82F6]` も同じ色。見本のボタンは `transition-colors` か `transition-all` なので、枠の色は `outline-ring/50` から 150ms かけて変わる（easyui.site で、枠が出た直後の色が `accent_ring` の半分の濃さで、あとで `#3b82f6` になることを確かめた）
- range（Meteors・Scroll Velocity Text）: easyui.site で測った、高さ 16px の箱の中ほどの高さ 8px の溝（1px の `#858585` の縁、つまみの中心までが白、その先が `#3b3b3b`）と、白い 16px の丸いつまみ。←↓ で 1 段下げ、→↑ で 1 段上げ、Page Down と Page Up で幅の 10 分の 1、Home と End で端へ動く。押したところとドラッグで動く。枠は `#3B82F6` の 2px、2px 外の四角
- Scroll Velocity Text のスクロールの箱: 中にフォーカスを取れる要素が無いので、Chrome は Tab で止め、↑↓ で 40px、Page Up・Page Down・Space（Shift で上）で箱の高さの 87.5%、Home・End で端までスクロールする。どれも 0.4 秒の `EASE_IN_OUT` で動かす。枠は、Chrome の `outline: auto`（`index.css` の決まりは当たらない）を easyui.site で測った形: 縁の両側 1px の `#101010` に、縁の内側 2px の `outline-ring/50` を重ねる

gallery の見本の部品の、Tab で止まる要素を描く関数（`demo_button`・`range`・`outline`）は `examples/gallery/pages/meteors.rs` に置き、ほかのページはそこから使います。`examples/gallery/pages/mod.rs` は共通の部分なので、新しいモジュールを足していません。

## 群の中の共通モジュール

どちらも `pub` にしていません（`src/lib.rs` に `mod vector;`・`mod hanging;`）。

- `src/vector.rs`: `canvas` に描く部品が使う、SVG の path data の読み取り・アフィン変換・線形と放射のグラデーション（3 色以上は帯に分ける）・線・1 字ずつの字の描画
- `src/hanging.rs`: Evil Eye と Nimbu Mirchi が使う、ポインターの読み取り・揺れの 2 つのばね・吊り下げの並べ方

## 統合する側に頼むこと（共通の部分）

1. （入れた）gallery の `main.rs` で、`Application` に http client を渡してください（`with_http_client`）。統合で、システムの `curl` で取る client（`examples/gallery/http.rs`）を渡しました
2. （入れた。`focus::leave` が次のフレームでフォーカスを窓の一番外の要素へ戻す）`Button` が、フォーカスを持ったまま `loading` か `disabled` になると、`track_focus` を外すので、フォーカスが描かれない要素に残ります。GPUI は、フォーカスのある要素が描かれていないとき、キーを窓の root view の node にだけ送るので（`Window::focus_node_id_in_rendered_frame`）、窓の一番外の要素の `on_key_down` が呼ばれず、クリックするまで Tab が効かなくなります。browser は、disabled になったボタンからフォーカスを外してページに移します。Text Scramble Decoder の再生ボタンは、行の要素に Tab で止まらない focus handle を付けて、そこへ移しています
3. （入れた）`focus::outline`・`focus::focus_visible`・`focus::focus_ring` は `pub(crate)` なので、gallery からは使えません。gallery の見本のボタンの枠は、`examples/gallery/pages/meteors.rs` に同じ形の `outline` を書いて描いています。`pub` にするなら、そちらに置き換えます
4. （入れた。枠の色を文字の色から 150ms で `accent_ring` へ移す）`Button` は `focus-ring transition-colors` ですが、枠はすぐ `accent_ring` で出ます。browser では、`.transition-colors` の `transition-property` に `outline-color` が入っているので、枠の色は、`.focus-ring` の `outline: none` が残す `currentcolor`（ボタンの文字の色）から 150ms かけて `accent_ring` になります（easyui.site では、`focus-ring` の無い `transition-colors` の見本のボタンで、枠の色が出た直後と 150ms 後とで違うことを確かめた）

## 決めかねて自分で決めたこと

- Butterfly の 2 回反転と触角の回る中心は、EasyUI の不具合に見えますが、easyui.site の見た目を正とする決まりに従って写しました。直すなら、`src/butterfly/mod.rs` の `wing(scale, height, scene.moved)` を `false` にし、触角の中心を (98, 78) と (102, 78) にします
- Evil Eye と Nimbu Mirchi の層の回る中心は、コードの `transformOrigin` ではなく、easyui.site で測った値にしました。framer-motion 13 の SVG の扱いで、コードの値が使われていないためです
- Wave Transition の切り抜きの四角の大きさ（はじめは、切り抜く楕円の半径の 0.772 倍）は、四角の角が色の波の輪の外側の縁に来る値です。終わりに近づくほど楕円の外接の四角に近づき、箱を全部覆います
- gallery の見本の `<button>` と range とスクロールの箱も、部品と同じく Tab で止まるようにしました。頼まれたのは部品ですが、gallery は easyui.site の見本と同じにする決まりで、見本では Tab で止まるためです
- 前に増減のボタンで代えていた range は、Chrome の見た目を測って写しました。キーの操作を range と同じにするには、tab stop が 1 つで矢印キーで動く要素が要るためです

## 決まりから外れたこと

- EasyUI のソースのフォルダー（`/Users/totosuki/Project/EGPUI-easyui-source`）で、読むためのコマンド（`cd` してから `cat` と `ls`）を 1 回実行しました。書き換えはしていません。ほかは、作業フォルダーから絶対パスで読みました
