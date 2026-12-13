# 群 inputs の報告

群 inputs の 7 部品と、文字入力の部品 `TextInput` を作りました。そのあと 2 回目の作業で、キーボードの操作と focus の枠を EasyUI と同じにしました。3 回目の作業で、見た目と動きを easyui.site の見本と数で比べ、5 部品を直しました（「見本との見た目の比較」）。4 回目の作業で、共通の部分をまとめたあとの build でもう一度比べ、4 部品と TextInput を直しました（「共通の部分をまとめたあとの比較」）。統合する側に直してほしい共通の部分は、「共通の部分への提案」にあります。

- ブランチ: `feat/inputs`（push していません）
- 確かめたこと: `AGENTS.md` の「確かめる」の 4 コマンドが通ること。gallery を部品ごとのページから開いて 5 秒落ちないこと。画面を撮れないので、gallery の上で押す・打つ・Tab で移るといった操作は試していません。
- 元の動きは、easyui.site を Chrome で開き、実際にキーを押して確かめました（Form の Enter、DrawCheckbox の label と箱のクリック、iOS-style Search Bar の輪）。

## 作ったもの

| EasyUI の名前 | slug | モジュール | 型 |
|---|---|---|---|
| （群の追加）文字入力 | — | `src/text_input/` | `TextInput`, `TextInputEvent` |
| DrawCheckbox | `draw-checkbox` | `src/draw_checkbox.rs` | `DrawCheckbox` |
| LockInput | `lock-input` | `src/lock_input.rs` | `LockInput` |
| Expandable Search | `expandable-search` | `src/expandable_search.rs` | `ExpandableSearch` |
| iOS-style Search Bar | `ios-search-bar` | `src/ios_search_bar.rs` | `IOSSearchBar` |
| OTP Input | `otp-input` | `src/otp_input.rs` | `OTPInput` |
| Form | `form` | `src/form/` | crate の root: `Form`, `FormItem`, `FormLabel`, `FormControl`, `FormDescription`, `FormMessage`／`egpui::form` の下: `Input`, `Textarea`, `Select`, `SelectOption`, `Checkbox`, `RadioGroup`, `RadioGroupItem`, `RadioOption`, `Switch` |
| Combobox | `combobox` | `src/combobox.rs` | `Combobox`, `ComboboxOption`, `ComboboxAlign` |

focus の枠と Tab は、共通の `src/focus.rs` を使います。Form の送信に使う `form::submit` と `form::keep_from_submitting`（crate の中だけで使える関数）は `src/form/mod.rs` にあります。

## TextInput の使い方（2 回目のセッション向け）

詳しくは `src/text_input/mod.rs` の doc にあります。要点は次のとおりです。

- `cx.new(|cx| TextInput::new(window, cx).placeholder("…"))` で作って view が持ち、`cx.subscribe_in` で `TextInputEvent` を受けます。
- `TextInputEvent` は `Change`・`Enter`・`Focus`・`Blur` のほか、欄が使わないキーを持ち主に渡す `Up`・`Down`・`Left`・`Right`・`Escape`・`Tab { shift }`・`BackspaceAtStart`・`Paste` です。Command Menu や Combobox の ↑↓ は `Up`・`Down` で受けます。
- 枠・背景・余白は描きません。包む部品が描きます。文字の大きさと行の高さは、親の要素に付けた値（`.tw_text_sm()` など）を受け継ぎます。
- 包む部品は、枠の `on_mouse_down` で `input.read(cx).focus(window)` を呼びます。欄の外を押すと、ブラウザーと同じく focus が外れます（`keep_focus` で外れないようにできます）。
- Tab は `focus::tab` で次の tab stop へ移ります。`tab_navigation(false)` にすると Tab は親へ伝わるので、Tab を自分で使う部品は伝播を止めます（止めないと、窓の一番外の要素が focus を移します）。
- 1 行の欄で Enter を押すと、欄を囲む `Form` が送信されます（ブラウザーの暗黙の送信と同じ）。
- 1 行の欄に Tab で入ると、ブラウザーと同じく文字を全部選びます。選択の色は `Theme::accent` の 25%（easyui.site の `selection:bg-accent/25`）です。
- 主な builder: `multiline`, `password`, `max_length`, `disabled`, `default_value`, `submit_on_enter`, `tab_navigation`, `arrow_keys_to_owner`, `paste_to_owner`, `text_align`, `max_height`, 文字と色の指定。後から変える `set_…` もあります。
- カーソル: `move_to_start`・`move_to_end`・`select_all` で動かし、`is_cursor_at_start`・`is_cursor_at_end` で位置を読みます。`insert` は、打ったときと同じく選択を置き換えてカーソルの位置に文字を入れます（`Change` は送りません）。Prompt Input の履歴（↑↓）のために足しました。
- 枠まで要るときは、Form の `egpui::form::Input`・`Textarea` か `LockInput` に渡せば、EasyUI の枠と focus の輪が付きます。

