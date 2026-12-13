# inputs-2 群の報告

inputs-2 群の 8 部品（Command Menu・Spotlight Search・Prompt Input・Chat・Model Picker・Code Snippet Deck・FAQ・Smart Comparison）を、EasyUI の値（props と既定値・variant・状態・色・余白・角丸・影・アニメーション）を写して作りました。gallery のページは、easyui.site の部品のページで動く見本と同じ中身です。

変えたのは、この群のファイルと、`src/lib.rs`・`examples/gallery/pages/mod.rs` に足した行だけです。共通の部分（`motion`・`icon`・`icon_names`・`theme`・`tailwind`・`assets`・`button`・gallery の `main.rs`）と、ほかの群のファイルは変えていません。直してほしいところは「共通の部分への提案」の節に書きました。

## 作ったもの

| 部品 | モジュール | gallery（`-- <slug>`） | 型 |
|---|---|---|---|
| Command Menu | `src/command_menu.rs` | `command_menu.rs`（`command-menu`） | `CommandMenu` |
| Spotlight Search | `src/spotlight_search.rs` | `spotlight_search.rs`（`spotlight-search`） | `SpotlightSearch`・`SpotlightSearchItem` |
| Prompt Input | `src/prompt_input.rs` | `prompt_input.rs`（`prompt-input`） | `PromptInput`・`PromptModel`・`PromptSubmit` |
| Chat | `src/chat.rs` | `chat.rs`（`chat`） | `Chat`・`ChatMessageItem`・`ChatAttachment`・`ChatAttachmentKind`・`ChatConversationThread`・`MessageRole`・`MessageStatus` |
| Model Picker | `src/model_picker.rs` | `model_picker.rs`（`model-picker`） | `ModelPicker`・`AIModel`・`ModelBrand`・`ModelPickerVariant`・`demo_models` |
| Code Snippet Deck | `src/code_snippet_deck.rs` | `code_snippet_deck.rs`（`code-snippet-deck`） | `CodeSnippetDeck`・`SnippetItem`・`SnippetParameter`・`SnippetParameterType`・`SnippetParams`・`SnippetValue` |
| FAQ | `src/faq.rs` | `faq.rs`（`faq`） | `FAQ`・`FAQItem`・`FAQIconStyle`・`FAQVariant` |
| Smart Comparison | `src/smart_comparison.rs` | `smart_comparison.rs`（`smart-comparison`） | `SmartComparison`・`ComparisonPlan`・`ComparisonFeature`・`ComparisonCategory`・`ComparisonValue` |

gallery のファイルは `examples/gallery/pages/` の下にあります。8 部品とも、文字入力かフォーカスが要るので `Entity`（`Render`）です。

2 回目に、8 部品のキーボードの操作とフォーカスの枠を EasyUI と同じにしました（`feat/easyui-all` の `focus::tab`・`is_focus_visible`・`focus_from_key` を使う形）。あわせて、群に残っていた写しを共通の部分のものに換えました（`BREAKPOINT_SM`・`BREAKPOINT_MD`、`Tween::tailwind`、CSS の transition の色の `mix_css`、`tw_text_*` と同じ値の `.line_height()` の削除）。

群の中だけで使う部分を 2 つ足しました（`lib.rs` には `mod` で足し、crate の外には出していません）。

- `src/catalog.rs`: EasyUI の部品の一覧（`catalog-index.ts` の `CATALOG_INDEX`）。Command Menu と Spotlight Search が出して検索する項目です。
- `src/path_icon.rs`: SVG の path data を `canvas` に描くアイコン（`PathIcon`）。Prompt Input・Model Picker・Command Menu の、ファイルでない `<svg>` を描きます。GPUI の `svg` は asset のファイルしか描けないためです。円弧（`A`）も読みます。線の端を丸める `round_dot` は、Prompt Input の送信ボタンの輪でも使います。

ほかの群の crate の中のものを、書き換えずに使っています。名前や値が変わると、この群の部品も変わります。

- 1 回目の群: `TextInput`・`dialog::Dialog`・`overlay`（`overlay`・`auto_height`・`trap_tab`・`track_pointer`・`arc_points`・`SpringValue`）

