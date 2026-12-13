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

8 部品とも、`role`・`aria-*`・`id` の属性、`className`、`prefers-reduced-motion` は写していません（GPUI に accessibility tree が無いためです）。`tracking-*` の字間は、1 行の文なので `text::TrackedText` で描きます（「共通の部分をまとめたあとの比較」）。easyui.site の `body` の字間（`letter-spacing: -0.011em`）は、crate 全体で付けていません。以下では、それ以外の違いを書きます。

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
- `safeArea` は受けるだけ（GPUI の窓に safe area が無い）。
- キーで来たボタンには `focusRing` の輪と、その外にページの `:focus-visible` の輪を出す。キーで開いたモデルの一覧（`tabIndex={-1}`）にもページの輪を出す。文字の欄の輪は、EasyUI と同じく欄の箱で切れる。
- Enter はボタンを、離したときに押す（ブラウザーは押したとき）。ボタンは `focus::accepts_click` で、Enter か Space を押したときの要素への click だけを受けるので、モデルを Enter で選んだ後、戻ったモデルのボタンで一覧が開き直すことはない。

### Chat

- `ChatHeader` などの部品と `children` は分けず、その props を `Chat` の builder にした（「決めたことと理由」）。コールバックは部品の update の後に呼ぶ。
- 添付したファイルの `url` に path を入れる（EasyUI は空のまま）。種類は拡張子から決める。
- inline code は地の色と文字の色だけで、`px-1.5 py-0.5` の余白、角丸、11px の大きさは無い（GPUI の文字の run には箱が無く、大きさも 1 つのため）。
- 新しいメッセージへのスクロールは 0.3 秒（ease-in-out）にした。`scrollIntoView({ behavior: 'smooth' })` の速さはブラウザーが決めるため。
- 狭い窓のサイドバーは、EasyUI の `fixed` と同じく窓全体の上に出す。背景の `backdrop-blur-xs` は省いた。
- `whileTap` の縮みは省いた。IME の変換中の Enter では送らない（EasyUI は送る）。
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
- スクロールする一覧に、スクロールバーが無い。easyui.site では、一覧があふれている間、6px のスクロールバーが出る（Spotlight Search・Command Menu・Model Picker・Chat）。共通の部分をまとめたあと、`scrollbar::Scrollbar` で描くようになった（次の節）。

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

## 共通の部分をまとめたあとの比較

feat/easyui-all の 63deb53 の build で、8 部品を暗い表示と明るい表示で写し、easyui.site の見本と比べました（途中で 136ce8f と 0d02144 も取り込みました。0d02144 で変わったのは `TrackedText` の `wrap()`・`truncate()` で、この群は 1 行の形だけを使うので、画像は変わりません）。見本の Preview の欄は、JS で gallery と同じ 980px 幅にし、欄の左上からの位置を `getBoundingClientRect()` で測りました。gallery の欄は窓の x 220・y 65 から始まります。押したあとの形は `EGPUI_SCRIPT` で写しました。

全部の部品で、次のことが見本と同じになりました。

- 欄の中の置き場所: 8 ページとも、欄の左上からの位置が見本と 1px 以内で同じ（FAQ は x 154・y 48、Smart Comparison と Code Snippet Deck は x 32・y 32、Chat は x 42・y 32、Prompt Input は x 106・y 32、Model Picker のボタンは y 200、Spotlight Search のボタンは y 174、Command Menu の案内の文は y 203）。
- スクロールバー: Spotlight Search の一覧は、つまみの長さが 136.5px（見本 136px）、行の幅が 492px（見本 492px）。Chat のメッセージの一覧は、下まで送った位置で、つまみが 360px（見本 361px）。色は暗い表示で溝 #111113・つまみ #29292C、明るい表示で溝 #FAFAFA・つまみ #E4E4E7 で、tokens.css の `--bg`・`--border` と同じ。
- 動きの途中: 1 回の起動で 2 枚目を写すと、1 枚目の PNG を書く時間（約 250ms）の分だけ遅れて写るので、1 回の起動で 1 枚だけ写しました。`shot` は描いてから 50ms 待って撮るので、写るのは `wait` の後 50ms ほどです。
  - FAQ の答えを開く動き: `wait 50`（押してから約 100ms）で 41〜45%、`wait 150`（約 200ms）で 73〜77% 伸び、2 回の画像は 2px 以内で同じでした。`Spring::GENTLE` の式では 104ms で 41%、203ms で 74.5% です。見本は 99ms で 34%、151ms で 55%、200ms で 71%、299ms で 88% で、1 こま（約 8ms）遅れて動き始めます。開き切った形は +46.5px（見本 +46.75px）。
  - Model Picker の一覧が開く動き（180ms の `EASE_OUT`）: `wait 0`（押してから約 50ms）で、上の端が 0〜0.5px 上、選んだ行の地の不透明さが 0.73〜0.91 でした。見本は 51ms で不透明さ 0.79・1.2px 上、78ms で 0.93・0.4px 上です。式では 51ms で 0.82、78ms で 0.94 です。