## 部品ごとの「EasyUI との違い」

### DrawCheckbox

- 箱の `scale` の keyframes は、中心を保ったまま幅と高さを変えて写した。印の `scale` は描く大きさにした（GPUI に `transform` が無いため）。
- 印は `canvas` で描き、2 本の線を `pathLength` の分だけ描く。線の端と折れ目は丸い quad で丸めた（GPUI の path の線は端が四角いため）。
- 中間の状態の棒の `scaleX` は、幅 10px の箱の中で、左の端から幅を伸ばして写した（`transformOrigin: left center`）。
- 見えない `<input type="checkbox">`（`sr-only`）は、大きさ 0 の要素に focus handle を持たせて写した。Tab で止まり、Space で切り替わり、Enter で周りの Form を送信する。輪（`peer-focus-visible:ring-2`）は Tab で来たときだけ出る。箱を押すと切り替わり、それまで focus を持っていた欄から focus が外れる（ブラウザーで `<div>` を押したときと同じ）。label を押すと、輪を出さずに checkbox に focus する。

### LockInput

- 輪の `scale`（0.94 → 1）は、四辺を中心へ寄せる量と、角丸と影の広がりを変えて写した。
- 内側 1px の `box-shadow` は、欄に重ねた層の 1px の border にした（GPUI の影は外側だけのため）。
- `leftIcon`・`rightIcon` は `Icon` で受け、LockInput が色を付ける（GPUI の svg は親の文字の色を使わないため）。
- label の `tracking-tight`（字間）は `text::TrackedText` で描き、箱の幅で折り返す（GPUI の文には字間が無いため）。
- `disabled` は `TextInput` の `disabled` にした（`<input>` に渡る属性のため）。

### Expandable Search

- 箱を押すと 100ms 後に欄へ focus する（元の `setTimeout(…, 100)` のとおり）。Tailwind の `sm:` は幅 640px 以上の窓にした。

### iOS-style Search Bar

- React の `value` と `onChange` の組は、bar が `TextInput` に文字を持ち、変わるたびに `on_change` へ知らせる形にした。外から入れるときは `set_value`。
- クリアボタンの `scale`（0.8 → 1）は、中心を保って大きさを変えた。
- `collapsedWidth`・`expandedWidth` は GPUI の長さ（px・rem・親の幅の割合）。同じ種類の間は動き、px と割合の間は一度に変わる。

### OTP Input

- `value` は最初の番号にし、外から変えるときは `set_value`。React の controlled な `value` のように、親が新しい値を渡すまで箱が変わらない動きはしない。
- 数字を入れたときの pop（`scale: [1, 1.25, 1]` を spring で）は写していない。framer-motion の spring は最初と最後の keyframe（1 と 1）しか使わないので、easyui.site でも箱は動かない。サイトが読み込む framer-motion のコードを読んで確かめた。
- `className`・`boxClassName` は無い（GPUI に class 名が無いため）。

### Form

- 欄の部品は `egpui::form` の下に置き、crate の root には `Form…` の 6 つだけを出した。`Input` や `Switch` を root に置くと、その種類の部品がほかに無いように読めるため。
- `Form` は、1 行の欄・checkbox・radio・閉じた select で Enter を押すと送信する（ブラウザーと同じ）。送信ボタンは自分の `on_click` から同じ処理を呼ぶ（GPUI に `type="submit"` が無いため）。`noValidate` は切るものが無い。
- `FormItem` の `error` は無い（EasyUI も受け取るだけで使っていない）。
- `FormMessage` は文を `error` で受け、消える間はその文を表示し続ける。
- `FormLabel` の `htmlFor` は `html_for`（押すと focus する `FocusHandle`）。中身は文で受け、`tracking-tight` を `text::TrackedText` で描いて箱の幅で折り返す。何行にもなるラベルでは、`*` が一番長い行の右に並ぶ（ブラウザーでは最後の語の後ろ）。`*` を flex の行に並べているため。
- focus の輪: 文字の欄と `Select` は、focus の間ずっと輪が出る（ブラウザーと同じ）。`Switch`（`<button>`）は Tab で来たときだけ `focus-ring` が出て、押すと輪を出さずに focus する。`Checkbox`・`RadioGroupItem` の `sr-only` の `<input>` は大きさ 0 の要素にした。Tab で止まり、輪は出ない。箱を押しても focus は来ず、label を押すと来る。
- `Select` のキーは macOS の `<select>` に合わせた。閉じているとき Space と ↑↓ で開き、Enter で Form を送信する。開いているとき ↑↓ で動き、Enter と Space で選び、Escape で閉じる。文字を打って項目へ飛ぶ動きは写していない。
- `Textarea` の `resize-y` は無い。高さは 90px（`min-h-[90px]`。2 行分の高さはそれより低い）で、中がスクロールする。
- `Select` の一覧は、ブラウザーでは OS が描く。ここでは欄の下に Theme の色のパネルを出し、選んだ項目に印を付けた。`children`（`<option>`）は `SelectOption` で受ける。
- `RadioGroupItem` の点は、前に選んでいた項目から滑って移る（`layoutId`）。同じ `name` の項目が同じ親の中にあるときに動く。`RadioGroup` は、矢印キーで選び直すことと、Tab で止まる場所を 1 つにすることも、ブラウザーの radio と同じにした。
- アイコン（`Input::left_icon` など）は `Icon` で受け、欄が `text-subtle` の色を付ける。