## 決めたことと理由

`AGENTS.md` から決まらなかったところは、次のように決めました。

- **親へのコールバックを呼ぶ時**: 部品の中のクリックから親のコールバックを呼ぶと、親がその場で部品の Entity を書き換えたときに GPUI が panic します（同じ Entity の update の中で update するため）。そこで、閉じる操作（Command Menu・Spotlight Search）は部品が自分で閉じてから呼び、ほかのコールバックは `window.defer` で部品の update の後に呼ぶ形にしました。どの部品でも、親はコールバックの中で `set_*` を呼べます。
- **⌘K**: Spotlight Search の `enableGlobalShortcut` は GPUI の `intercept_keystrokes` にし、フォーカスがどこにあっても ⌘K（Ctrl+K）で開閉します。Command Menu の ⌘K は、EasyUI のとおり開いているときに閉じるだけです。開くのは easyui.site のページ全体の ⌘K（見本の「Press ⌘K anywhere on the page to open」）なので、gallery では、そのページが描かれている間だけ ⌘K で開くようにしました。
- **ブラウザーで見えないもの**: easyui.site を Chrome で開いて、見えないものは描かないことにしました。`-z-10` の `layoutId` の背景（Code Snippet Deck のタブ、Smart Comparison の狭い幅の切り替え）は、親の背景の下になって見えません。inline の `boxShadow` を持つ箱（Model Picker の一覧、Prompt Input のカード）では、Tailwind の `ring-*`・`shadow-*` が消えています。
- **フォーカスの輪**: EasyUI の `index.css` の `:where(a, button, input, textarea, select, [tabindex]):focus-visible` の輪（2px、2px 外）は、部品の `outline-none` では消えず、`focus-visible:outline-none` で消えます。`.focus-ring` を付けた要素は 1px の輪だけになります。これを `src/focus.rs` のとおりに描き分けました。ボタンと `tabindex` の付いた要素は `is_focus_visible` のとき（キーで来たとき）だけ、文字の欄と `<select>` はフォーカスがあればいつも出します（Chrome で、マウスで押した `<select>` も `:focus-visible` になるのを確かめました）。
- **キーで移したフォーカス**: EasyUI が `.focus()` でフォーカスを移す所（一覧を開いたとき・選んで trigger に戻すとき）は、キーで移したときは `focus::focus_from_key`、マウスのときは `FocusHandle::focus` にしました。ブラウザーは、キーの操作の後に script が移したフォーカスにも `:focus-visible` を付けるためです。
- **キーで押したときの click**: GPUI は、フォーカスのある要素の `on_click` を Enter と Space を離したときに呼びます。部品が自分で Space と Enter を受けていた所は外し、GPUI の click にまとめました（両方あると 2 回押したことになるため）。一覧で Enter を押して選ぶと trigger にフォーカスが戻り、離した Enter がそこで click になって一覧が開き直すので、フォーカスを持つボタンの click は、どれも `focus::accepts_click` で、Enter か Space を押したときの要素への click だけを受けます。`role="button"` の div（Smart Comparison のカード）は、ブラウザーがキーで click しないので、元のとおり key down で選び、キーでの click は受けません。
- **`<select>` のキー**: Code Snippet Deck の select は、Chrome の macOS のとおり、閉じているときは ↑↓・Space・Enter で一覧を開き、開いた一覧では ↑↓・Home・End で動かし、Enter と Space で選び、Escape と Tab で閉じます。Chrome の本物の一覧は、送ったキーを受けないので確かめられませんでした。依頼の「`select` の矢印と Enter」と macOS の動きから決めました。
- **行の高さ**: Tailwind v4 の `text-xs` などは自分の行の高さを持ち、`text-[10px]` のような値は親の比をそのまま使います。`text-xs` などは `tw_text_*` にし、それと違う行の高さ（`leading-relaxed` など）だけを `.line_height()` で重ねています。
- **Chat の部品の分け方**: EasyUI の `ChatHeader`・`ChatSidebar`・`ChatComposer` などは、別の型にせず、その props を `Chat` の builder（`title`・`subtitle`・`model_badge`・`placeholder`・`allow_attachments`・`empty_placeholder`・`on_retry`）にしました。GPUI では、子に置いた部品が親の状態（`useChat`）を読めないためです。
- **Prompt Input の送信の失敗**: `onSend` が throw や reject をすると文字が戻る動きは、`on_send` が `false` を返すと戻る形にしました。
- **確かめ方**: 開く・返信中・添付ありなど、操作が要る状態は、一時的に最初からその状態にして 5 秒動かし、元に戻してから commit しました。
- **gallery の開くボタン**: Spotlight Search のページの開くボタンは、見本では `<button>` なので、Tab で止まり、キーで来たときに 2px の枠を出します。Spotlight で Enter を押して閉じると、`Dialog` がフォーカスをこのボタンに戻し、離した Enter で開き直すので、このボタンも `focus::accepts_click` で絞ります。

