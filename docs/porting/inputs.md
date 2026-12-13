# 群 inputs の報告

群 inputs の 7 部品と、文字入力の部品 `TextInput` を作りました。統合する側に直してほしい共通の部分は、「共通の部分への提案」の 6 点です。

- ブランチ: `feat/inputs`（push していません）
- 確かめたこと: `AGENTS.md` の「確かめる」の 4 コマンドが通り、gallery を部品ごとのページから開いて 5 秒落ちないこと。画面を撮れないので、押す・打つ・Tab で移るといった操作は手で試していません。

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

群の中だけで使う共通の部分は `src/focus.rs`（focus の outline を描く関数と、Tab で次へ移す関数）です。

## TextInput の使い方（2 回目のセッション向け）

詳しくは `src/text_input/mod.rs` の doc にあります。要点は次のとおりです。

- `cx.new(|cx| TextInput::new(window, cx).placeholder("…"))` で作って view が持ち、`cx.subscribe_in` で `TextInputEvent` を受けます。
- `TextInputEvent` は `Change`・`Enter`・`Focus`・`Blur` のほか、欄が使わないキーを持ち主に渡す `Up`・`Down`・`Left`・`Right`・`Escape`・`Tab { shift }`・`BackspaceAtStart`・`Paste` です。Command Menu や Combobox の ↑↓ は `Up`・`Down` で受けます。
- 枠・背景・余白は描きません。包む部品が描きます。文字の大きさと行の高さは、親の要素に付けた値を受け継ぎます。
- 包む部品は、枠の `on_mouse_down` で `input.read(cx).focus(window)` を呼びます。欄の外を押すと、ブラウザーと同じく focus が外れます（`keep_focus` で外れないようにできます）。
- 主な builder: `multiline`, `password`, `max_length`, `disabled`, `default_value`, `submit_on_enter`, `tab_navigation`, `arrow_keys_to_owner`, `paste_to_owner`, `text_align`, `max_height`, 文字と色の指定。後から変える `set_…` もあります。
- 枠まで要るときは、Form の `egpui::form::Input`・`Textarea` か `LockInput` に渡せば、EasyUI の枠と focus の輪が付きます。

## 部品ごとの「EasyUI との違い」

### DrawCheckbox

- 箱の `scale` の keyframes は、中心を保ったまま幅と高さを変えて写した。印の `scale` は描く大きさにした（GPUI に `transform` が無いため）。
- 印は `canvas` で描き、2 本の線を `pathLength` の分だけ描く。線の端と折れ目は丸い quad で丸めた（GPUI の path の線は端が四角いため）。
- 中間の状態の棒の `scaleX` は幅にした。
- 隠れた `<input type="checkbox">` は focus handle にした。Tab で箱に focus が来て、Space で切り替わり、focus の間は輪が出る。クリックでは focus を取らない（ブラウザーでもクリックでは `:focus-visible` の輪が出ないため）。

### LockInput

- 輪の `scale`（0.94 → 1）は、四辺を中心へ寄せる量と、角丸と影の広がりを変えて写した。
- 内側 1px の `box-shadow` は、欄に重ねた層の 1px の border にした（GPUI の影は外側だけのため）。
- `leftIcon`・`rightIcon` は `Icon` で受け、LockInput が色を付ける（GPUI の svg は親の文字の色を使わないため）。
- label の `tracking-tight`（字間）は無い（GPUI に無いため）。
- `disabled` は `TextInput` の `disabled` にした（`<input>` に渡る属性のため）。

### Expandable Search

- 箱を押すと 100ms 後に欄へ focus する（元の `setTimeout(…, 100)` のとおり）。Tailwind の `sm:` は幅 640px 以上の窓にした。
- クリアボタンには focus が来ない。Tab は欄からその先へ移り、ボタンの `:focus-visible` の outline は出ない。

### iOS-style Search Bar

- React の `value` と `onChange` の組は、bar が `TextInput` に文字を持ち、変わるたびに `on_change` へ知らせる形にした。外から入れるときは `set_value`。
- クリアボタンの `scale`（0.8 → 1）は、中心を保って大きさを変えた。
- `collapsedWidth`・`expandedWidth` は GPUI の長さ（px・rem・親の幅の割合）。同じ種類の間は動き、px と割合の間は一度に変わる。
- クリアボタンには focus が来ない。`focus-visible:ring-1` は出ない。