### Combobox

- `value` は `set_value`、`defaultValue` は `default_value`。`onValueChange` には選んだ値を渡し、`null` は渡さない（EasyUI も選んだ値でしか呼ばない）。
- パネルの `scale`（入るとき 0.96 → 1、出るとき → 0.97）は写さず、opacity だけ動かした（中身ごと縮める `transform` が無いため）。
- 選択肢の `icon` は `IconName` で受け、行の文字の色で 16px に描く（`[&>svg]:size-4` と `currentColor` のとおり）。大きさも色も行が決めるので、名前だけを受ける。
- 検索に当たった部分の下線は、文字のすぐ下に引く（GPUI に `underline-offset` が無いため）。
- 全体の CSS の `:focus-visible` の outline（`indicator_active` 2px、2px 外）は、検索欄の周りに出し、上の辺はパネルの端で切れる（`overflow-hidden` が切るのと同じ）。ボタンには、Enter か Escape で一覧を閉じたときと Tab で来たときだけ、輪と outline を出す。項目をクリックして閉じたときは出ない（easyui.site で確かめた）。
- パネルは `deferred` でページの上に描くので、GPUI の Tab の並びでは検索欄が最後になる。開いている間は、ボタンからの Tab で検索欄へ移り、検索欄からの Tab と Shift+Tab はボタンの前後へ移る（DOM の並びのとおり）。Combobox の次の要素からの Shift+Tab は、検索欄ではなくボタンへ移る。
- `className`（`w-64`）は無い。幅は 256px。
- 選択肢が `max-h-64` を超えると、ページの 6px のスクロールバー（`index.css` の `::-webkit-scrollbar`）を、共通の `scrollbar::Scrollbar` で描く。パネルの角の丸みで切れ、つまみは引っ張れて、hover で `--border-hover` になる。

## 見本との見た目の比較

gallery の画像（2 倍）の画素と、easyui.site の見本の `getBoundingClientRect()`・`getComputedStyle()` を、暗い表示と明るい表示の両方で数で比べました。動きは、動きを止めない形で開いた見本で毎フレームの値を記録し、`Spring::at` と ease の式で出した同じ時刻の値と比べました。見本の動きは、gallery の式より 1 こま（8〜16ms）遅れて始まります（framer-motion が次のフレームで動き始めるため）。その分をずらして比べています。

hover は、gallery の画像の上でマウスを動かせないので、元の class の色と時間を写していることをコードで確かめました。disabled の形が出ている見本は Combobox の Vite（薄さ 0.4）だけで、同じでした。

すべての部品に共通して残る違いが 2 つあります。

- easyui.site は body に `letter-spacing: -0.011em`（16px で −0.176px）を付けていて、GPUI には字間が無い。文字の幅が少し広くなる（iOS-style Search Bar のカードの幅 410.4px が 419px、DrawCheckbox の項目の間が 1〜2px）。
- gallery の画像を書き出すときは窓が前に出ないので、GPUI の `cx.on_focus` が呼ばれない。Expandable Search は、focus の知らせで広がるので、画像の上では広がらない。広げた形は、一時的に最初から広げた build で写して比べた（commit していない）。

### Expandable Search

- 同じだったこと: 閉じた箱（160×36、地 `#0e0e0e`、枠 `#1f1f1f`、角丸 14、`shadow-xs`）、⌘K の kbd（31.8×21）、下の文の位置。広げた箱（280×36、地 `#141414`、枠 `#4a4a4a`）、placeholder、入力欄の 2px の輪、クリアボタン（18×18、2px 外に 2px の outline）。明るい表示でも箱は `#0e0e0e` のまま（見本も同じ）。幅の動き（`springSnappy`）は、同じ時刻で 0.5px 以内。
- 直したこと: 枠と地の色の途中の値。見本（framer-motion 13）は 2 つの色を sRGB のまま直線で混ぜていて、`motion::mix` はそれより明るい色を出していた（34ms で枠の R が、見本 40、前の gallery 44）。`motion::mix_css` で混ぜるようにした。
- 残る違い: 共通の 2 つだけ。

### iOS-style Search Bar

- 同じだったこと: カードの高さ 138、pill（220×40、focus すると 340×40、入力欄 284×24）、地と枠の色、入力欄の 2px の輪、クリアボタン（20×20、1px の白い輪）、明るい表示の色。幅の動き（`springSmooth`）と、クリアボタンの不透明さ（easeOut の 0.15 秒）。
- 直したこと: クリアボタンの大きさ（0.8 → 1）を、easeInOut から easeOut にした。見本で測ると、不透明さより 1 こま遅れて easeOut で動いていた（54ms で進みが、見本 0.445、easeOut 0.454、easeInOut 0.196）。
- 残る違い: カードの幅（字間）。pill の枠と地の色の `transition-all duration-200` は、この Mac の Chrome では CSS の transition が止まっていて測れないので、Tailwind の 0.2 秒で写していることをコードで確かめた。