## 部品ごとの「EasyUI との違い」

8 部品とも、`role`・`aria-*`・`id` の属性、`className`、`prefers-reduced-motion` は写していません（GPUI に accessibility tree が無いためです）。字間（`tracking-*`）も GPUI に無いので写していません。以下では、それ以外の違いを書きます。

### Command Menu

- `isOpen` は `CommandMenu::set_open`。閉じるときは、部品が自分で閉じてから `on_close` を呼ぶ。
- window の `keydown`（⌘K・Escape・↑・↓・Enter）は、検索欄の `TextInputEvent` と panel のキーの処理にした。Escape は `Dialog` が受ける。開いている間はフォーカスが panel の中にあるので、そこで効く。
- 検索欄は、開いた次のフレームでフォーカスを取る（`Dialog` が panel にフォーカスを移した後に `autoFocus` するため）。検索欄の Tab は `Dialog` に渡し、フォーカスを panel の中に留める（`TextInput` に任せると窓全体の次の要素へ移る）。
- Enter で選ぶと、EasyUI と同じく押したときに閉じ、`Dialog` が開く前の要素にフォーカスを戻す。そこが `Button` か、click を `focus::accepts_click` で絞った要素なら、離した Enter では押されない。絞っていない要素は、離した Enter で GPUI が押す（ブラウザーは押したときに click するので起きない）。
- `GithubIcon` は `PathIcon` で描いた。ダイアログの違いは `Dialog` のもの（背景のぼかしが無い）。
- EasyUI と同じく、閉じて開き直しても検索語と選択は残り、↑↓ で選択した行へは一覧がスクロールしない。

### Spotlight Search

- `open` は `SpotlightSearch::set_open`。閉じるときは自分で閉じてから `onOpenChange(false)` と `onClose` を 1 回ずつ呼ぶ（EasyUI は、自分の項目を選んだとき 2 回呼ぶ）。
- `enableGlobalShortcut` は `intercept_keystrokes` にした。⌘K（Ctrl+K）で開閉し、Escape で閉じる。
- 検索欄の Tab は `Dialog` に渡し、フォーカスを panel の中に留める。Enter で選んで閉じたときは、Command Menu と同じく、`Dialog` が戻した先の要素が `focus::accepts_click` で絞っていなければ、離した Enter で押される。
- 項目の `icon` は、crate のほかの項目（`SidebarItem`・`ComboboxOption`）と同じく `IconName` で受ける。EasyUI と同じく、`icon` と `shortcut` は描かれず、`recentSearches` は受けるだけで使わない。
- EasyUI と同じく、選んだ行の背景はすぐに出て（動かす値が無いため）、↑↓ で一覧はスクロールしない。

### Prompt Input

