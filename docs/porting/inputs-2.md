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

群の中だけで使う部分を 2 つ足しました（`lib.rs` には `mod` で足し、crate の外には出していません）。

- `src/catalog.rs`: EasyUI の部品の一覧（`catalog-index.ts` の `CATALOG_INDEX`）。Command Menu と Spotlight Search が出して検索する項目です。
- `src/path_icon.rs`: SVG の path data を `canvas` に描くアイコン（`PathIcon`）。Prompt Input・Model Picker・Command Menu の、ファイルでない `<svg>` を描きます。GPUI の `svg` は asset のファイルしか描けないためです。円弧（`A`）も読みます。線の端を丸める `round_dot` は、Prompt Input の送信ボタンの輪でも使います。

ほかの群の crate の中のものを、書き換えずに使っています。名前や値が変わると、この群の部品も変わります。

- 1 回目の群: `TextInput`・`dialog::Dialog`・`focus`・`overlay`（`overlay`・`auto_height`・`trap_tab`・`track_pointer`・`keyframes`・`arc_points`・`SpringValue`）・`lock_input::COLORS_200`・`ios_search_bar::COLORS_150`・`expandable_search::SM`

## 決めたことと理由

`AGENTS.md` から決まらなかったところは、次のように決めました。

- **親へのコールバックを呼ぶ時**: 部品の中のクリックから親のコールバックを呼ぶと、親がその場で部品の Entity を書き換えたときに GPUI が panic します（同じ Entity の update の中で update するため）。そこで、閉じる操作（Command Menu・Spotlight Search）は部品が自分で閉じてから呼び、ほかのコールバックは `window.defer` で部品の update の後に呼ぶ形にしました。どの部品でも、親はコールバックの中で `set_*` を呼べます。
- **⌘K**: Spotlight Search の `enableGlobalShortcut` は GPUI の `intercept_keystrokes` にし、フォーカスがどこにあっても ⌘K（Ctrl+K）で開閉します。Command Menu の ⌘K は、EasyUI のとおり開いているときに閉じるだけです。開くのは easyui.site のページ全体の ⌘K（見本の「Press ⌘K anywhere on the page to open」）なので、gallery では、そのページが描かれている間だけ ⌘K で開くようにしました。
- **ブラウザーで見えないもの**: easyui.site を Chrome で開いて、見えないものは描かないことにしました。`-z-10` の `layoutId` の背景（Code Snippet Deck のタブ、Smart Comparison の狭い幅の切り替え）は、親の背景の下になって見えません。inline の `boxShadow` を持つ箱（Model Picker の一覧、Prompt Input のカード）では、Tailwind の `ring-*`・`shadow-*` が消えています。
- **フォーカスの輪**: EasyUI の `index.css` の `:where(button, input, …):focus-visible` の輪（2px、2px 外）は、部品の `outline-none` では消えず、`focus-visible:outline-none` で消えます。`.focus-ring` を付けた要素は 1px の輪だけになります。これを `src/focus.rs` のとおりに描き分け、ボタンはキーでフォーカスしたときだけ輪を出します。
- **行の高さ**: Tailwind v4 の `text-xs` などは自分の行の高さを持ち、`text-[10px]` のような値は親の比をそのまま使います。どちらになるかを要素ごとに確かめ、`.line_height()` に px で付けました（例: Chat の吹き出しの中の 10px の文字は 16.25px）。
- **Chat の部品の分け方**: EasyUI の `ChatHeader`・`ChatSidebar`・`ChatComposer` などは、別の型にせず、その props を `Chat` の builder（`title`・`subtitle`・`model_badge`・`placeholder`・`allow_attachments`・`empty_placeholder`・`on_retry`）にしました。GPUI では、子に置いた部品が親の状態（`useChat`）を読めないためです。
- **Prompt Input の送信の失敗**: `onSend` が throw や reject をすると文字が戻る動きは、`on_send` が `false` を返すと戻る形にしました。
- **確かめ方**: 開く・返信中・添付ありなど、操作が要る状態は、一時的に最初からその状態にして 5 秒動かし、元に戻してから commit しました。

## 部品ごとの「EasyUI との違い」

8 部品とも、`role`・`aria-*`・`id` の属性、`className`、`prefers-reduced-motion` は写していません（GPUI に accessibility tree が無いためです）。字間（`tracking-*`）も GPUI に無いので写していません。以下では、それ以外の違いを書きます。

### Command Menu

- `isOpen` は `CommandMenu::set_open`。閉じるときは、部品が自分で閉じてから `on_close` を呼ぶ。
- window の `keydown`（⌘K・Escape・↑・↓・Enter）は、検索欄の `TextInputEvent` と panel のキーの処理にした。Escape は `Dialog` が受ける。開いている間はフォーカスが panel の中にあるので、そこで効く。
- 検索欄は、開いた次のフレームでフォーカスを取る（`Dialog` が panel にフォーカスを移した後に `autoFocus` するため）。
- `GithubIcon` は `PathIcon` で描いた。ダイアログの違いは `Dialog` のもの（背景のぼかしが無い）。
- EasyUI と同じく、閉じて開き直しても検索語と選択は残り、↑↓ で選択した行へは一覧がスクロールしない。