### LockInput

- 同じだったこと: label（14px、行 20px、500）、欄（384×44、角丸 14、地と枠の色）、focus の輪（2px、暗い表示 `#f2f2f3` の 0.2、明るい表示 `#0a0a0a` の 0.15）、内側 1px の枠（暗い表示 `#343438`、明るい表示 `#d4d4d8`）、入力欄の outline（2px 外に 2px）。
- 直したこと: (1) gallery のページで、欄が窓の右の端まで広がっていた。taffy が `max_w` の箱の中を `max_w` の前の幅で並べるため。幅 384px の箱に入れた。(2) focus の輪を GPUI の影で描いていて、欄の中も輪の色で塗られていた（GPUI の影は要素の内側も塗る）。`focus::outline` の線で描くようにした。
- 残る違い: 共通の 2 つと、label の `tracking-tight`。

### OTP Input

- 同じだったこと: 箱（40×48、間 8px、角丸 11.2）、暗い表示の地 `#1c1c1f` と枠 `#29292c`、明るい表示の地 `#e5e7eb` と枠 `#fff` と focus の枠 `#7c3aed`、最初の箱の outline、数字（18px、500）。3 つ入れると 4 つめの箱に focus が移る。数字を入れても見本の箱の大きさが 1 のまま動かないことも、毎フレームの値で確かめた。
- 直したこと: なし。
- 残る違い: 共通の 2 つだけ。

### DrawCheckbox

- 同じだったこと: 箱 16×16、label が 10px 右、項目の間 20px、入れた箱と外した箱の色（暗い表示と明るい表示）、中間の棒（10×2）、Tab の輪（地の色 2px の外に青 2px）。動きは、箱の大きさ（`[0.9, 1.04, 1]`、0.32 秒）、印の大きさ（`[0.6, 1.18, 1]`、0.36 秒）、線の長さ（0.28 秒）、印の不透明さ（easeOut の 0.12 秒）が、どれも 0.01 以内で重なった。
- 直したこと: 箱の地と枠の色の途中の値を、sRGB の直線で混ぜるようにした（19ms で地の R が、見本 169、前の gallery の式 198）。
- 残る違い: 共通の 2 つだけ。

### Form

- 同じだったこと: カード（448×385、角丸 25.2、地と枠の色）、欄と select の位置と高さ 40、区切り線、checkbox 16×16、Switch 36×20 と丸の位置、送信ボタンの高さ 40 と色、暗い表示と明るい表示。focus の形（欄の枠 `#343438` と 2px の青い輪と 1px の outline、Switch と送信ボタンの 1px 外の 1px の outline）。動きは元と同じ `springSnappy` と Tailwind の時間。
- 直したこと: なし。
- 残る違い: 共通の 2 つと、select の一覧（ブラウザーでは OS が描くので比べていない）。

### Combobox

- 同じだったこと: ボタン（256×40、角丸 14、暗い表示と明るい表示の色）、focus の輪、開いたパネル（ボタンの 8px 下、高さ 299、角丸 19.6、枠）、検索の行の高さ 41、選んだ行（高さ 52）の地の色と印、Vite の薄さ。開く動き（spring 520/38/0.7）の不透明さは同じ時刻で 0.005 以内、閉じる動き（easeOut の 0.1 秒）も同じ。
- 直したこと: 見本の一覧には 6px のスクロールバーが出ていて、行の幅が 240px だった。gallery はスクロールバーが無く、行の幅が 246px だった。溝（`--bg`）とつまみ（`--border`、丸）を描き、行の幅を 240px にした。つまみの高さ 244.5 も見本と同じ。
- 残る違い: パネルの `scale`（0.96 → 1）と、つまみを引っ張れないこと（上の「EasyUI との違い」）。パネルが薄い間は、GPUI の影が要素の内側も塗るので、パネルの中に影の色が少し透ける。

## 共通の部分をまとめたあとの比較

4 つのセッションが群ごとの関数を共通の部分にまとめたあと（`docs/porting/merge.md`）、feat/easyui-all の 63deb53 を取り込んだ build で、7 部品をもう一度見本と比べました。途中で、統合のセッションが足した 136ce8f（`TrackedText` の折り返しと「…」）、0d02144（flex の行の中の折り返し）、6b50ae3（画像を別のスレッドで書く）も取り込みました。

比べ方は次のとおりです。