### OTP Input

- `value` は最初の番号にし、外から変えるときは `set_value`。React の controlled な `value` のように、親が新しい値を渡すまで箱が変わらない動きはしない。
- 数字を入れたときの pop（`scale: [1, 1.25, 1]` を spring で）は写していない。framer-motion の spring は最初と最後の keyframe（1 と 1）しか使わないので、easyui.site でも箱は動かない。サイトが読み込む framer-motion のコードを読んで確かめた。
- `className`・`boxClassName` は無い（GPUI に class 名が無いため）。

### Form

- 欄の部品は `egpui::form` の下に置き、crate の root には `Form…` の 6 つだけを出した。`Input` や `Switch` を root に置くと、その種類の部品がほかに無いように読めるため。
- `Form` は、1 行の欄で Enter を押すと送信する（ブラウザーと同じ）。送信ボタンは自分の `on_click` から同じ処理を呼ぶ（GPUI に `type="submit"` が無いため）。`noValidate` は切るものが無い。
- `FormItem` の `error` は無い（EasyUI も受け取るだけで使っていない）。
- `FormMessage` は文を `error` で受け、消える間はその文を表示し続ける。
- `FormLabel` の `htmlFor` は `html_for`（押すと focus する `FocusHandle`）。`tracking-tight` は無い。
- focus の輪: 文字の欄と `Select` は、focus の間ずっと輪が出る（ブラウザーと同じ）。`Checkbox`・`RadioGroupItem`・`Switch` はクリックでは focus を取らず、Tab でだけ focus が来る。Checkbox と Radio は focus しても輪が出ない（focus される `<input>` が `sr-only` で見えないため）。
- `Textarea` の `resize-y` は無い。高さは 90px（`min-h-[90px]`。2 行分の高さはそれより低い）で、中がスクロールする。
- `Select` の一覧は、ブラウザーでは OS が描く。ここでは欄の下に Theme の色のパネルを出し、選んだ項目に印を付けた。`children`（`<option>`）は `SelectOption` で受ける。
- `RadioGroupItem` の点は、前に選んでいた項目から滑って移る（`layoutId`）。同じ `name` の項目が同じ親の中にあるときに動く。`RadioGroup` は、矢印キーで選び直すことと、Tab で止まる場所を 1 つにすることも、ブラウザーの radio と同じにした。
- アイコン（`Input::left_icon` など）は `Icon` で受け、欄が `text-subtle` の色を付ける。

### Combobox

- `value` は `set_value`、`defaultValue` は `default_value`。`onValueChange` には選んだ値を渡し、`null` は渡さない（EasyUI も選んだ値でしか呼ばない）。
- パネルの `scale`（入るとき 0.96 → 1、出るとき → 0.97）は写さず、opacity だけ動かした（中身ごと縮める `transform` が無いため）。
- 選択肢の `icon` は `IconName` で受け、行の文字の色で 16px に描く（`[&>svg]:size-4` と `currentColor` のとおり）。`Icon` が Clone できないため、`Icon` ではなく名前で受けた。
- 検索に当たった部分の下線は、文字のすぐ下に引く（GPUI に `underline-offset` が無いため）。
- 全体の CSS の `:focus-visible` の outline（`indicator_active` 2px、2px 外）は、検索欄の周りに出し、上の辺はパネルの端で切れる（`overflow-hidden` が切るのと同じ）。ボタンには、Enter か Escape で一覧を閉じたときと Tab で来たときだけ、輪と outline を出す。項目をクリックして閉じたときは出ない（easyui.site で確かめた）。
- `className`（`w-64`）は無い。幅は 256px。

## 決めたことと理由