- `onSend` は真偽を返し、`false` で文字と添付が戻る。`onSend`・`onStop`・`onModelChange` は部品の update の後に呼ぶ。
- ファイルは path で渡す（`PromptSubmit::files`）。種類は拡張子から決める。システムのファイルの選択画面は `accept` で絞れないので、合わないファイルは選んだ後で断る（ドロップしたファイルと同じ）。ファイルの貼り付けは無い（GPUI のクリップボードが画像しか渡さず、欄は自分で文字を貼るため）。
- Alt+Enter でも送る。
- 光り（ぼかした conic gradient）は、4 方向に色を付けたぼかした影にした。
- 押したときの `scale`、チップと一覧の `scale` は省いた（チップと一覧は透明度だけが動く）。停止の四角・矢印・輪は、大きさを変えて写した。チップが消えたとき、残りのチップは新しい位置へ滑らずに移る（`layout`）。
- ドロップの覆いの `backdrop-blur-sm` は省いた（地がほぼ不透明のため）。`ring-dashed` は Tailwind に無い class なので、EasyUI と同じく実線の輪になる。
- カードの `ring-1` と `focus-within` の輪は、EasyUI と同じく出ない（inline の `boxShadow` が上書きするため）。
- `safeArea` は受けるだけ（GPUI の窓に safe area が無い）。`tabular-nums` は省いた。
- キーで来たボタンには `focusRing` の輪と、その外にページの `:focus-visible` の輪を出す。キーで開いたモデルの一覧（`tabIndex={-1}`）にもページの輪を出す。文字の欄の輪は、EasyUI と同じく欄の箱で切れる。
- Enter はボタンを、離したときに押す（ブラウザーは押したとき）。ボタンは `focus::accepts_click` で、Enter か Space を押したときの要素への click だけを受けるので、モデルを Enter で選んだ後、戻ったモデルのボタンで一覧が開き直すことはない。

### Chat

- `ChatHeader` などの部品と `children` は分けず、その props を `Chat` の builder にした（「決めたことと理由」）。コールバックは部品の update の後に呼ぶ。
- 添付したファイルの `url` に path を入れる（EasyUI は空のまま）。種類は拡張子から決める。
- inline code は地の色と文字の色だけで、`px-1.5 py-0.5` の余白、角丸、11px の大きさは無い（GPUI の文字の run には箱が無く、大きさも 1 つのため）。
- 新しいメッセージへのスクロールは 0.3 秒（ease-in-out）にした。`scrollIntoView({ behavior: 'smooth' })` の速さはブラウザーが決めるため。
- 狭い窓のサイドバーは、EasyUI の `fixed` と同じく窓全体の上に出す。背景の `backdrop-blur-xs` は省いた。
- `whileTap` の縮み、`tracking-wider` は省いた。IME の変換中の Enter では送らない（EasyUI は送る）。
- 文字の欄の下の 6.5px は残した。ブラウザーが inline の `<textarea>` の周りに作る行（16px の文字・24px の行）の分で、easyui.site で測った値。
- キーで来たボタンに `focus-ring`（1px）か、`focus-ring` の無いボタンにはページの `:focus-visible`（2px）を出す。Enter はボタンを、離したときに押す（ブラウザーは押したとき）。

### Model Picker

- `ModelPicker::on_change` は部品の update の後に呼ぶので、その中で `set_value` を呼べる。
- `transform: scale` は省いた。一覧は透明度と位置だけが動き（`scale` 0.97・0.98）、trigger は押しても縮まない（`active:scale-[0.985]`）。
- 名前が変わるときの `filter: blur(4px)` と、シートの `backdrop-blur-[2px]` は省いた。
- 印の gradient は、提供元の色と白を sRGB で混ぜる（EasyUI の `color-mix` は oklch）。`inset` の影は上の 1px の線にした。
- シートは、つまみをマウスで引いて動かす（ブラウザーの `pointerdown` はタッチも受ける）。開いている間もページのスクロールは止めない（GPUI に止めるページが無い）。
- キーで来たボタンには `focusRing` の輪と、その外にページの `:focus-visible` の輪を出す。検索欄にはフォーカスの間、検索欄の無い一覧にはキーで開いたときにページの輪を出す（一覧の輪は popover とシートの箱で切れる）。
- Enter は trigger を、離したときに押す（ブラウザーは押したとき）ので、Enter で開くのは離したとき。trigger は `focus::accepts_click` で、Enter か Space を押したときの要素への click だけを受けるので、一覧で Enter で選んだ後、戻った trigger で一覧が開き直すことはない。
- 読み上げ用の `announce` の領域は省いた。

### Code Snippet Deck