- キーと click: 8 ページに `EGPUI_SCRIPT` で、部品の上の click（開く・選ぶ・タブ・分類）と、Tab・Shift+Tab・Enter・Space・Escape・↓（Command Menu は ⌘K も）を送った。暗い表示と明るい表示の 16 回とも、終わりまで動いて exit 0 で終わり、panic は出なかった。
- 残る違い: easyui.site の `body` の字間（-0.176px）。1 行に 25〜35 字の文で 5〜6px 長くなる（Spotlight Search の開くボタンは 358px、見本 353px。Command Menu の案内の文は 235.5px、見本 229.3px）。

### Command Menu

- 同じだったこと: 案内の文の位置。easyui.site では Command Menu が開かない（⌘K はサイトの検索を開く）ので、開いた形は元のソースと比べた。検索欄の `focus-visible:ring-2`（`--indicator-active` の #3B82F6）が、元のソースのとおり、キーで開いたときに出る。一覧があふれて、6px のスクロールバーが出る。
- 直したこと: 無し。
- 残る違い: `body` の字間。

### Spotlight Search

- 同じだったこと: 開くボタンの位置、開いた箱（上から 96、幅 512）、行（幅 492・高さ 40・間 2）、スクロールバー。暗い表示と明るい表示の両方。
- 直したこと: 無し。
- 残る違い: `body` の字間で、開くボタンが 5px 広い。

### Prompt Input

- 同じだったこと: カード（768×520）、入力の箱（欄の左上から x 131・y 413）、モデルの一覧（幅 320、ボタンの 8px 上）。暗い表示と明るい表示の両方。
- 直したこと: 文字数の表示（`text-[11.5px] tabular-nums`）に `tw_tabular_nums()` を付けた。この表示は文字数が上限の 85% を超えたときだけ出るので、画像では確かめていない（gallery の `EGPUI_SCRIPT` に文字を打つ手順が無い）。
- 残る違い: `body` の字間。

### Chat

- 同じだったこと: カード（896×600）、メッセージの一覧のスクロールバー、スレッドの見出し。暗い表示と明るい表示の両方。
- 直したこと: (1) スレッドの見出し（TODAY など）とコードの言語の名前に、`tracking-wider` を `TrackedText` で付けた。「TODAY」の字の左の端は欄の x 61.0（見本の文字の範囲 61）、幅は 34.0px（見本の範囲 34.1px。最後の字間 0.5px を含む）。(2) 言語の無いコードの見出しを「CODE」にした。前は小文字の「code」だった。元のコードは `uppercase` の span に `language || 'code'` を入れる。
- 残る違い: `body` の字間。行の中のコードの余白と角丸（前と同じ）。

### Model Picker

- 同じだったこと: ボタン（欄の x 426.5、見本 427.3）、一覧（380×412、見本 380×412.5）、名前の位置（一覧の左から 50.5、見本 50）、開く途中の形（上の共通の節）。暗い表示と明るい表示の両方。
- 直したこと: モデルの名前（`tracking-[-0.01em]`）、群の名前（`tracking-[0.01em]`）、シートの題（`tracking-[-0.01em]`）に字間を付けた。名前の字の幅は Claude 44.5px・Claude Haiku 84.0px・Gemini Pro 69.5px・Gemini Flash 82.0px で、見本の文字の範囲（45.2・85.3・70.1・83.0px）より 0.6〜1.3px 狭い。範囲には、最初と最後の字の外の余白と最後の字間が入る。見本に群の名前は無く、シートは狭い窓でだけ出るので、画像で確かめたのはモデルの名前だけ。
- 残る違い: `body` の字間で、ボタンが 1.6px 広い（127px、見本 125.4px）。`scale` は省いた（前と同じ）。