- **Entity にした部品と RenderOnce にした部品**: 自分で文字を持つ部品（`ExpandableSearch`・`IOSSearchBar`・`OTPInput`・`Combobox`）は Entity にした。`<input>` の属性を受けて枠を描くだけの部品（`LockInput`・`form::Input`・`form::Textarea`）は、親が持つ `Entity<TextInput>` を受ける RenderOnce にした。React で `<input>` に渡していた `value`・`placeholder`・`disabled` を、そのまま `TextInput` に持たせるため。
- **全体の CSS の focus の outline を写した**: EasyUI の `index.css` は、focus された `a`・`button`・`input`・`textarea`・`select`・`[tabindex]` に、2px の `--indicator-active` の outline を 2px 外に描く。部品の `outline-none` はこの決まりより前に来るので消せない（`focus-visible:outline-none` は消せる）。easyui.site でも LockInput・OTP Input の箱・Combobox の検索欄に青い outline が出ていたので、群の部品にも描いた。
- **ボタンの類はクリックで focus を取らない**: GPUI は focus を持つ要素を押すと focus を移し、ブラウザーの `:focus-visible` を見分ける仕組みも無い。押しただけで輪が出ないよう、押したときは focus を取らず、Tab で来たときだけ輪を出した。
- **easyui.site のおかしな所はそのまま写した**: DrawCheckbox は、暗い表示でも印が白く、`#f2f2f3` の箱の上でほぼ見えない。OTP Input は、暗い表示では focus しても枠が紫にならない（`dark:border-border` が `focus:border-[#7C3AED]` に勝つ）。どちらも easyui.site で同じ見た目であることを確かめた。

## 共通の部分への提案

統合する側で直してほしい点です。群の中では直していません。

1. **focus の outline と Tab をすべての群に**: 上の `:focus-visible` の outline は、ほかの群の部品（`button` の Button も含む）にも当たる。群の `src/focus.rs` の `focus_visible`・`focus_ring`・`outline` を共通の場所へ移すとよい。また GPUI は Tab に何も割り当てていないので、focus を持つ部品ごとに `focus::tab` を呼んでいる。gallery の `main.rs` で Tab と Shift+Tab を `window.focus_next()`・`focus_prev()` に割り当てる方法もある。
2. **transition の値を `motion` へ**: `ios_search_bar::COLORS_150`（Tailwind の `transition` 150ms）、`lock_input::COLORS_200`（`duration-200`）、`expandable_search::DEFAULT_OPACITY`（framer-motion が opacity に使う既定の tween）、`draw_checkbox::keyframes`（区間ごとに ease を掛ける keyframes）、`expandable_search::SM`（Tailwind の `sm:` の 640px）は、ほかの群も要る値なので、`motion` や `tailwind` に置くとよい。
3. **Tailwind の文字の大きさに行の高さを付ける関数を**: GPUI の `text_sm()` などは文字の大きさだけを変え、行の高さは 1.618 倍のまま。Tailwind では `text-xs` 16px・`text-sm` 20px・`text-base` 24px・`text-lg` 28px なので、部品ごとに `.line_height(px(20.))` を足している。両方を付ける関数が `tailwind` にあるとよい。
4. **`Icon` を Clone できるように**: 選択肢の一覧のようにアイコンを値として持つとき、`Icon` が Clone できないので `IconName` で受けた。
5. **この Mac の Chrome は「視差効果を減らす」が有効**: easyui.site は `<MotionConfig reducedMotion="user">` なので、この Chrome では framer-motion の `scale`・`x`・`y` が動かず、CSS の transition も 0.01ms になる。ほかの群が Chrome で動きを確かめるときは、動かないのが元の動きなのかを、コードでも確かめてほしい。
6. **GPUI で輪を描くときの 2 点**: GPUI の `box-shadow` は要素の内側も塗るので、背景の無い要素の周りの輪は border の div で描く必要がある。また absolute の子の位置は親の border の内側から測られるので、輪は border の無い外側の div に置く。

## commit

部品ごとの commit のほか、作ったあとに次を直しました。

- `TextInput` に文字揃え（`text_align`）と貼り付けの受け渡し（`paste_to_owner`）を足す（OTP Input のため）
- 入力の部品に focus の outline を足す
- DrawCheckbox の印の opacity を easeOut にする
- DrawCheckbox の箱を押しても focus を取らないようにする
- DrawCheckbox で Tab を押すと次へ focus が移るようにする
- クリアボタンに focus が来ないことを doc に書く
