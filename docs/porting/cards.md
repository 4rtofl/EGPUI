# 群 cards の報告

群 cards の 12 部品を、ブランチ `feat/cards` で作りました。部品ごとに 1 つの commit です。push と PR はしていません。

そのあと `feat/easyui-all` に進め、12 部品の Tab で止まる要素・フォーカスの枠・キーの操作を EasyUI に合わせました。共通の部分に入った `motion`（`Spring::from_duration` など）と `TailwindText` を使い、群の中の同じ写し（`TextSize`・`mix_srgb`・Tailwind の曲線や framer-motion の既定の spring の定数）は消しました。

## 確かめたこと

- `cargo fmt --all`・`cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`・`cargo test --locked --features gpui/runtime_shaders`・`cargo build --example gallery --features gpui/runtime_shaders` が通ります（`CARGO_BUILD_JOBS=4` で流し、test は 228 件と 143 件が通り、1 件は ignore）。
- 12 部品の gallery のページを、それぞれ `./target/debug/examples/gallery <slug>` で 5 秒動かし、落ちずに動き続けること、ログに panic が無いことを確かめました。
- 見た目は、`EGPUI_SHOT` と `EGPUI_SCRIPT` で暗い表示と明るい表示の窓の画像を写し、easyui.site の見本と比べました（「見本との見た目の比較」）。

## 統合する側に直してほしいところ

共通の部分は直さずに、群の中で代わりを作りました。前に書いた `spring_for` と `TextSize` は、統合する側が `Spring::from_duration` と `TailwindText` にしたので、群の中から消しました。

1. `focus::is_focus_visible` は、Tab や `focus_from_key` が最後にフォーカスを移した handle を覚えたままで、mouse でフォーカスが移っても消えません。Tab で X に移り、ほかを click し、もう一度 X を click すると、X に枠が出ます（Button も同じです）。browser では click で移ったフォーカスに `:focus-visible` は当たりません。root の `on_mouse_down` で覚えた handle を消すか、`focus::focus_from_mouse` のような関数があると直ります。群の中では、1 つの handle で日の並び全体を受ける Calendar と、本ごとの handle を持つ Bookshelf が、click されたことを自分で覚えて枠を消しています。Date Picker は、日を選んで閉じたとき、そのときのフォーカスが `is_focus_visible` かで trigger の枠を決めるので、Tab で日の並びに入ってから mouse で日を選ぶと trigger に枠が出ます。
2. GPUI は、フォーカスのある要素の `on_click` を Enter と Space の key up で呼びます。browser のリンク（`<a href>`）は Enter だけで開くので、群の中では、Space の click（`ClickEvent::Keyboard` の `KeyboardButton::Space`）を除いて開いています（Profile Card・Stacked Cards・Story Cards）。ほかの群にもリンクがあれば、`focus` に「リンクとして click を受けるか」を返す関数があると、同じ形で書けます。
3. GPUI の Tab は、フォーカスのある要素が描かれなくなると、window の最初の tab stop へ進みます。browser は消えた要素の位置の次へ進みます。群の中では、macOS Folder Cards が、消えた側の handle を大きさの無い要素に持たせて、browser と同じ所へ進むようにしています。
4. `src/card_canvas.rs`（3D の面を写して前後を決めて描く `Scene3`、放射状のグラデーション、グラデーションの帯、canvas に文字を描く関数）は、群の中だけで使っています（`pub` でない `mod card_canvas;`）。ほかの群も要るなら、共通の場所へ移してください。
5. easyui.site の Preview の欄（`relative min-h-[360px]`）は、見本を `w-full flex items-center justify-center` の中に置くので、見本は中身の幅に縮み、高さ 360px 以上の欄の中で上下の真ん中に来ます。gallery のページは上から並べ、幅いっぱいに広げます。幅で形の変わる Reveal Card は、ページの側で同じ形に包みました。`examples/gallery/main.rs` でページを同じ形の中に置くと、部品ごとに包まなくて済みます。
6. `EGPUI_SCRIPT` について 2 つです。(a) 画像全体の透明度が下がって写ることがありました（#1c1c1f の所が #070708 で、白地に重ねると白っぽく見えます）。同じ手順を流し直すと直りました（Bookshelf・Date Picker・AI Agent Activity・明るい表示の AI Agent Activity で 1 回ずつ）。(b) `click` だけでは押されないページがありました（Bookshelf の本、AI Agent Activity の Collapse all）。先に `move` して 300ms 以上待つと Bookshelf の本は開き、Collapse all は、さらに `down` と `up` に分けると押されました。
7. GPUI はパスを 8 bit の中間の texture に描くので、半透明のパスを重ねると重ねるたびに色が丸められ、薄い色の色相がずれます（Spotlight Card の光が紫と緑に寄りました）。群の中では、放射状のグラデーションを内の円を抜いた輪で描き、各画素を 1 回だけ塗る形にしました（`card_canvas::Radial::paint`）。ほかの群の、半透明の輪を重ねる光も同じずれが出ます。
8. GPUI の svg（resvg）はシステムの書体しか見ないので、resvg で回して描く字は、Geist が Helvetica Neue に、JetBrains Mono が Menlo になります（Bookshelf の背、Photo Box の写真の題、Package Box の印）。assets の書体を resvg に渡す関数があると、同じ書体になります。
9. `image` は dev-dependencies にしか無いので、群の中で `RenderImage` を作るとき、`canvas_2d::bmp` で BMP にして GPUI に読ませています（Stacked Cards・Story Cards の写真の角）。`image` が dependencies にあると、BMP を通さずに作れます。