- gallery は `EGPUI_SHOT`（起動から 4000ms）と `EGPUI_SCRIPT`（押す・マウスを乗せる・Tab・文字を打つ）で写し、見本は Chrome で同じ操作をして、`getBoundingClientRect()`・`getComputedStyle()` と画面を比べた。暗い表示と明るい表示の両方で比べた。
- gallery の欄は幅 980px、見本の欄は幅 740px（窓 1108px）なので、横の位置は欄の真ん中からの距離で比べた。
- 動きの途中: 押して離してから画像に写るまで、100〜160ms かかった（Combobox のパネルの不透明さを、spring の式で時刻に直した）。それより早い途中は写らない。途中の画像は 2〜3 回写して、写った値が式の上にあることを確かめた。
- 7 ページで、部品を押してから Tab・Enter・Space・Escape を送り、もう一度押して Space・Enter・Escape を送った。どのページも最後まで動き、panic は無かった。
- hover: `EGPUI_SCRIPT` の `move` でマウスを乗せて写した。元の class に hover のある 4 か所（Combobox のボタン、iOS-style Search Bar の pill、Form の欄と Select）は、どれも見本と同じ色になった（下の部品ごとの節）。

前の比較のあとで変わったこと（`TrackedText`・`Scrollbar`・`TruncatedText`・`ShadowSize`・`layout::on_bounds`・`keyed_focus`・`with_motion`・gallery の欄の置き方）は、どの部品でも見本との違いを増やしていませんでした。直したのは、前から残っていた違いと、今回の写し方で見えるようになった違いです。

すべての部品に共通して残る違いは 3 つです。

- easyui.site の body の `letter-spacing: -0.011em` は、共通の決まりどおり付けていない（crate の doc）。文字の幅が少し広くなる（iOS-style Search Bar のカードが約 8px 広い。DrawCheckbox の 3 つの項目の幅 349px、見本 342.3px）。
- 見本の欄は、見本だけを縦の真ん中に置く。gallery のページは見本の下に props を変えた見本を並べるので、高さが欄を超えるページは、欄の上の端（p-8 の 32px）から並ぶ。見本の中の並びは同じ。縦の位置が同じだったのは、見本だけで欄を超える OTP Input・Combobox・Form。違ったのは、見本の上の端が見本で LockInput 137px・Expandable Search 138px・iOS-style Search Bar 103px・DrawCheckbox 163px の所にある 4 つ（gallery はどれも 32px）。
- 写すときは窓が前に出ないので、GPUI が `on_focus` を呼ばない（GPUI は、窓が前にある間だけ focus の知らせを送る）。focus の知らせで広がる Expandable Search は、Tab で focus しても画像の上では広がらない。押すと広がる（押した処理でも広げる）。

### Combobox

- 同じだったこと: ボタン（256×40、欄の上から 40px、文字の左の端も同じ）、開いたパネル（ボタンの 8px 下、高さ 299）、検索の行 41、選んだ行 52、6px のスクロールバー（溝は暗い表示 `#111113`・明るい表示 `#fafafa`、つまみは `#29292c`・`#e4e4e7`、つまみの高さ 244.5）、暗い表示と明るい表示の色、hover の枠（暗い表示 `#404040`、見本 `oklch(0.371 0 0)`＝neutral-700。明るい表示 `#d4d4d4`）、Tab の輪。開く途中は、3 回とも不透明さ 0.79〜0.93 が写った。spring（520/38/0.7）の式では、離してから 107〜158ms の値。閉じる途中は 3 回のうち 1 回だけ写った（不透明さ 0.21。0.1 秒の easeOut で 61ms の値）。
- 直したこと: なし。共通の `Scrollbar`・`TruncatedText`・`ShadowSize::Lg` に換わったあとも、前の比較と同じ値だった。
- 残る違い: パネルの `scale`（上の「EasyUI との違い」）。

### Expandable Search

- 同じだったこと: 閉じた箱（160×36）と色、明るい表示、押して広がった箱（280×36、地 `#141414`、枠 `#4a4a4a`、placeholder、入力欄の 2px の outline、⌘K の kbd）。前の比較では写すときに広がらなかったが、今回は押すと広がり、見本の画面と並べて同じだった。広がる途中は 3 回のうち 2 回が同じ形（幅 248px、枠 `#3f3f3f`）で、幅も枠の色も 0.73 進んでいた（元の 1 つの spring で両方を動かす作りのとおり）。
- 直したこと: なし。
- 残る違い: 共通の 3 つ。

### iOS-style Search Bar

- 同じだったこと: カードの高さ、pill（220×40、押すと 340×40）、色、入力欄の輪、文字を入れたときのクリアボタンと「Active query」の行、明るい表示、hover の枠（`#343438`・`#d4d4d8`。地は変わらない。`hover:bg-surface-hover` はクリアボタンの指定）。Tab でも広がった（描くときの `is_focused` で決めているので、窓が前に無くても広がる）。
- 直したこと: なし。
- 残る違い: 共通の 3 つ。

### LockInput