### Spotlight Search

- `open` は `SpotlightSearch::set_open`。閉じるときは自分で閉じてから `onOpenChange(false)` と `onClose` を 1 回ずつ呼ぶ（EasyUI は、自分の項目を選んだとき 2 回呼ぶ）。
- `enableGlobalShortcut` は `intercept_keystrokes` にした。⌘K（Ctrl+K）で開閉し、Escape で閉じる。
- ESC のボタンは Tab でだけフォーカスを取り、そのとき `focus-ring` を出す。
- 項目の `icon` は `IconName` で受ける（GPUI の `Icon` が Clone でないため）。EasyUI と同じく、`icon` と `shortcut` は描かれず、`recentSearches` は受けるだけで使わない。
- EasyUI と同じく、選んだ行の背景はすぐに出て（動かす値が無いため）、↑↓ で一覧はスクロールしない。

### Prompt Input

- `onSend` は真偽を返し、`false` で文字と添付が戻る。`onSend`・`onStop`・`onModelChange` は部品の update の後に呼ぶ。
- ファイルは path で渡す（`PromptSubmit::files`）。種類は拡張子から決める。システムのファイルの選択画面は `accept` で絞れないので、合わないファイルは選んだ後で断る（ドロップしたファイルと同じ）。ファイルの貼り付けは無い（GPUI のクリップボードが画像しか渡さず、欄は自分で文字を貼るため）。
- 履歴は、欄の最初の行で ↑、最後の行で ↓ のときに出し、カーソルは末尾に置く（EasyUI はカーソルが先頭か末尾のとき）。`TextInput` にカーソルの位置を読む API と先頭へ動かす API が無いため。Alt+Enter でも送る。
- 光り（ぼかした conic gradient）は、4 方向に色を付けたぼかした影にした。
- 押したときの `scale`、チップと一覧の `scale` は省いた（チップと一覧は透明度だけが動く）。停止の四角・矢印・輪は、大きさを変えて写した。チップが消えたとき、残りのチップは新しい位置へ滑らずに移る（`layout`）。
- ドロップの覆いの `backdrop-blur-sm` は省いた（地がほぼ不透明のため）。`ring-dashed` は Tailwind に無い class なので、EasyUI と同じく実線の輪になる。
- カードの `ring-1` と `focus-within` の輪は、EasyUI と同じく出ない（inline の `boxShadow` が上書きするため）。
- `safeArea` は受けるだけ（GPUI の窓に safe area が無い）。`tabular-nums` は省いた。
- フォーカスしたボタンには `focusRing` の輪と、その外にページの `:focus-visible` の輪を出す。文字の欄の輪は、EasyUI と同じく欄の箱で切れる。

### Chat

- `ChatHeader` などの部品と `children` は分けず、その props を `Chat` の builder にした（「決めたことと理由」）。コールバックは部品の update の後に呼ぶ。
- 添付したファイルの `url` に path を入れる（EasyUI は空のまま）。種類は拡張子から決める。
- inline code は地の色と文字の色だけで、`px-1.5 py-0.5` の余白、角丸、11px の大きさは無い（GPUI の文字の run には箱が無く、大きさも 1 つのため）。
- 新しいメッセージへのスクロールは 0.3 秒（ease-in-out）にした。`scrollIntoView({ behavior: 'smooth' })` の速さはブラウザーが決めるため。
- 狭い窓のサイドバーは、EasyUI の `fixed` と同じく窓全体の上に出す。背景の `backdrop-blur-xs` は省いた。
- `whileTap` の縮み、`tracking-wider` は省いた。IME の変換中の Enter では送らない（EasyUI は送る）。
- 文字の欄の下の 6.5px は残した。ブラウザーが inline の `<textarea>` の周りに作る行（16px の文字・24px の行）の分で、easyui.site で測った値。

### Model Picker

- `ModelPicker::on_change` は部品の update の後に呼ぶので、その中で `set_value` を呼べる。
- `transform: scale` は省いた。一覧は透明度と位置だけが動き（`scale` 0.97・0.98）、trigger は押しても縮まない（`active:scale-[0.985]`）。
- 名前が変わるときの `filter: blur(4px)` と、シートの `backdrop-blur-[2px]` は省いた。
- 印の gradient は、提供元の色と白を sRGB で混ぜる（EasyUI の `color-mix` は oklch）。`inset` の影は上の 1px の線にした。
- シートは、つまみをマウスで引いて動かす（ブラウザーの `pointerdown` はタッチも受ける）。開いている間もページのスクロールは止めない（GPUI に止めるページが無い）。
- フォーカスしたボタンには `focusRing` の輪と、その外にページの `:focus-visible` の輪を出す。検索欄にも輪を出す。
- 読み上げ用の `announce` の領域は省いた。

