# 群 cards の報告

群 cards の 12 部品を、ブランチ `feat/cards` で作りました。部品ごとに 1 つの commit です。push と PR はしていません。

そのあと `feat/easyui-all` に進め、12 部品の Tab で止まる要素・フォーカスの枠・キーの操作を EasyUI に合わせました。共通の部分に入った `motion`（`Spring::from_duration` など）と `TailwindText` を使い、群の中の同じ写し（`TextSize`・`mix_srgb`・Tailwind の曲線や framer-motion の既定の spring の定数）は消しました。

## 確かめたこと

- `cargo fmt --all`・`cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`・`cargo test --locked --features gpui/runtime_shaders`・`cargo build --example gallery --features gpui/runtime_shaders` が通ります（単体の test 24 件、doc の test 17 件）。
- 12 部品の gallery のページを、それぞれ `./target/debug/examples/gallery <slug>` で 5 秒動かし、落ちずに動き続けること、ログに panic が無いことを確かめました。開いた状態などは、gallery の初めの状態を一時的に変えて同じように確かめました。画面は撮れていません。

## 統合する側に直してほしいところ

共通の部分は直さずに、群の中で代わりを作りました。前に書いた `spring_for` と `TextSize` は、統合する側が `Spring::from_duration` と `TailwindText` にしたので、群の中から消しました。

1. `focus::is_focus_visible` は、Tab や `focus_from_key` が最後にフォーカスを移した handle を覚えたままで、mouse でフォーカスが移っても消えません。Tab で X に移り、ほかを click し、もう一度 X を click すると、X に枠が出ます（Button も同じです）。browser では click で移ったフォーカスに `:focus-visible` は当たりません。root の `on_mouse_down` で覚えた handle を消すか、`focus::focus_from_mouse` のような関数があると直ります。群の中では、1 つの handle で日の並び全体を受ける Calendar と、本ごとの handle を持つ Bookshelf が、click されたことを自分で覚えて枠を消しています。Date Picker は、日を選んで閉じたとき、そのときのフォーカスが `is_focus_visible` かで trigger の枠を決めるので、Tab で日の並びに入ってから mouse で日を選ぶと trigger に枠が出ます。
2. GPUI は、フォーカスのある要素の `on_click` を Enter と Space の key up で呼びます。browser のリンク（`<a href>`）は Enter だけで開くので、群の中では、Space の click（`ClickEvent::Keyboard` の `KeyboardButton::Space`）を除いて開いています（Profile Card・Stacked Cards・Story Cards）。ほかの群にもリンクがあれば、`focus` に「リンクとして click を受けるか」を返す関数があると、同じ形で書けます。
3. GPUI の Tab は、フォーカスのある要素が描かれなくなると、window の最初の tab stop へ進みます。browser は消えた要素の位置の次へ進みます。群の中では、macOS Folder Cards が、消えた側の handle を大きさの無い要素に持たせて、browser と同じ所へ進むようにしています。
4. `src/card_canvas.rs`（3D の面を写して前後を決めて描く `Scene3`、放射状のグラデーション、グラデーションの帯、canvas に文字を描く関数）は、群の中だけで使っています（`pub` でない `mod card_canvas;`）。ほかの群も要るなら、共通の場所へ移してください。

## 自分で決めたこと