## 自分で決めたこと

- gallery のページの中身は、`src/components/docs/detail/demos/items/<slug>.demo.tsx`（中で別の demo を呼ぶものは `src/components/docs/detail/demos/<slug>.demo.tsx`）に合わせました。セッション「EGPUI 作成方針」から、そう知らせがあったためです（`AGENTS.md` の `previews/items` の記述は、`feat/easyui-all` の b4562ac で直っているとのことです）。
- Stacked Cards と Story Cards は、画像を読み込めないとき暗い 2 色のグラデーションを出します（gallery は `examples/gallery/http.rs` で web の画像を読みます）。Photo Box と Bookshelf では、画像を回せないので、画像を受け取る props を作らず、EasyUI が描く絵と表紙だけにしました。
- Stacked Cards のカードの題（`h3`）は、部品の class の色（text-white など）にしました。easyui.site では、サイトの `h3` の色（text-primary）が当たり、暗い表示で #f2f2f3、明るい表示で #0a0a0a になって、明るい表示の暗いカードでは題が読めません。
- Bookshelf の本は perspective なしで描きました。EasyUI は本の枠に `perspective` を付けていますが、本の containing block はその中の位置指定のある要素で、perspective を持たないため、ブラウザは本を perspective なしで描きます（easyui.site で、開いた表紙の裏の幅が 143 × cos 14° = 138.8 になることを確かめました）。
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

## 見本との見た目の比較

12 部品を easyui.site の見本と並べて比べました。gallery は `EGPUI_SHOT`・`EGPUI_SCRIPT` で写した画像の画素を測り、見本は Chrome で要素の大きさと色を `getComputedStyle`・`getBoundingClientRect` で測りました。この Mac は「視差効果を減らす」が有効なので、`useReducedMotion` を使う見本は、それを外したタブで比べました。

全部品に共通の残る違いは 2 つです。easyui.site の字には負の字間（12px で約 -0.15px）があり、GPUI の字は字間を付けられないので、gallery の文字列が少し長くなります（Reveal Card の枠は 346.8px に対して 355px）。また gallery のページは見本を上から並べるので、見本の欄の上下の真ん中の位置とは縦の位置が違います（「統合する側に直してほしいところ」の 5）。

### AI Agent Activity

- 同じ所: 大きさ・色・字（暗い表示と明るい表示）、Running の輪、Collapse all を押した形（すべて閉じ、Generate output が Active）。
- 直した所: 影を CSS と同じぼけ方にし、実行中の丸の `ring-2` を地の下を塗らない outline にし、枠のある箱のフォーカスの枠を枠の外から描くようにしました。