### Code Snippet Deck

- `code` は文字（`SnippetItem::new`）か、引数から作る関数（`SnippetItem::code_with`）で受ける。関数は `SnippetParams` で値を読み、JavaScript の `p.stream ? … : …`・`p.env || …` と同じ真偽で分かれる。
- タブの下の背景（`layoutId`）は描かない。`-z-10` でタブの並びの背景の下になり、easyui.site でも見えない（Chrome で確かめた）。動くのはタブの文字の色だけ。
- checkbox と select は、EasyUI の `color-scheme` の下で Chrome が描く `<input type="checkbox">` と `<select>` の見た目にした。select は、ブラウザーならシステムの一覧を開くところを、下に自前の一覧を開く。
- タブ・ボタン・checkbox・select はフォーカスを取らない。文字の欄は取る。

### FAQ

- 親が持つ `openIds` は `FAQ::open_ids` と `FAQ::set_open_ids`。押すと `FAQ::on_open_change` を呼ぶだけなので、新しい id はその中から `window.defer` で渡す。
- `answer` は文字（`FAQItem::new`）か、毎フレーム作る要素（`FAQItem::answer_with`）。検索は文字の答えだけを見る（EasyUI も文字列の答えだけを見る）。`icon` は `IconName` で、`span` の色を付ける。`renderIcon` は `FAQ::render_icon`。
- 答えの高さは描くときに測るので、最初から開いている項目は、最初のフレームだけ閉じて描かれる。
- 検索欄には、フォーカスの間ページの `:focus-visible` の輪と `focus-ring` を出す。質問のボタンとカテゴリーの pill はフォーカスを取らない（GPUI は focus handle の無い要素にフォーカスを渡さない）ので、Tab・Space・Enter は届かない。
- EasyUI と同じく、`group-hover:text-white` で、明るい表示でも hover した質問は白くなる。

### Smart Comparison

- 要素で渡した値（`ComparisonFeature::value_with`）は、「Differences only」でいつも差があるものとして数える。EasyUI は値を `JSON.stringify` で比べるが、GPUI の要素にはそれが無いため。
- 狭い幅の切り替えで、選んだプランの下の背景（`layoutId`）は描かない。`-z-10` で見えないのは easyui.site でも同じ。動くのはボタンの文字の色だけ。
- 機能の説明（tooltip）は、カテゴリーの中で Info ボタンの上に出し、EasyUI の `overflow-hidden` と同じく切れる。`backdrop-blur-md` は省いた（tooltip の地は不透明）。
- 選んだカードは block、ほかのカードは `flex justify-between` で並べる。EasyUI でも Tailwind の class の統合でそうなっている。
- `uppercase` は文字を大文字にして写した。
- ボタンとカードはクリックではフォーカスを取らず、Tab で届く（クリックの後、ブラウザーは `:focus-visible` の輪を出さないため）。

## 共通の部分への提案

直さずに、ここに書きます。統合する側で判断してください。

1. **framer-motion の `{ type: "spring", duration, bounce }` を `motion` に**: `duration` と `bounce` から stiffness と damping を求める計算（framer-motion の `findSpring`）を、`model_picker::duration_spring` に書きました。Model Picker と Prompt Input が使います。ほかの群にも同じ書き方の transition があれば、`Spring::from_duration(duration, bounce)` のように `motion` に置くとまとまります。
2. **Tailwind の `transition` の Tween を `motion` に**: `lock_input::COLORS_200`・`ios_search_bar::COLORS_150` と buttons 群の `pressable::css_transition` は、どれも cubic-bezier(0.4, 0, 0.2, 1) の Tween です。この群は前の 2 つを借りています。`Tween::COLORS_150` のような名前で `motion` に置くと、ほかの部品のモジュールに頼らずに済みます。`expandable_search::SM`（640）も、`tailwind` に `SM`・`MD` として置くとよいと思います（Chat は `MD` 768 を自分で持っています）。
3. **SVG の path を描く部分を 1 つに**: `src/path_icon.rs` の path data の読み込みは円弧（`A`）を読み、`src/vector.rs`（motion-effects 群）の読み込みは読みません。`vector` に円弧を足して、`PathIcon` をその上に置くと 1 つにできます。
4. **`TextInput` に足してほしい API**: カーソルの位置（先頭・末尾にあるか）を読む API、カーソルを先頭へ動かす API、カーソルの位置に文字を差し込む API。Prompt Input の履歴（↑↓）を EasyUI の条件どおりにするのに要ります。
5. **`Icon` を `Clone` に**: Spotlight Search の項目の `icon` は、`Icon` を持てないので `IconName` で受けています。

## commit

部品ごとに 1 つずつ（「<EasyUI の名前> を作る」）と、この報告の 1 つです。push と PR の作成はしていません。