- gallery のページの中身は、`src/components/docs/detail/demos/items/<slug>.demo.tsx`（中で別の demo を呼ぶものは `src/components/docs/detail/demos/<slug>.demo.tsx`）に合わせました。セッション「EGPUI 作成方針」から、そう知らせがあったためです（`AGENTS.md` の `previews/items` の記述は、`feat/easyui-all` の b4562ac で直っているとのことです）。
- web の画像は読み込めないので（gallery の GPUI のアプリに HTTP の client が無い）、Stacked Cards と Story Cards では暗い 2 色のグラデーションを代わりに出します。Photo Box と Bookshelf では、画像を回せないので、画像を受け取る props を作らず、EasyUI が描く絵と表紙だけにしました。
- 日付の書き方は en-US だけです。今日の日付は、Unix（macOS・Linux）では `localtime_r` で取った地域の日付、ほかでは UTC の日付です。
- Package Box の伝票の題は、ink の色にしました。easyui.site では、サイトの `h3` の色（ほぼ白）が当たって、白い紙の上で見えません。`AGENTS.md` の `bg-surface` の扱いと同じく、部品の意図に合わせました。
- フォーカスの枠は、`outline-none` の要素にも全体の outline（2px の `indicator_active`、2px 外）を出しました。`index.css` の決まりが `@layer utilities` の中で Tailwind の class より後にあり、`outline-none` に勝つためです（`focus-visible:outline-none` だけが消します）。easyui.site の Photo Box で、写真と表紙に Tab で移り、そう描かれることを確かめました。写真では白い `ring-offset` の外に青い outline が重なって橙の ring は隠れ、表紙では style の `boxShadow` が ring を上書きして outline だけが出ます。
- 枠を描く要素が canvas の絵のとき（Bookshelf の本、Photo Box の写真）は、ring を絵の下に、outline を絵の上に、canvas で描きました。CSS が box-shadow を中身の下に、outline を上に描くのと同じ順です。
- Photo Box の写真・表紙・拡大の層のフォーカスは、大きさの無い要素に持たせ、mouse は今までどおり絵の当たり判定で受けました。写真は回っていて、GPUI の要素は回せないためです。
- Photo Box の拡大の層で Enter・Space・Escape を押して写真を戻すとき、写真にフォーカスを戻すのを、そのキーの key up まで待ちます。GPUI は key up で click を送るので、key down ですぐ戻すと、写真がもう一度開くためです。EasyUI は次の frame（`requestAnimationFrame`）で戻します。
- framer-motion の `whileTap` は、フォーカスのある要素で Enter にも従うので、Profile Card の Follow と Story Cards の矢印ボタンは、Enter を押している間も縮めます。

## 部品ごとの型と EasyUI との違い

### AI Agent Activity（`ai-agent-activity`）

型: `AIAgentActivity`・`ActivityStatus`・`ActivityType`・`ActivityValue`・`AgentActivityDetails`・`AgentActivityItemData`・`JsonValue`

- `AgentActivityHeader`・`AgentActivityTimeline`・`AgentActivityItem` を `children` で組む使い方はありません。カードは、`children` を渡さないときと同じく、ヘッダーとタイムラインを描きます。
- `Record<string, any>` の入力と出力は `JsonValue` です。ページが `JSON.stringify(value, null, 2)` を `<div>` に出したときと同じく、1 行に、改行と字下げを 1 つの空白にして出します。
- 状態が変わるときの印の `transition-all` は描かず、すぐ変わります。
- `useReducedMotion`・`tracking-tight`・`tabular-nums` には従いません。GPUI にその設定と文字の機能がありません。
- `accentColor` は受け取るだけで描きません。EasyUI でも、どこからも読まれない CSS 変数に入れるだけです。
- 大きさは `sm:` 以上（幅 640px 以上の window）のものです。

### Bookshelf（`bookshelf`）

型: `Bookshelf`・`BookItem`・`BookTypeface`・`CloseBook`

- 本は、棚の上の 1 つの canvas に描きます。面を EasyUI と同じ変換と、スロットの `perspective` で写し、ほかの面の平面より奥にある面から描きます。hover している本と開いている本は、`z-index` で上に出るのと同じく、最後に描きます。
- GPUI は文字を回せません。背表紙の題（`writing-mode: vertical-rl`）は、文字を立てたまま縦に積み、入りきらない分は 3 つの点で切ります。回った表紙の文字は位置だけを追い、水平のまま、表紙の狭くなった側に合わせた大きさで描きます。`tracking` は描きません。`ui-serif` は Georgia です。
- `coverImage` はありません。GPUI は画像を回せません。表紙は、EasyUI が作る文字の表紙です。
- 暗くした本は、1 枚の層として 38% にせず、面ごとに 38% で描きます。
- 詳細の欄が出入りするときの `blur(4px)` は描きません。ボタンの `active:scale-[0.97]` は、文字を 0.97 倍にします。
- 開いた本を棚の真ん中に寄せるとき、なめらかに動かさず、すぐ寄せます。
- `ariaLabel`・`className`・`prefers-reduced-motion` はありません。