- 同じだったこと: 欄（384×44、x 518〜902）、暗い表示と明るい表示の色、Tab で focus したときの輪と outline、押した所に来るカーソル。
- 直したこと: (1) label の `tracking-tight` を `TrackedText` で付けた。「Email」の字の幅は 33.5px（見本の文の幅は 34.24px で、字の外の余白を含む）。長い label は、見本と同じ語の後で折り返した（行の幅 342・125px、見本 342.83・126.2px、行の間 20px）。(2) Tab で入ると、見本は欄の文字を全部選ぶ。gallery はカーソルを最後に置いていた（下の TextInput で直した）。
- 残る違い: 共通の 3 つ。

### OTP Input

- 同じだったこと: 箱の位置（欄の真ん中から −140px から 48px おき、上から 208px）、40×48、暗い表示の地 `#1c1c1f` と枠 `#29292c`、最初の箱の outline（2px、2px 外、`#3b82f6`）、3 つ入れると 4 つめに focus が移ること、明るい表示の紫の枠。
- 直したこと: なし。
- 残る違い: 共通の字間だけ。

### DrawCheckbox

- 同じだったこと: 3 つの項目の並びと色（暗い表示と明るい表示）、Tab の輪、押した途中（2 回とも同じ形で、地 `#c8c8c9`、箱が少し小さい）と終わりの形。
- 直したこと: 中間の状態の棒が、箱の真ん中から両側へ伸びていた。見本の `scaleX` は `transformOrigin: left center` なので、左の端から伸びる。棒を幅 10px の箱に入れ、起動直後の画像で、棒の左の端が 785pt のまま 9px から 10px へ伸びることを確かめた。
- 残る違い: 共通の 3 つ。

### Form

- 同じだったこと: カード（欄の上から 48px）、欄・Select・区切り線・checkbox・Switch・送信ボタン、明るい表示、hover の枠（欄と Select が `#343438`、見本も `rgb(52, 52, 56)`）、Tab の輪、Select の一覧の位置（欄のすぐ下。`layout::on_bounds` に換わったあとも同じ）。
- 直したこと: (1) FormLabel の `tracking-tight` を付けた。ラベルの文の幅は、見本との差が 0.5px 以内になった。「Project Name」の後ろの `*` は x=588.5（見本 587.55）。初めは `TrackedText::wrap` を flex の行に置くと 2 行に分かれて 2 行目が欄に重なったので、統合のセッションに知らせた。直った 0d02144 を取り込んで、折り返す形にした。(2) Tab で欄に入ったときに文字を全部選ぶ（TextInput）。
- 残る違い: 何行にもなるラベルの `*` の位置（上の「EasyUI との違い」）。ほかの群の Login と Sign Up も同じ FormLabel を使うので、label に字間が付いた。Sign Up を写して、崩れていないことを確かめた。

### TextInput（LockInput・Form・iOS-style Search Bar・Expandable Search・Combobox の検索欄）

- 直したこと: Chrome は、Tab で 1 行の `<input>` に入ると文字を全部選ぶ。押したとき・label を押したとき・`focus()` では選ばない。TextInput は、focus がキー（`focus::tab`・`focus::focus_from_key`）で来たときだけ全部を選ぶようにした。また、選択の色を、easyui.site の body の `selection:bg-accent/25` と同じ `Theme::accent` の 25% にした（前の既定は `indicator_active` の 35% の青）。暗い表示 `#4f4f50`、明るい表示 `#b7b7b8` で、見本の色の式と同じ。
- 作り: GPUI は窓が前に無いと `on_focus` を呼ばないので、描く前に focus が来たかを見る。キーで来たかは、窓の mouse down（`window.on_mouse_event`）とキー（`cx.intercept_keystrokes`）のどちらが最後かで見分ける。`focus::tab` はキーの伝わりを止めるので、`observe_keystrokes` には Tab が届かない。

## 決めたことと理由