- `code` は文字（`SnippetItem::new`）か、引数から作る関数（`SnippetItem::code_with`）で受ける。関数は `SnippetParams` で値を読み、JavaScript の `p.stream ? … : …`・`p.env || …` と同じ真偽で分かれる。
- タブの下の背景（`layoutId`）は描かない。`-z-10` でタブの並びの背景の下になり、easyui.site でも見えない（Chrome で確かめた）。動くのはタブの文字の色だけ。
- checkbox と select は、EasyUI の `color-scheme` の下で Chrome が描く `<input type="checkbox">` と `<select>` の見た目にした。select は、ブラウザーならシステムの一覧を開くところを、下に自前の一覧を開く。
- select のキーは Chrome の macOS のもの（「決めたことと理由」）。checkbox は Space で切り替わり、Enter では切り替わらない。

### FAQ

- 親が持つ `openIds` は `FAQ::open_ids` と `FAQ::set_open_ids`。押すと `FAQ::on_open_change` を呼ぶだけなので、新しい id はその中から `window.defer` で渡す。
- `answer` は文字（`FAQItem::new`）か、毎フレーム作る要素（`FAQItem::answer_with`）。検索は文字の答えだけを見る（EasyUI も文字列の答えだけを見る）。`icon` は `IconName` で、`span` の色を付ける。`renderIcon` は `FAQ::render_icon`。
- 答えの高さは描くときに測るので、最初から開いている項目は、最初のフレームだけ閉じて描かれる。
- 検索欄には、フォーカスの間ページの `:focus-visible` の輪と `focus-ring` を出す。質問のボタンの `focus-ring` は、EasyUI と同じくカードの `overflow-hidden` で切れる。
- EasyUI と同じく、`group-hover:text-white` で、明るい表示でも hover した質問は白くなる。

### Smart Comparison

- 要素で渡した値（`ComparisonFeature::value_with`）は、「Differences only」でいつも差があるものとして数える。EasyUI は値を `JSON.stringify` で比べるが、GPUI の要素にはそれが無いため。
- 狭い幅の切り替えで、選んだプランの下の背景（`layoutId`）は描かない。`-z-10` で見えないのは easyui.site でも同じ。動くのはボタンの文字の色だけ。
- 機能の説明（tooltip）は、カテゴリーの中で Info ボタンの上に出し、EasyUI の `overflow-hidden` と同じく切れる。`backdrop-blur-md` は省いた（tooltip の地は不透明）。
- 選んだカードは block、ほかのカードは `flex justify-between` で並べる。EasyUI でも Tailwind の class の統合でそうなっている。
- `uppercase` は文字を大文字にして写した。
- カード（`role="button"`・`tabIndex={0}` の div）は、EasyUI の `onKeyDown` のとおり Enter か Space の key down で選ぶ。ボタンは GPUI の click で押す（離したとき）。

## 見本との見た目の比較

gallery の画像（2 倍、sRGB）の画素と、easyui.site の見本の `getBoundingClientRect()`・`getComputedStyle()` を、暗い表示と明るい表示の両方で数で比べました。開いた形・選んだ形・hover した形は、その状態から始める一時的な build で写しました（commit していません）。見本は、動きを止めない形で開いたタブで測りました。

すべての部品に共通して残る違いが 2 つあります。

- easyui.site は全部の文字に `letter-spacing: -0.176px` を付けていて、GPUI には字間が無い。文字の幅が少し広くなる（Spotlight Search の開くボタンが 7px 広い）。
- スクロールする一覧に、スクロールバーが無い。easyui.site では、一覧があふれている間、6px のスクロールバーが出る（Spotlight Search・Command Menu・Model Picker・Chat）。

動きの途中の形は、FAQ の答えを開く動きで比べました。見本では、押してから 104ms で 35%、203ms で 73%、303ms で 89% 伸びました。gallery の `Spring::GENTLE`（170・26・0.9）の式では、同じ時刻に 41%・74.5%・90% で、見本は 1 こま遅れて動き始める分だけ遅れています。gallery の画像で途中の時刻を写すと、同じ時刻でも回ごとに形が違ったので（「共通の部分への提案」の 4）、途中の形は式の値で比べました。止まった形（押してから 300ms 以降）は画像で比べ、見本と同じでした。

### Command Menu