### Calendar（`calendar`）

型: `Calendar`・`CalendarDate`・`CalendarMode`・`CalendarOptions`・`DateRange`・`WeekStart`

- 日付は JavaScript の `Date` でなく、`CalendarDate`（年・月・日）です。今日の日付は上の「自分で決めたこと」のとおりです。
- `locale` はありません。月と曜日の名前は英語（en-US）で、gallery のページと同じです。
- 選んだ日の `layoutId` の pill は、同じ月の日の間を動きます。月をまたいだ選択には付いていきません。
- 日の並びは、EasyUI の roving `tabIndex` と同じく 1 つの tab stop です。ただしフォーカスは日ごとの要素でなく並び全体の 1 つの handle が持ち、キーで日を動かす間もそこに残ります。枠は、フォーカスのある日に描きます。
- Enter と Space は、どちらも key down で日を選びます（browser の `<button>` では、Space は key up で選びます）。
- `tabular-nums` には従いません。

### Date Picker（`date-picker`）

型: `DatePicker`・`DateRangePicker`・`DatePickerAlign`・`DatePickerSide`

- popover は、`scale`（出るとき 0.96 から 1、消えるとき 0.97 へ）無しで、不透明度だけを変えて出入りします。GPUI は Calendar の要素をまとめて拡大縮小できません。popover は、`z-50` と同じく window のほかのものより上に描きます。
- 日付は locale によらず en-US の書き方（`Dec 13, 2026`）で出します。
- `className` は部品の `Styled` のメソッドです。部品の root に、部品の style のあとで効きます。

### macOS Folder Cards（`mac-os-folder-cards`）

型: `MacOSFolderCards`・`MacOSFolderCardItem`

- フォルダー（本体・タブ・ポケットからのぞく 3 枚のカード・前の蓋）は canvas の絵です。カードは `rotate` で回し、`scale` で大きさを変えます。文字は回せないので、回った位置に水平に描きます。蓋の `rotateX` は、本体の `perspective` 700px で写します。フォルダーの `scale`（hover・`whileTap`・出入り）は、絵をその中心から拡大縮小します。
- のぞくカードの小さな影（`shadow-sm`・`shadow-md`）は、回さずに描きます。
- 開いた grid は、EasyUI と同じく不透明度と位置を変えて出入りし、`scale`（0.98 から）はありません。

### Package Box（`package-box`）

型: `PackageBox`・`PackageBoxColors`・`PackageSlip`・`PackageSlipItem`

- 箱は、EasyUI では CSS 3D です。canvas の多角形にして、同じ変換と `perspective` で写し、ほかの面の平面より奥にある面から描きます。互いの平面をまたぐ面は、ブラウザーのように切り分けず、遠いものから描きます。
- 段ボールのざらつき（SVG の `feTurbulence`）は描きません。`inset` の影は、面の縁に沿ったグラデーションです。
- 伝票は canvas に描きます。GPUI は文字を回せないので、紙が回っている間は文字の行を紙の面の上の帯として描き、紙が正面を向くにつれて文字そのものを出します。文字はそれぞれ 1 行で、入りきらなければ「…」で切ります。`tracking` と `tabular-nums` は描かず、判子の文字は、回った輪の中で水平のままです。
- `ui-serif` は Georgia です（macOS の New York は名前で指定できません）。題の色は上の「自分で決めたこと」のとおりです。
- 判子の `mix-blend-mode: multiply` は、判子の色に紙の色を掛けた色にしました。
- `PackageBox::child` は、`children` と同じく伝票の代わりになります。ただし、紙が正面を向くときに、紙が描かれた大きさの箱に、縮めずに出します。紙が回っている間は白紙です。`label` と `symbols` は隠せるだけで、ほかのものに替えられません。`className`・`paperClassName`・`prefers-reduced-motion` はありません。
- 下のボタンの `active:scale-[0.97]` は、文字を 0.97 倍にします。

### Photo Box（`photo-box`）

型: `PhotoBox`・`PhotoPrint`・`PhotoArt`