- **Entity にした部品と RenderOnce にした部品**: 自分で文字を持つ部品（`ExpandableSearch`・`IOSSearchBar`・`OTPInput`・`Combobox`）は Entity にした。`<input>` の属性を受けて枠を描くだけの部品（`LockInput`・`form::Input`・`form::Textarea`）は、親が持つ `Entity<TextInput>` を受ける RenderOnce にした。React で `<input>` に渡していた `value`・`placeholder`・`disabled` を、そのまま `TextInput` に持たせるため。
- **Form の送信を GPUI の action にした**: Chrome で確かめると、checkbox と閉じた select の Enter は送信し（1 行の欄の Enter が送信するのはブラウザーの決まり）、Switch（`type="button"`）の Enter は切り替えだけ、送信ボタンの Enter は 1 回だけ送信した。前の Form は Enter のキーが届くと送信していたので、focus のある Button で Enter を押すと、Form の送信と Button の click で二度送っていた。そこで、送信する欄だけが `form::submit` で action を送り、Form がそれを受ける形にした。Enter を自分で使う部品（Combobox の検索欄、`on_submit` のある iOS-style Search Bar）は、元の `preventDefault()` のとおり `form::keep_from_submitting` で送信を止める。
- **Checkbox と Radio の `<input>` を大きさ 0 の要素にした**: easyui.site では、DrawCheckbox の箱を押すと focus は body に移り、label を押すと checkbox に focus が来た（`:focus-visible` は偽）。箱に focus handle を付けると押したときに focus を取ってしまうので、見えない `<input>` と同じく、押せない大きさ 0 の要素に付けた。
- **ボタンは押すと focus を取り、輪は Tab で来たときだけ**: 共通の `focus::is_focus_visible` の形に換えた（Expandable Search・iOS-style Search Bar のクリアボタン、Switch、Combobox のボタン）。前は押したときに focus を取らせない形だった。Form の Input のパスワード表示ボタンは `tabIndex={-1}` なので、Tab では止まらず、押すと focus を取る。
- **Combobox の Tab と Escape**: 元の動きどおり、Tab では一覧を閉じない。一覧が開いている間は、どこに focus があっても Escape で閉じてボタンに戻す。元の `usePopover` が document の keydown を聞くのに合わせて、`observe_keystrokes` で受けた。
- **framer-motion の、duration だけを書いた transition の ease**: easyui.site が読み込む framer-motion 13.1.0 のコードを読み、opacity などは easeOut、`scale`・`x` などは easeInOut と読んだ。3 回目の作業で見本の値を毎フレーム記録すると、iOS-style Search Bar のクリアボタンも Combobox のパネルも、`scale` は easeOut で動いていた。DrawCheckbox の印の opacity、iOS-style Search Bar のクリアボタンの opacity と `scale` を easeOut にした。
- **色の途中の値は `motion::mix_css`**: CSS の transition で動く色に加えて、framer-motion の `animate` で動く色（DrawCheckbox の箱、Expandable Search の箱）も、見本で測ると sRGB のまま直線で混ざっていたので、`motion::mix_css` にした。
- **全体の CSS の focus の outline を写した**: EasyUI の `index.css` は、focus された `a`・`button`・`input`・`textarea`・`select`・`[tabindex]` に、2px の `--indicator-active` の outline を 2px 外に描く。部品の `outline-none` はこの決まりより前に来るので消せない（`focus-visible:outline-none` は消せる）。iOS-style Search Bar の入力欄は `focus-visible:outline-none` で outline を消し、`focus-visible:ring-2` の 2px の輪を出す（`focus:ring-0` より後に来るので勝つ。easyui.site で確かめた）。
- **FormLabel を文で受けるようにした**: 字間を付ける `TrackedText` は文を受ける。AGENTS.md では children（ReactNode）を `impl IntoElement` で受けるが、label の中身は文なので、`impl Into<SharedString>` にした。FormLabel を使うほかの群の Login と Sign Up も文を渡していて、そのまま build が通る。
- **選択の色を easyui.site の body に合わせた**: 見本の部品は、どれも body の `selection:bg-accent/25 selection:text-text-primary` の上で見える。TextInput の既定をこの色にした。部品ごとに変えるときは `selection_color`。
- **easyui.site のおかしな所はそのまま写した**: DrawCheckbox は、暗い表示でも印が白く、`#f2f2f3` の箱の上でほぼ見えない。OTP Input は、暗い表示では focus しても枠が紫にならない（`dark:border-border` が `focus:border-[#7C3AED]` に勝つ）。どちらも easyui.site で同じ見た目であることを確かめた。

## 共通の部分への提案

統合する側で直してほしい点です。群の中では直していません。