- 同じだったこと: easyui.site では Command Menu が開かず（⌘K は Spotlight Search を開く）、見本は案内の文だけ。その文は字間の分のほかは同じ。
- 直したこと: 下の欄の地の色が、箱の下の角を四角く塗っていた。GPUI の `overflow_hidden` は角の丸みで切らないので、下の欄に角の丸みを付けた。
- 残る違い: 共通の 2 つ。

### Spotlight Search

- 同じだったこと: 開いた箱（幅 512、上から 96、角丸 25.2）、見出しの余白（12・16）、一覧の余白 6、行（高さ 40、角丸 19.6）、選んだ行の色、何も無いときの形。暗い表示と明るい表示の両方。
- 直したこと: ESC の印と gallery の開くボタンの focus の枠を、`focus::outline_with_border` で箱の枠の外に描いた（前は枠の幅だけ内側に描いていた）。
- 残る違い: 共通の 2 つ。箱の影は `shadow-elevated` を残した（easyui.site の CSS では影が付かない。AGENTS.md の、元の意図どおり Theme の値にする決まりに合わせた）。`backdrop-blur` は無い。

### Prompt Input

- 同じだったこと: 入力の箱（高さ 100、文字と道具の行の位置が 1px 以内）、モデルの一覧（320×176、箱の上から 46）、送るボタン、送った文と返事の吹き出し、止めるボタン（角丸 14 の四角と回る弧）。暗い表示と明るい表示の両方。
- 直したこと: (1) モデルの一覧の `ring-1` を枠で描いていて、一覧の大きさが 2px 変わっていた。スクロールしない親に `focus::outline` で枠の外の線として描いた。(2) 選んだ行の地がほとんど見えなかった（画素が見本 38、前の gallery 23）。`c.opacity(c.a * t)` と書いていて、GPUI の `opacity` は不透明さに掛けるので 2 回掛かっていた。`c.opacity(t)` にした。(3) 一覧の位置を決めるために測るボタンの範囲が、`.absolute().size_full()` の canvas を親の padding の内側に置いていたためにずれ、一覧が 12px 右に出ていた。canvas に `top_0()`・`left_0()` を付けた。
- 残る違い: 共通の 2 つ。

### Chat

- 同じだったこと: カード（896×600）、横の欄（幅 256、地 `neutral-900/70`、枠 `neutral-800`）、入力の箱（高さ 90.5、道具の行は上から 46.5）、押せない送るボタンの地、文字欄の 2px の輪。
- 直したこと: (1) コードの塊の中の文字を等幅の字にした（Tailwind の preflight が `<code>` を等幅にする）。(2) コードの塊の見出し、横の欄、本体の列、入力の欄の地が、角を四角く塗っていた。それぞれに角の丸みを付けた。(3) スレッドの hover の地、吹き出しのアイコン、ボタンの地の不透明さが 2 回掛かっていたのを直した（Prompt Input と同じ）。(4) 枠のあるボタンの focus の枠を、枠の外に描いた。
- 残る違い: 共通の 2 つ。行の中のコードの地に `px-1.5 py-0.5` の余白・角丸・11px の大きさが無い（GPUI の文字の区切りには箱が無い）。

### Model Picker

- 同じだったこと: 閉じたボタン（高さ 40）、開いた一覧（幅 380、角丸 25.2）、行（高さ 68、見本 67.8、角丸 14、選んだ行の地 白 7%）、説明・速さ・賢さの行。暗い表示と明るい表示の両方。
- 直したこと: (1) 一覧がボタンの左の端より 7.5px 右に出て、行が一覧の端から 16px 内側にあった（見本は 0 と 6）。大きさを測る canvas が親の padding の内側に置かれていたため。canvas に `top_0()`・`left_0()` を付けた。(2) 検索欄の輪の不透明さが 2 回掛かっていたのを直した。
- 残る違い: 共通の 2 つ。

### Code Snippet Deck