- 写真は canvas に描き、EasyUI の transform と同じく回して拡大縮小します。写真の題は回せないので、回った位置に水平に描きます。写真の影は、写真の形を薄く重ねて、ぼかしに近づけます。
- 写真の絵は、EasyUI の 3 つの絵（`PhotoArt`）のどれかです。`src` の画像とほかの `art` はありません。GPUI は画像を回せません。
- 開いた写真の後ろの `filter: blur(2px)` と、表紙の `backdrop-filter` は描きません。表紙のすりガラスの帯は、ぼかさずに、グラデーションとマスクの形で描きます。
- `inset` の影は、上の縁の 1px の明るい線です。留め具の内側の影は描きません。
- `"Hiragino Sans","Noto Sans JP",…` の文字は Hiragino Sans です。`tracking` は描きません。
- カーソルは、写真の上と開いた写真の上で指の形です（`zoom-in`・`zoom-out` の代わり）。
- タッチは扱いません。GPUI にタッチの event がありません。

### Profile Card（`profile-card`）

型: `ProfileCard`

- 表紙の絵（丸い帯と楕円の形に重ねた放射状のグラデーション、うち 2 つは回してあります）は、同じ形の canvas の絵です。グラデーションは色の輪として描きます。「lower darkness」の層は、90% でなく不透明で描きます（色は黒から数段の範囲です）。
- Follow ボタンの `whileTap` と `hover:scale-[1.025]` は、描いた地と文字を中心から大きく・小さくします。`hover:brightness-[1.02]` は、色を 2% 明るくします。
- X のロゴ・認証の印・リンクの印・アバターの印は、SVG の path から canvas に描きます。線の丸い端は円で描きます。
- `letter-spacing`（`tracking-*`）は描きません。
- 大きさは `sm:` 以上のものです。

### Reveal Card（`reveal-card`）

型: `RevealCard`

- GPUI は要素を 3D に回せないので、カードの地・枠・光は、`rotateX` と `rotateY` で回し `perspective` 1000px で写したカードの canvas の絵です。中身は平らのままです。
- 光の `radial-gradient` は、回したカードの上に色の輪として描きます。
- `className` は部品の `Styled` のメソッドです。そこで渡した背景や枠の色は、回したカードの色になります。

### Spotlight Card（`spotlight-card`）

型: `SpotlightCard`

- pointer を追う 2 つの `radial-gradient` の層は、canvas に色の輪として描き、カードの角丸で切ります。GPUI に放射状のグラデーションがありません。
- `className` は部品の `Styled` のメソッドです。カードの root に、部品の style のあとで効きます。

### Stacked Cards（`stacked-cards`）

型: `StackedCards`・`StackedCard`

- `position: sticky` は、列が自分でします。描くとき、各カードを、スクロールする領域（無ければ window）の上端から `4.5rem + 16px × 番号` の位置にとどまるように下げ、列の終わりより下には出しません。sticky の箱が、包むブロックの中にとどまるのと同じです。
- カードの `scale`（`useScroll` と `useTransform`、上辺の中央から）は、その大きさでカードを描きます。幅・文字・余白・角を縮め、元の大きさのカードの位置の中央に置きます。追うスクロールの進み具合は、1 つ前のフレームのものです。
- 読み込めない画像は、暗い 2 色のグラデーションにします（上の「自分で決めたこと」のとおり）。画像の `hover:scale-105` は描きません。GPUI は四角にしか切れず、拡大した画像がカードの角丸の外に出ます。
- `tracking-tight` は描きません。ブレークポイント（`sm`・`md`・`lg`）は window の幅に従います。CSS が viewport の幅に従うのと同じです。

### Story Cards（`story-card`）

型: `StoryCards`・`StoryCard`

- 読み込めない画像は、暗い 2 色のグラデーションにします。
- 下見の画像の `group-hover:scale-105` は描きません。カードの `whileHover` の `scale` は、描いた箱を中心から大きくし、文字の大きさは変えません。
- リンクの `backdrop-blur-md` は描きません。GPUI に backdrop の filter がありません。
- 矢印キーは、EasyUI の `window` の listener と同じく、window のどこからでも物語を動かします。ただし、キーを受けて止めた要素（文字入力や Calendar）があれば動かしません。
- タッチのスワイプは扱いません。GPUI にタッチの event がありません。
- `useReducedMotion` と `tracking-tight` には従いません。