### Bookshelf

- 同じ所: 閉じた本の大きさ、hover の形（背と表紙の位置）、開いた形（頁 137 × 193、表紙の裏の幅 139、位置）、下の説明の字。
- 直した所: 背の題を、resvg で回した 1 行の絵にしました。本の影を CSS と同じぼけ方にしました。表紙の裏の縞の色の順を CSS と同じ（0〜3px が 16%、3〜6px が 9%）にしました。表紙と題の頁の著者名を字間（0.2em・0.22em）付きで折り返し、題の頁では著者名の行数に合わせて題の位置を決めるようにしました。本を perspective なしで描きました（「自分で決めたこと」）。
- 残る違い: 説明の `blur(4px)` は描きません（GPUI に filter が無い）。Sans と Mono の背の題はシステムの書体です（resvg）。傾いた表紙の字は傾かずに水平のまま描き、著者名のほかの字間は描きません。

### Calendar

- 同じ所: 大きさ・色（暗い表示と明るい表示）、選んだ日の白い地、hover の地（gallery #252525、見本 #262626）。明るい表示の枠（黒 6%）は、どちらもページの地とほぼ同じ色で見えません。
- 直した所: ページの枠の影を CSS と同じぼけ方にしました。
- 残る違い: 見本は ja の書き方（2026年12月、日 月 火）で、gallery は en-US です。

### Date Picker

- 同じ所: trigger 288 × 40、開いたときの枠 #525252、窓 278 × 314（trigger の 8px 下、地 #0a0a0a、枠 #262626、角丸 19.6）。opacity の動き（見本は 52ms で 0.34、102ms で 0.73、202ms で 0.97）は、gallery の spring（520・38・0.7）から計算した値と、始まりの約 8ms を除いて同じです。
- 直した所: 窓の影を CSS と同じぼけ方にし、trigger のフォーカスの枠を枠の外から描くようにしました。
- 残る違い: 窓の `scale`（0.96 から 1）は描きません（GPUI は日の並びを拡大縮小できない）。日付の書き方は Calendar と同じです。

### macOS Folder Cards

- 同じ所: フォルダー 192 × 143.5 と影、hover で札が出る高さと前のふたの傾き（3px 以内）、開いた札（377 × 125.5、間 14px、地 #1c1c1f、枠 #29292c、角丸 25.2）、明るい表示。
- 直した所: 影を CSS と同じぼけ方にし、Close のフォーカスの枠を枠の外から描くようにしました。

### Package Box

- 同じ所: 閉じた箱と地面の影、開いた伝票の大きさと位置、字の大きさ。
- 直した所: 箱の影を CSS と同じぼけ方にしました。PACKING SLIP と TOTAL を字間 0.18em で、印の語を字間 0.16em で -10° 傾けて描くようにしました。
- 残る違い: 見本の題（Thank you, Ana.）はサイトの `h3` の色で白くなり見えませんが、gallery は ink の色です（「自分で決めたこと」）。印の語はシステムの書体です（resvg）。段ボールの地の模様（`feTurbulence`）は描きません。

### Photo Box

- 同じ所: 閉じた形と開いた形の位置、明るい表示。
- 直した所: 表紙の段階の色を継ぎ目なく塗り、影を Gaussian のぼけと同じ濃さで重ね、写真の題を写真と一緒に傾け、箱の字（`tracking-[0.24em]`）の間を空けました。
- 残る違い: 表紙の `backdrop-filter` と、開いた写真の後ろの `blur(2px)` は描きません（GPUI に無い）。表紙の題の字間（0.02em）は描きません。

### Profile Card

- 同じ所: カード 448 × 540、角丸 30、帯の層、明るい表示。
- 直した所: 影を CSS と同じぼけ方にしました。帯の丸い端の層の段階の色が抜けていたのを直しました。
- 残る違い: 下の濃い層は不透明で描くので、見本で 90% の opacity から透ける下の青の縁は出ません。字間は描きません。Follow・アバター・リンクの hover と押した形は元の値（1.025 倍・0.97 倍・-3px・75%）で作り、画像では比べていません。