### Code Snippet Deck

- 同じだったこと: カード（916×403.5、Params を開いて 456）。暗い表示と明るい表示の両方。
- 直したこと: 「INTERACTIVE VARIABLES:」に `tracking-wider`（0.55px）を付けた。字は欄の x 66.0〜219.5 で、見本の文字の範囲（x 65〜222.3）に、最初の字の左の余白と、最後の字間と「:」の右の余白を足した形と合う。
- 残る違い: `body` の字間。

### FAQ

- 同じだったこと: 置き場所（672×346.5）、質問の箱（高さ 240.5）、開いた形と開く途中の形（上の共通の節）。暗い表示と明るい表示の両方。
- 直したこと: 無し。
- 残る違い: `body` の字間。

### Smart Comparison

- 同じだったこと: カード（916×669）、Differences only を押した形。暗い表示と明るい表示の両方。
- 直したこと: 「FEATURE MATRIX」（`tracking-widest`、1.1px）、Popular のバッジ（`tracking-wider`）、値段（`tracking-tight`、-0.5px）、分類の題（`tracking-wider`）に字間を付けた。字の左の端は見本の文字の範囲と 1px 以内で、幅は範囲から最後の字間と字の外の余白を引いた分（FEATURE MATRIX は 105.5px、見本の範囲 107.8px。$249 は 43.0px、見本の範囲 46.0px。値段は JetBrains Mono で、字の外の余白が広い）。
- 残る違い: `body` の字間。

## 共通の部分への提案

直さずに、ここに書きます。統合する側で判断してください。1 回目に書いた、`Spring::from_duration`・Tailwind の Tween・`tailwind` の画面の幅の区切り・`Icon` の `Clone` と、2 回目に書いた、`TextInput` の Tab を `focus::tab` にすること・`overlay::trap_tab` で `KeyboardFocus` を付けること・キーを離したときの click を押した要素に限ること・`focus::outline` の角・`TextInput` のカーソルの API と、4 回目に書いた、スクロールバーを描く部分を共通にすること・AGENTS.md の `overflow_hidden` の角と `opacity` の掛け方の行は、共通の部分に入ったので消しました。

1. **SVG の path を描く部分を 1 つに**: `src/path_icon.rs` の path data の読み込みは円弧（`A`）を読み、`src/vector.rs`（motion-effects 群）の読み込みは読みません。`vector` に円弧を足して、`PathIcon` をその上に置くと 1 つにできます。
2. **`EGPUI_SCRIPT` で途中の時刻を写す手順**: 1 回の起動で 2 枚目を写すと、1 枚目の PNG を書く時間（この Mac で約 250ms）の分だけ遅れて写ります。5673638 のあとの build で 1 回の起動で 1 枚だけ写すと、FAQ の答えを開く途中の画像は、2 回とも 2px 以内でそろいました。AGENTS.md の「確かめる」に、途中の形は 1 回の起動で 1 枚だけ写すことと、`shot` は描いてから 50ms 待って撮ることを書くとよいと考えます。

## commit

1 回目は、部品ごとに 1 つずつ（「<EasyUI の名前> を作る」）と、この報告の 1 つです。2 回目は、部品ごとか、まとまりごとに 1 つずつと、この報告の 1 つです。3 回目（共通の部分の `focus::accepts_click`・`TextInput` の Tab とカーソルの API を使う）は、部品ごとに 1 つずつと、この報告の 1 つです。4 回目（見本との見た目の比較）は、部品ごとに 1 つずつと、この報告の 1 つです。5 回目（共通の部分をまとめたあとの比較）は、直した部品ごとに 1 つずつと、この報告の 1 つです。push と PR の作成はしていません。