- 同じだったこと: 見出し（高さ 59）、タブ、Params と Copy のボタン、Params を開いた行、select（幅 104.5、見本 103.5）、cURL のコード、下の欄。明るい表示で TypeScript の字と強調した行が見えない所も見本と同じ（元のコードが白で書いている）。
- 直したこと: (1) 見出しと下の欄の地が、カードの角を四角く塗っていた。角の丸みを付けた。(2) select の位置を測る canvas に `top_0()`・`left_0()` を付けた。(3) select・checkbox・Params・Copy の focus の枠を、枠の外に描いた。
- 残る違い: 共通の 2 つ。select の矢印は lucide の ChevronDown で、Chrome の select の矢印より細い。

### FAQ

- 同じだったこと: 検索欄（高さ 40）、分類のボタン、質問の箱（672×240.5）、hover した見出しの地（`#18181a`）、明るい表示で hover した質問が白くなる所（元のコードの `group-hover:text-white`）。答えを開いた形（46.5px 伸びる、見本 46.8px）。
- 直したこと: (1) 質問が 1 つ 5px 低かった。バッジは、文字 16px・行の高さ 24px の行に乗る inline-block で、行の上から 7px 下にある。その行の高さと位置にした。(2) 最初と最後の見出しの hover の地が、箱の角を四角く塗っていた。角の丸みを付けた。(3) 検索欄と分類のボタンの focus の枠を、枠の外に描いた。
- 残る違い: 共通の字間だけ。

### Smart Comparison

- 同じだったこと: 見出しの行（カードの上から 67 に線）、プランのカードの行（下の線 282.5、見本 282.3）、1 つ目の分類（下の線 491.5、見本 491.3）、Differences only を押した形、明るい表示で Pro Team のカードの字が見えない所（見本と同じ）。
- 直したこと: 検索欄・Differences only・プランのボタン・カードの focus の枠を、枠の外に描いた。
- 残る違い: 共通の字間だけ（`tracking-*`）。

## 共通の部分への提案

直さずに、ここに書きます。統合する側で判断してください。1 回目に書いた、`Spring::from_duration`・Tailwind の Tween・`tailwind` の画面の幅の区切り・`Icon` の `Clone` と、2 回目に書いた、`TextInput` の Tab を `focus::tab` にすること・`overlay::trap_tab` で `KeyboardFocus` を付けること・キーを離したときの click を押した要素に限ること・`focus::outline` の角・`TextInput` のカーソルの API は、共通の部分に入ったので消しました。

1. **SVG の path を描く部分を 1 つに**: `src/path_icon.rs` の path data の読み込みは円弧（`A`）を読み、`src/vector.rs`（motion-effects 群）の読み込みは読みません。`vector` に円弧を足して、`PathIcon` をその上に置くと 1 つにできます。
2. **スクロールバーを描く部分を共通に**: easyui.site の一覧には 6px のスクロールバーが出ます。Combobox（`src/combobox.rs`）が手で描いていますが、その群の中の関数です。共通の部分にあれば、この群の Spotlight Search・Command Menu・Model Picker・Chat・Prompt Input の一覧でも使えます。
3. **AGENTS.md の「GPUI 0.2.2 に無いもの」に 2 つ**: (1) `overflow_hidden` は角の丸みで切らないので、角に触れる子の地には子が自分で角の丸みを付ける（この群では 8 か所）。(2) `Hsla::opacity(f)` は不透明さに `f` を掛けるので、`c.opacity(c.a * t)` と書くと不透明さが 2 回掛かる（この群では 7 か所）。
4. **`EGPUI_SCRIPT` の途中の時刻**: 78742bb のあとでも、押してから 104ms・203ms の画像が回ごとに違いました（FAQ の答えを開く動きで、104ms に開き切った回と 19px の回、203ms に 3px の回と開き切った回）。300ms 以降は毎回同じでした。この Mac の load average は 5〜7 でした。

## commit

1 回目は、部品ごとに 1 つずつ（「<EasyUI の名前> を作る」）と、この報告の 1 つです。2 回目は、部品ごとか、まとまりごとに 1 つずつと、この報告の 1 つです。3 回目（共通の部分の `focus::accepts_click`・`TextInput` の Tab とカーソルの API を使う）は、部品ごとに 1 つずつと、この報告の 1 つです。4 回目（見本との見た目の比較）は、部品ごとに 1 つずつと、この報告の 1 つです。push と PR の作成はしていません。