### Reveal Card

- 同じ所: カードの高さ 159、色（暗い表示と明るい表示）、マウスを枠の 80%・30% に置いたときの傾きと光。
- 直した所: ページで枠を中身の幅に縮めました（見本の Preview と同じ形）。
- 残る違い: 幅は字間の分だけ広く、355px です。

### Spotlight Card

- 同じ所: 大きさ・色（暗い表示と明るい表示）、光の大きさと位置。
- 直した所: 光が紫と緑に寄っていたのを、見本と同じ灰色にしました（「統合する側に直してほしいところ」の 7）。

### Stacked Cards

- 同じ所: 見本と同じ幅（678px）にしたときの並びと折り返し、色（暗い表示で地 #09090b と枠 #27272a、明るい表示で #ffffff と #e4e4e7、本文 #d4d4d8・#52525c）、角丸 28、影 0 20px 50px 黒 50%。
- 直した所: 影を CSS と同じぼけ方にしました。写真の右の角が四角く出ていたのを、カードの角で丸めました。
- 残る違い: 題の色は部品の class の色です（「自分で決めたこと」）。本文の字間（`tracking-tight` と見本の字間）が無いので、折り返しの位置が少し違います。gallery のページの幅は見本のコードの `max-w-5xl`（1024px）で、easyui.site の欄（678px）より広いです。スクロールで重なる動きは比べていません。

### Story Cards

- 同じ所: 札の幅の割合（68%・12%・8%・6%）、題と本文の大きさ、色、明るい表示。
- 直した所: 影を CSS と同じぼけ方にし、ボタンの focus の ring を outline にし、フォーカスの枠を枠の外から描くようにしました。写真の角が四角く出ていたのを、札の角で丸めました。札の幅が動く間も、角の正方形だけを切り抜いて描きます。
- 残る違い: hover で札は 1.02 倍になりますが、写真の `group-hover:scale-105` は描きません（拡大した写真が札の丸い角の外に出るため）。リンクの `backdrop-blur-md` は描きません。

## 共通の部分をまとめたあとの比較

`feat/easyui-all` の 63deb53（字間の `text::TrackedText`・「…」で切る `truncate::TruncatedText`・`layout`・`focus::keyed_focus`・`canvas_2d::Radial`・Preview の欄と同じ置き方など）を取り込んだ build で、12 部品を暗い表示と明るい表示で写し、easyui.site の見本と比べ直しました。見本の動きは、前と同じく `prefers-reduced-motion` を外したタブで測りました。

- 12 ページとも、`EGPUI_SCRIPT` で Tab・Enter・Space・Escape・Shift-Tab と部品の上の click を送って動かし、落ちず、ログに panic はありませんでした。
- まとめで変わった所（フォーカスの handle、測る関数、影、`inset_0`、Package Box の光と地面の影、Calendar の下地の動き、Date Picker・Story Cards の「…」で切る文）は、前に比べた形と同じでした。
- 新しく描けるようになった字間（`TrackedText`）と、数字の幅を揃える `tw_tabular_nums()` を付けました。そのあと `feat/easyui-all` の 0d02144 で `TrackedText` に折り返す形（`wrap()`）と「…」で切る形（`truncate()`）が入ったので、折り返す文と「…」で切る文にも字間を付けました。
- gallery は、押してから形が写るまで約 100ms かかります。動きの途中は、押してから 100ms より後の形で比べました。

### AI Agent Activity

- 同じ所: 暗い表示と明るい表示の並びと色、Collapse all を押した形。
- 直した所: 時間（`42ms` など）に `tabular-nums` を付けました。題の `tracking-tight` を `TrackedText::truncate()` で描きました。「Activity」は gallery 47.0px・見本 47.13px、「Analyze request」は 97.0px・97.22px です。

### Bookshelf