1. **キーで focus した記録が、クリックのあとも残る**: `focus::tab`・`focus::focus_from_key` が記録した handle は、次にキーで focus を移すまで残る。Tab でボタンに来て、ほかを押し、またそのボタンを押すと、クリックで focus したのに輪が出る。窓の一番外の要素の mouse down で記録を消すとよい。
2. **focus を持つ要素が消えたら、窓の一番外の要素に focus を戻す**: Expandable Search のクリアボタンは押すと消え、iOS-style Search Bar は Escape で `window.blur()` する（元の `blur()` のとおり）。どちらも focus を持つ要素が無くなり、crate の説明のとおり、窓の一番外の要素に Tab が届かなくなる。ブラウザーでは body が focus を持ち、Tab で続けられる。gallery の一番外の要素で `cx.on_focus_lost` を受け、自分の handle に focus するとよい。
3. **`Tween::ease_in_out` の説明を直す**: 「framer-motion で duration だけの transition は easeInOut」は、easyui.site では当たらなかった。測った値では、`opacity` も `scale` も easeOut で動く（上の「決めたことと理由」）。`x`・`y` は測っていない。ほかの群も、duration だけの transition に `Tween::ease_in_out` を使っている所が無いか見てほしい。
4. **`deferred` の要素は Tab の並びで最後になる**: GPUI の Tab の並びは描く順なので、`deferred` で上に描いたパネルの中の欄は、ページの最後の tab stop になる。Combobox は自分で並びを直したが、ほかの群の popover や menu でも同じことが起きる。
5. **`expandable_search::SM` を `tailwind::BREAKPOINT_SM` に置き換える**: merge-layout で置き換えられた（済み）。
6. **この Mac の Chrome は「視差効果を減らす」が有効**: easyui.site は `<MotionConfig reducedMotion="user">` なので、この Chrome では framer-motion の `scale`・`x`・`y` が動かず、CSS の transition も 0.01ms になる。ほかの群が Chrome で動きを確かめるときは、動かないのが元の動きなのかを、コードでも確かめてほしい。transition の途中の値を読まないよう、読む前に少し待つ必要もある。JS の `matchMedia` を差し替えて開いた見本でも、CSS の `@media (prefers-reduced-motion: reduce)` は効いたままなので、CSS の transition の途中の値は測れない。
7. **GPUI で輪を描くときの 2 点**: GPUI の `box-shadow` は要素の内側も塗るので、背景の無い要素の周りの輪は border の div で描く必要がある。また absolute の子の位置は親の border の内側から測られるので、輪は border の無い外側の div に置く。（`focus::outline`・`focus::outline_with_border` が入ったので、群 inputs はそれを使った。）
8. **`motion::mix` を framer-motion 13 の混ぜ方に直す**: easyui.site の framer-motion 13 は、`animate` で動かす色を sRGB のまま直線で混ぜていた（Expandable Search の hex の色も、DrawCheckbox の CSS 変数の色も）。`motion::mix` の説明は「framer-motion の混ぜ方」で、光の強さで混ぜるので、途中の色が見本より明るい側に寄る。ほかの群（`animated_file_upload`・`focus_mode`・`wallet_balance`・`text_scramble_decoder` など）も使っている。統合のセッションに送った。（`motion::mix` が sRGB の直線になった。済み）
9. **gallery は起動したとき何も focus を持たない**: 起動してすぐの Tab は、どこにも focus を移さない（欄の空いた所を押すと、次の Tab から移る）。ブラウザーでは、読み込んだあとの最初の Tab で最初の要素へ移る。`examples/gallery/main.rs` の窓の一番外の要素に、起動したときに focus するとよい。gallery の最初の tab stop は上の「Light」ボタンなので、部品へは Tab を 2 回押す。
10. **写すときは `on_focus` が呼ばれない**: 写すとき窓が前に出ないので、GPUI は focus の知らせを送らない。`on_focus` で動く部品（Expandable Search の Tab）は、画像で比べられない。窓を前に出して写せるとよい。TextInput の全部を選ぶ処理は、`on_focus` を使わず、描く前に focus を見る形にした。
11. **`observe_keystrokes` には、伝わりを止めたキーが届かない**: `focus::tab` は Tab の伝わりを止めるので、`cx.observe_keystrokes` の observer は Tab で呼ばれない。キーで focus が来たかを知りたい部品は、`cx.intercept_keystrokes`（キーを配る前に呼ばれる）を使う。共通の部分の doc に書いておくとよい。

## commit

部品ごとの commit のほか、1 回目の作業で次を直しました。

- `TextInput` に文字揃え（`text_align`）と貼り付けの受け渡し（`paste_to_owner`）を足す（OTP Input のため）
- 入力の部品に focus の outline を足す
- DrawCheckbox の印の opacity を easeOut にする
- DrawCheckbox の箱を押しても focus を取らないようにする
- DrawCheckbox で Tab を押すと次へ focus が移るようにする

2 回目の作業（キーボードの操作と focus の枠）は、次の commit です。

- Form の送信と欄のキーを、ブラウザーと同じにする（`TextInput` の Tab と Enter も）
- TextInput に、カーソルの位置を読む API と、先頭へ動かす API と、文字を差し込む API を足す
- DrawCheckbox の focus とキーを、ブラウザーの checkbox と同じにする
- LockInput の label を押すと欄に focus するようにする
- Combobox のキーと focus の枠を、EasyUI と同じにする
- Expandable Search のクリアボタンに Tab で届くようにする
- iOS-style Search Bar の入力欄に輪を出し、クリアボタンに Tab で届くようにする

3 回目の作業（見本との比較）は、次の commit です。

- LockInput の focus の輪が欄の中を塗らないようにする
- LockInput のページの欄の幅を見本と同じ 384px にする
- Combobox の一覧にページと同じスクロールバーを描く
- iOS-style Search Bar のクリアボタンの大きさを easeOut で動かす
- Expandable Search と DrawCheckbox の色の変わり方を sRGB の直線にする

4 回目の作業（共通の部分をまとめたあとの比較）は、次の commit です。

- DrawCheckbox の中間の状態の横棒を左の端から伸ばす
- LockInput と Form のラベルに tracking-tight の字間を付ける
- LockInput のラベルを箱の幅で折り返す
- FormLabel のラベルを箱の幅で折り返す
- TextInput に Tab で入ったときに文字を全部選ぶ
- 群 inputs の報告に共通の部分をまとめたあとの比較を書く