- 同じ所: 棚、hover の形、開いた形。開いた本の題（24px）の幅は、gallery の字の範囲が 188.5px、見本が 188.23px です。
- 直した所: 表紙の題を `tracking-[-0.02em]` で折り返し、開いた本の題を `tracking-[-0.025em]` で折り返して描き、評価の数に `tabular-nums` を付けました。
- 残る違い: hover で傾いた表紙の題は、表紙の描いた幅に合わせて縮めるので、見本の幅と比べられません（2 行とも見本の 0.816 倍と 0.810 倍で、同じ割合で縮んでいます）。

### Calendar

- 同じ所: 並びと色、選んだ日の下地の動き。見本の下地は、押してから 54ms で 0.302、105ms で 0.681、155ms で 0.864 まで動きます。gallery で最初に写せた形は 86% で、見本の 155ms の形と同じ位置です。
- 直した所: 日の数に `tabular-nums` を付けました。
- 残る違い: 日付の書き方（見本は ja、gallery は en-US）は前と同じです。

### Date Picker

- 同じ所: 開いた形、日を選んだあとの trigger の字（`Dec 24, 2026`）。
- 残る違い: 前と同じです（窓の `scale` を描かないこと、日付の書き方）。

### macOS Folder Cards

- 同じ所: 閉じた形、開いた札の並び、明るい表示。

### Package Box

- 同じ所: 閉じた箱、地面の影（`Radial` で描くようになった影は、見本と同じ広がりの灰色）、開いた伝票の並び。
- 直した所: 伝票の題と合計に `tracking-[-0.02em]` を付けました。題は gallery 195.0px・見本 195.54px、合計は 68.0px・69.72px です。
- 残る違い: 伝票の `tabular-nums` は描きません。伝票の字は canvas に描き、群の `card_canvas::Text` が字の font features を持たないためです（Text を作る所が 19 あり、効果は数字の幅の 1〜2px なので、今回は足していません）。

### Photo Box

- 同じ所: 閉じた形、明るい表示。
- 直した所: 表紙の題に `tracking-[0.02em]` を付け、折り返して描きました（84.5px から 86.0px）。

### Profile Card

- 同じ所: 帯の絵（見本と同じ形）、カードの大きさ。
- 直した所: 名前・handle・Follow・数・リンク・自己紹介に `tracking-*` を付けました。名前の左から印までは 83.0px から 75.5px（見本 73.3px）、200K から 72 までは 126.0px（見本 126.7px）、自己紹介は 174.0px から 164.5px（見本 166.50px）になりました。

### Reveal Card

- 同じ所: カードの大きさと色。統合する側が gallery のページを Preview の欄と同じ置き方にしたので、前にページで足した包みは外れています。

### Spotlight Card

- 同じ所: 光の色。pointer の下の色は #434e54 で、元のコードの白 18% と空色 8% を #1c1c1f に重ねた値（#444e55）と同じです。

### Stacked Cards

- 同じ所: 並び、色、写真の角、明るい表示。
- 直した所: 題と見出しの `tracking-tight` を、折り返して描きました。ページを一時的に見本と同じ 678px にすると、題は見本と同じ「Annual / letter / 2025」の 3 行に折り返し、各行は gallery 156.5px・121.5px・119.5px、見本 156.45px・124.92px・123.38px です（見本は字の左右の余白を含む幅です）。

### Story Cards

- 同じ所: 次へ送ったあとの形（同じ写真・題・並び）と途中の形（出ていく札が細くなり、入る札が広がる順）。
- 直した所: 見出しの `tracking-tight` を `TrackedText::truncate()` で、札の題の `tracking-tight` を `wrap()` で描きました。見出しは gallery 248.0px・見本 249.93px、札の題は 307.0px・310.36px です。
- 残る違い: 札の題の `line-clamp-2` は、3 行目からを隠すだけで、切った所に「…」を付けません。

### 統合する側に頼んだこと

字間を持つ「…」で切る文と折り返す文を頼み、`TrackedText::truncate()`・`wrap()` として入りました（136ce8f、0d02144 で直りました）。136ce8f の `truncate()` は、中身の幅の箱の中で場所があっても「…」を付けていました（AI Agent Activity の「Activity」が約 4px 狭く切られて「Activi…」に）。0d02144 で切られなくなったことを確かめました。
