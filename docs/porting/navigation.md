# 群 navigation の報告

群 navigation の 16 部品を、すべて作りました（ブランチ `feat/navigation`）。部品ごとにモジュールと gallery のページを作り、部品ごとに commit してあります。

あとから、16 部品のキーボードでの操作とフォーカスの枠を、EasyUI と同じにしました（[キーボードとフォーカス](#キーボードとフォーカス)）。

そのあと、16 部品の見た目と動きを easyui.site の見本と並べて比べ、違っていた 12 部品を直しました（3 部品は影のぼけ方だけ）（[見本との見た目の比較](#見本との見た目の比較)）。

共通の部分をまとめたあとの build で、もう一度見本と比べ、8 部品を直しました。動きの曲線は、比べた 5 部品とも見本と同じでした（[共通の部分をまとめたあとの比較](#共通の部分をまとめたあとの比較)）。

統合する側に頼みたいことは 3 つです（[共通の部分に直してほしいこと](#共通の部分に直してほしいこと)）。

1. `motion::animate` は、呼ばないフレームが 1 つあると動きの状態が消え、次に呼んだときに目標の値から始まります。doc に書くか、状態を残す仕組みがほしい。Dynamic Island は、これで初めて開く形の大きさが跳んでいました（群の中で直しました）。
2. gallery の画像は起動からの時間でしか撮れないので、押したあとの動きの途中を撮れません。決まった時刻に状態を変えるか、値を書き出す仕組みがあると、動きの途中を比べられます。
3. 群の中だけで使っている `src/nav_layout.rs` の処理は、ほかの群でも使えます。共通の場所に移すかを決めてほしい（[群の共通モジュール](#群の共通モジュール-srcnav_layoutrs)）。

前に頼んだフォーカスの記録（マウスを押すと消す）と 7 つのアイコンは、統合する側で直してもらいました。gallery も EasyUI と同じアイコンになっています。

## キーボードとフォーカス

16 部品のうち、フォーカスを取る要素の無い Sticky Pages を除く 15 部品を直しました。

- Tab で止まる要素: EasyUI で Tab が止まる要素（disabled でない `<button>`、`href` のある `<a>`、`tabIndex={0}`）を、`tab_stop(true)` の `FocusHandle` で止まるようにしました。`tabIndex={-1}`・disabled・`inert` の要素は入れていません。Animated Tabs と Pill Navigation は、EasyUI と同じく今のタブ・今の項目だけが止まります（roving tabindex）。
- 枠: 元の class と `index.css` の決まりどおりに描きます。`focus-visible:ring-2 ring-*` は、その色の 2px の線を box に沿って描き、`outline-none` だけの要素には `index.css` の outline（2px の `--indicator-active`、2px 外）も描きます。`focus-ring` は `focus::focus_ring`、`focus-visible:outline-none` の要素は outline を描きません。
- キー: ボタンは Enter と Space で押せます（GPUI がフォーカスのある要素の `on_click` を呼ぶ）。リンク（`<a href>`）は Enter だけで動き、Space では動きません。元の `onKeyDown`（Animated Tabs の矢印・Home・End、Pill Navigation の矢印と Escape、Gooey Menu の開閉と矢印、Morphing Mega Menu の ArrowDown と Escape、Product Tour の Tab の閉じ込め）を写しました。キーで移したフォーカスには、`focus::focus_from_key` で枠を出します。
- `onFocus`: Breadcrumb（hover の背景）、Small Floating Dock（吹き出し）、Sidebar（hover の背景と、畳まれているときの吹き出し）、Morphing Mega Menu（panel を開く）は、フォーカスが来たときに、hover と同じ動きをします。フォーカスの変化は、描くたびに前のフレームと比べて見つけます。
- フォーカスを移す動き: Breadcrumb は「…」を押すと、出てきた最初の項目へ移します。Gooey Menu は開くと一覧へ、選ぶと trigger へ移します。Morphing Mega Menu は ArrowDown で panel の最初のリンクへ、Escape で trigger へ移します。Product Tour は開くと Next へ、閉じると開く前の要素へ移します。browser と同じく、キーで動かしたとき（とキーで来た要素から移したとき）だけ枠が出ます。

できないことは、部品ごとの「EasyUI との違い」に書きました。主なものは次の 2 つです。

- **Tab の順**: GPUI は、描いた順に Tab が止まります。後ろの要素より上に描くためにウィンドウの最後に描く要素（止まった Glass Navbar と Scroll Progress Navigation、Morphing Mega Menu の panel、Sidebar の引き出し、Product Tour のカード）は、Tab の順もページの最後になります。gallery のページでは、その後に Tab の止まる要素が無いので、順は EasyUI と同じです。Product Tour は EasyUI でも body の最後に置くので、同じ順です。
- **`inert`**: 描いた要素を Tab の並びから外す方法が GPUI に無いので、Morphing Mega Menu の選んでいない中身は、消えきって描かなくなるまで（0.18 秒）Tab で止まります。

あわせて、群に残っていた framer-motion と Tailwind の値の写しを `motion` の値に置き換えました（`Spring::FRAMER_SCALE`・`Spring::from_duration`・`Tween::FRAMER_DEFAULT`・`Tween::tailwind`・`Tween::ease_in_out`）。Tailwind の `transition-colors` で動く色は `motion::mix_css` で混ぜます。

## 見本との見た目の比較

この節は、共通の部分をまとめる前の比較です。今の build で比べた結果は [共通の部分をまとめたあとの比較](#共通の部分をまとめたあとの比較) にあります。

16 部品を、easyui.site の部品のページの見本と並べて比べました。見本は Preview の欄（幅 840）で `getBoundingClientRect` と `getComputedStyle` の値を読み、gallery は `EGPUI_SHOT` で撮った画像の画素を測りました。暗い色と明るい色の両方で比べ、開いた形・選んだ形は gallery の初めの値を一時的に変えて撮りました（その変更は commit していません）。

動きは、16 部品の transition の値（stiffness・damping・mass・duration・delay・ease）を元のコードと並べ、すべて同じでした。動きの途中の値は、Dynamic Island の開く動きだけ、見本と gallery の曲線を並べました（[動きの途中を撮る](#動きの途中を撮る)）。ほかの部品は、終わりの形だけを比べています。

### 全体で残る違い

- **字間**: easyui.site の body には `letter-spacing: -0.011em`（12px で -0.13px）が掛かり、`tracking-tight` の文はさらに詰まります。GPUI に字間の指定は無いので、文字の並びが 1 字 0.15〜0.35px 広くなります。文の幅で決まる箱（Hamburger Menu の枠、Pill Navigation と Animated Tabs のバー、Dynamic Island の開いた形）が 6〜8px 広くなり、Sidebar と Scroll Progress Navigation では折り返す語が 1 つずれます。
- **半透明の地の下の影**: GPUI の `BoxShadow` は要素の下にも描くので、半透明の地にぼかしのある影を付けると、影が地に透けます。明るい色の Glass Navbar と Floating Action Dock では、90% の白のバーが #fbfbfb になりました（見本は白に近い色）。同じ組み合わせは Pill Navigation の子の一覧（90%）と Scroll Progress Navigation のバー（95%）にもあります（この 2 つは色を測っていません）。
- **欄の幅**: gallery のページの欄は 916 で、見本の欄は 840 です。欄の幅に合わせて広がる見本は並びが変わります（Glass Navbar のバーの幅、Gooey Menu の 3 つ目のメニュー）。

### Breadcrumb

- 同じ: 枠 544x62・角 19.6、項目（65.6x24 など）・項目の間 2・区切り 14px、暗い色と明るい色
- 直した: gallery の Home に House のアイコンが無かったので付けた
- 残る違い: なし

### Sidebar

- 同じ: 行の位置、項目 231x36・角 14、数の札 18x16、開いた子の行（199x32・間 2・左の線）、畳んだ形（幅 56）、明るい色（選んだ行 #ededed）、影
- 直した: 右の欄の文で、kbd が文の中に入らず「Press ⌘B」のあとで改行し、はみ出していた。語ごとに分けて 3px の間で折り返し、kbd を JetBrains Mono 10px にした。影のぼけ方
- 残る違い: 字間の分だけ 1 行目が約 6px 広く、最後の「the」が次の行に送られる

### Glass Navbar

- 同じ: 枠の上 24・高さ 116・角 19.6、バー 50 高・角 25.2・左右 24 の余白、ロゴ 28、Platform の丸 71x28、New の札 30x15、Deploy Now 94x28、色、影
- 直した: 見本に無い「Sticky in a scrolled element」の節を gallery から消した。開閉ボタンと、小さい画面で選んだリンクの focus の枠を、ボタンの枠の外に描くようにした。影のぼけ方
- 残る違い: バーの幅（見本 758、gallery 834）は欄の幅の違い。明るい色のバーの地は、影が透けて #fbfbfb になる

### Hamburger Menu

- 同じ: 枠の上 48・高さ 142・角 25.2・影、ボタン 44、3 本の線の位置、開いた形の ✕、等幅の文の位置
- 直した: なし
- 残る違い: 枠の幅 264（見本 256）。等幅の文にも字間が掛かるため

### Pill Navigation

- 同じ: バーの上 48・高さ 42、丸 32、内側の影、選んだ丸 #fafafa と文字 #050505、Motion を押したときの子の一覧（8px 下・高さ 38、最初の Spring Physics を選んで 28 高・#2e2e2e・枠 #404040）
- 直した: 影のぼけ方（CSS の blur の半分の標準偏差で描く）
- 残る違い: バーの幅 339（見本 333）と子の一覧 314（見本 307）は字間の分

### Animated Tabs

- 同じ: バーの上 32・高さ 42・角 14、選んだ丸 88x32・角 11.2・影、下の箱の上 90・高さ 50・角 19.6、暗い色と明るい色
- 直した: なし
- 残る違い: バーの幅 291（見本 284.5）は字間の分

### Scroll Progress Navigation

- 同じ: 上の 2 つの文、枠の上 32・高さ 365・角 25.2、見出しの帯 63、バー 38（ボタン 28）、カード 133 高・間 24・角 19.6、文字の大きさと色
- 直した: 影のぼけ方。floating の形の `ring-1 ring-white/5` を spread の影から枠の外の線に換えた。上へ戻るボタンの focus の枠を、ボタンの枠の外に描くようにした
- 残る違い: 見本のスクロールする欄にはスクロールバー（約 6px）が出て、カードが 528 になる。GPUI はスクロールバーを描かないので 534。段落は字間の分で折り返しが 1 語違う

### Slide Pagination

- 同じ: 幅 320・上 48、ボタン 32・角 11.2・間 4、選んだ丸 #f2f2f3 と文字 #111113、前後のボタンの枠 #29292c
- 直した: 前後のボタンの focus の枠を、ボタンの枠の外に描くようにした
- 残る違い: なし

### Floating Action Dock

- 同じ: バーの上 40・216x62・角 25.2・影、ボタン 40・間 10・角 19.6、選んだボタンの色、アイコン 20、下の文の位置、暗い色と明るい色
- 直した: 選んだ印の点が 1px 下、吹き出しが 1px 上にあった。CSS の absolute はボタンの 1px の枠の内側から測るので、-4・-32 を -3・-31 にした。影のぼけ方。focus の枠を、ボタンの枠の外に描くようにした
- 残る違い: 明るい色のバーの地は、影が透けて少し暗い

### Small Floating Dock

- 同じ: dock 192x55（scale 0.95）、ボタン 38、数の札の位置（-3）、影、色
- 直した: dock が親の中の absolute で置かれ、枠の中の文に重なっていた。見本は `fixed` で窓の下から 24px・中央に出るので、ウィンドウと同じ大きさの層を `anchored` と `deferred` で描き、その下から置いた。gallery の枠は見本と同じく文の幅に縮むようにした。選んでいないボタンの focus の枠を、ボタンの枠の外に描くようにした。影のぼけ方
- 残る違い: Tab の順が、ページのほかの要素の後になる（`deferred` で最後に描くため）

### Gooey Menu

- 同じ: 閉じた形（306x56・角 28、44 の丸、156x44・角 12）、開いた形（板の上 108・306x284・角 22、項目 286x44・左から 10、選んだ項目 #232323・角 14、青い点 6px・右から 12、文字 15.5px #dcdcdc と選んだ項目の #fff）、明るい色（板は黒のまま）
- 直した: なし
- 残る違い: 見本の欄（840）では 3 つ目のメニューが 2 行目に送られ、gallery の欄（916）では 1 行に並ぶ

### Morphing Mega Menu

- 同じ: 閉じた形（項目 32 高・上 48、下の文の上 200）、開いた形（板 542x230・上 100・角 25.2、アイコンの箱 32・左から 21、矢印は 12 の正方形を 45° 回して中心を板の上の線に置く）、開いた項目の地 #171717（明るい色 #f5f5f5）、板の枠 #262626（明るい色 #e5e5e5）
- 直した: 影のぼけ方
- 残る違い: 項目の幅が字間の分だけ広い

### Dynamic Island

- 同じ: 閉じた形 82x46・上 147、アバター 28、Profile 382x222.5・角 26、Share 227、島の地 #141416、明るい色
- 直した: 初めて開く形で、大きさが spring で動かずに跳んでいた（[`motion::animate` を呼ばないフレーム](#motionanimate-を呼ばないフレーム)）。アバターが動きの途中で島の外（左へ 71px）へ出て戻っていたので、中身の中の場所へまっすぐ動くようにした。`0 0 0 1px` の影を、spread の影から島の外の線に換えた。影のぼけ方
- 動き: 開く動きの幅の進み具合を並べると、65ms で見本 39%・gallery 40%、105ms で 70%・72%、270ms ごろの行き過ぎが 0.76%・0.77% で、同じ曲線だった
- 残る違い: 開いた形の幅 328（見本 320）は、挨拶の文の `tracking-tight` が無いため。動きの途中は、見本は `scale` で中身ごと伸び縮みし、gallery は大きさそのものを動かして中身を真ん中に置く。GPUI は外形の矩形で切り取るので、はみ出した中身が枠の線と丸い角の上にも描かれる

### Stepper

- 同じ: 横の形（枠の上 66・高さ 306、段の丸 28、中の箱の上 151・高さ 140、ボタン 32）、縦の形（枠の高さ 498、中の箱の上 343）、明るい色
- 直した: なし
- 残る違い: なし

### Product Tour

- 同じ: 閉じた形（上 16、数の箱の上 68・高さ 80.5、Recent Activity の上 164.5・高さ 96、下の文の上 276.5）、案内のカード 340x163・角 25.2、明るい色、Live の色 #00bc7d
- 直した: 案内のカードが窓の中央より 1px 下に出ていた。置き場所の計算に渡すカードの高さに、カードの枠の 2px が入っていなかった。影のぼけ方
- 残る違い: なし

### Sticky Pages

- 同じ: 上の帯 42、箱の上 58・高さ 460、カードの上 75・高さ 192、次のカードの上 283・高さ 300、明るい色（見本も、カードは暗いまま見出しが暗い文字になる）
- 直した: 影のぼけ方
- 残る違い: なし

## 共通の部分をまとめたあとの比較

共通の部分をまとめたあとの build（`feat/easyui-all` の f46b701 まで取り込んだ形）で、16 部品を easyui.site の見本ともう一度比べました。直したのは 8 部品で、残る違いの多くは、easyui.site の body に掛かる字の間（[body の字の間による違い](#body-の字の間による違い)）です。

- 見た目: gallery の欄（幅 980）と同じ幅に、見本の Preview の欄を JS で広げ、暗い表示と明るい表示で並べました。gallery は `EGPUI_SHOT` の画像の画素を、見本は `getBoundingClientRect` と `getComputedStyle` の値を測りました
- 動き: 見本は requestAnimationFrame で毎フレームの位置と大きさを読み、gallery は部品の中で値と時刻を一時的にログへ書いて（commit していません）、同じ進み具合になる時刻を比べました。この Mac の Chrome は `prefers-reduced-motion: reduce` を返すので、見本は `matchMedia` が reduce を返さない窓で開きました
- `EGPUI_SCRIPT` の画像は、起動ごとに押してから写すまでの時刻が数十 ms ずれ、写すあいだ 36〜40ms 描かないフレームがあります。そのため動きの曲線はログの値で比べ、画像は途中の形を目で見るのに使いました

### body の字の間による違い

easyui.site の body には `letter-spacing: -0.011em`（16px で -0.176px）が掛かり、`h2`・`h3` には -0.02em が掛かります。EGPUI は元のコードの `tracking-*` だけを写し、body の字の間はアプリが決めるので、文の幅で決まる箱が広くなります。

| 部品 | gallery | 見本 |
|---|---|---|
| Animated Tabs のタブの列 | 290.5 | 286.5 |
| Pill Navigation のバー | 339 | 333 |
| Hamburger Menu の枠 | 264 | 256 |
| Morphing Mega Menu の 4 項目の文の幅 | 336 | 330.9 |
| Product Tour の Start tour・+ New project | 85・106 | 82.8・103.3 |
| Sticky Pages の「Scroll Down to Stack Pages」（`h2`） | 269.5 | 260.4 |
| Glass Navbar のリンクの並び・Deploy Now | 約 10 広い・2 広い | |
| Stepper の Next Step | 2 広い（ラベルが広いぶん、段の間の線が短い） | |

Sidebar と Scroll Progress Navigation の段落は、`p` の字の間の分だけ 1 行に入る語が減り、最後の 1 語が次の行に送られます。表の差を引くと、ほかに位置や大きさの違いはありませんでした。

### Breadcrumb

- 同じ: 暗い表示と明るい表示の位置と形
- 直した: なし
- 残る違い: なし

### Sidebar

- 同じ: 暗い表示と明るい表示の位置と形。畳む動きの幅（248 から 56）は、見本の曲線を 10〜13ms 早めた形と同じ（gallery 44ms で 26.8%・見本 54ms、gallery 178ms で 92.1%・見本 191ms）。見本の遅れは、JS の click から次のフレームまでの分
- 直した: gallery のページの見本の外側に `py-6` があり、6px 下に出ていたので消した（7f996ad）
- 残る違い: 右の欄の文の最後の「the」が次の行に送られる（body の字の間）

### Glass Navbar

- 同じ: バーの位置と高さ、暗い表示と明るい表示
- 直した: ロゴの「EasyUI」の `tracking-tight` を `TrackedText` で写した（19fc5a9）。文の幅は 42（見本 43.5。見本の画像は 0.8 倍で測ったので ±1）
- 残る違い: リンクの並びと Deploy Now が広い（body の字の間）

### Hamburger Menu

- 同じ: 枠の位置と高さ、3 本の線、等幅の文の位置、明るい表示
- 直した: なし
- 残る違い: 枠の幅（body の字の間）

### Pill Navigation

- 同じ: バーの位置と高さ、選んだ丸、明るい表示。選んだ印の動きは、見本の曲線を約 16ms 早めた形と同じ（gallery 100ms で 41.8%・見本 116ms、gallery 300ms で 91%・見本 316ms）。見本は選んだ文字が太くなって項目の幅が変わるので、Access の止まる位置は 177.6 でなく 176.2 として比べた
- 直した: なし
- 残る違い: バーの幅（body の字の間）。reduce motion の窓の見本は、選んだ丸に影が無い（`reducedMotion` のときの形）。gallery は動きのある形（影あり）を描く

### Animated Tabs

- 同じ: タブの列と選んだ丸の位置、明るい表示。選んだ印の動きは、見本の曲線を 12〜17ms 早めた形と同じ（gallery 99ms で 41.4%・見本 113ms で 42.8%、gallery 349ms で 94.5%・見本 366ms）
- 直した: 中身の箱が欄の幅に広がっていた。見本はタブの列が `self-start` で縮み、中身の箱は列と同じ幅になるので、列だけを `align_self` で縮めた（8730d7a）
- 残る違い: タブの列と選んだ丸の幅（body の字の間）

### Scroll Progress Navigation

- 同じ: 上の 2 つの文、枠、バー、カードの高さと間、明るい表示
- 直した: 見本のスクロールする欄に出る 6px のスクロールバーを `scrollbar::Scrollbar` で描き、カードを 528 にした。カードのラベル（JetBrains Mono 10px）を `text::baseline_margins` で行の baseline に置き、ラベル・見出し・段落の文字の上下の位置を見本と 0.5px 以内にした（f5ce526）
- 残る違い: 段落の折り返しが 1 語違う（body の字の間）

### Slide Pagination

- 同じ: 暗い表示と明るい表示の位置と形
- 直した: なし
- 残る違い: なし

### Floating Action Dock

- 同じ: 暗い表示と明るい表示の位置と形
- 直した: なし
- 残る違い: なし

### Small Floating Dock

- 同じ: dock の大きさ 192x54（見本 191.9x55.1）、窓の下から 26（見本 25.4）、窓の中央、明るい表示
- 直した: なし
- 残る違い: なし

### Gooey Menu

- 同じ: 3 つのメニューの閉じた形、明るい表示
- 直した: 渡した trigger（プロフィールの丸）が欄の幅に広がった箱の中央にあった。見本は trigger を入れた箱が `inline-flex` で縮むので、箱を `div().flex()` で包んで左に置いた。選んだ項目の文の `tracking-[0.1px]` を写した（663940a）
- 残る違い: なし

### Morphing Mega Menu

- 同じ: 閉じた形、明るい表示。開く動きの値（opacity 0.18 秒、cubic-bezier(0.23, 1, 0.32, 1)）
- 直した: なし
- 残る違い: 項目の文の幅（body の字の間）

### Dynamic Island

- 同じ: 閉じた形 82x46、明るい表示。開く動きの幅（82 から 320）は、見本の曲線を約 12ms 早めた形と同じ（gallery 47ms で 155.1・見本 59ms で 154.9）で、行き過ぎは 321.9（見本 321.7）
- 直した: 挨拶と名前の `tracking-tight` を `TrackedText::truncate()` で写し、開いた形の幅が 328 から 320（見本 320）になった（19fc5a9）
- 残る違い: なし

### Stepper

- 同じ: 横の形の位置と大きさ、明るい表示。中身の入れ替えは、消える側が始まってから 51ms で opacity 0.17（見本 0.2）・76ms で 0.07（見本 0.08）、入る側が始まってから 36ms で 0.64（見本 0.66）・61ms で 0.88（見本 0.88）で、入る側は消える側の約 180ms 後に始まる（見本も約 180ms）
- 直した: なし
- 残る違い: ラベルと Next Step の幅（body の字の間）

### Product Tour

- 同じ: 閉じた形、案内のカード（窓の中央、340x163）、明るい表示
- 直した: 案内のカードの見出しの `tracking-tight` を `TrackedText::wrap()` で写した（19fc5a9）。「Welcome aboard」の文字の幅は 114.5 で、見本の文の箱 115.4（最後の字の後ろの -0.375px を含む）と同じ。eca0984 の `wrap()` でも変わらない
- 残る違い: ボタンの幅（body の字の間）

### Sticky Pages

- 同じ: 上の帯、箱、カードの位置と高さ、明るい表示
- 直した: gallery のページの「SCROLL CONTAINER」の `tracking-wider` を写した。部品の見出しと小見出しの `tracking-tight`・`tracking-widest` も写した（見本のページには出ない）（19fc5a9）
- 残る違い: 見出しの幅（`h2`・`h3` の字の間）

### キーとクリックで動かす

暗い表示と明るい表示の 16 ページで、`EGPUI_SCRIPT` から Tab・Enter・Space・Escape・Shift-Tab と、部品の中央と欄の隅の click を送り、落ちないことと、ログに panic と error が無いことを確かめました（f46b701 を取り込んだ build で、32 回とも exit 0）。

## 確かめたこと

共通の部分をまとめたあとの比較で直したあと（`feat/easyui-all` の f46b701 を取り込んだ上で）、全体で次を通しました。

- `cargo fmt --all`（変わったファイルなし）
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`（警告なし）
- `cargo test --locked --features gpui/runtime_shaders`（lib のテスト 235 件、doc のテスト 145 件が通過）
- `cargo build --example gallery --features gpui/runtime_shaders`

見本と比べて直したあと（`feat/easyui-all` の 6a2afd0 を取り込んだ上で）、全体で次を通しました。

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`（警告なし）
- `cargo test --locked --features gpui/runtime_shaders`（lib のテスト 221 件、doc のテスト 143 件が通過）
- `cargo build --example gallery --features gpui/runtime_shaders`
- 16 部品のページを `./target/debug/examples/gallery <slug>` で 1 つずつ開き、5 秒動かして、落ちないことと、ログに panic と error が無いことを確かめた

キーボードとフォーカスを直したあと（`feat/easyui-all` の b75e527 を取り込んだ上で）、全体で次を通しました。

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`（警告なし）
- `cargo test --locked --features gpui/runtime_shaders`（lib のテスト 206 件、doc のテスト 140 件が通過）
- `cargo build --example gallery --features gpui/runtime_shaders`
- 変えた 15 部品のページを `./target/debug/examples/gallery <slug>` で 1 つずつ開き、5 秒動かして、落ちないことと、ログに panic と error が無いことを確かめた

画面を撮れず、キーも送れないので、枠の見た目と、キーでの動きは確かめていません。

最初に 16 部品を作ったときは、最後の commit（Product Tour）のあとに、全体で次を通しました。

- `cargo fmt --all`（変わったファイルなし）
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`（警告なし）
- `cargo test --locked --features gpui/runtime_shaders`（lib のテスト 14 件、doc のテスト 21 件が通過）
- `cargo build --example gallery --features gpui/runtime_shaders`
- 16 部品のページを `./target/debug/examples/gallery <slug>` で 1 つずつ開き、5 秒動かして、落ちないことと、ログに panic と error が無いことを確かめた

画面は撮れないので、見た目は確かめていません。Product Tour は、開いた状態と、対象のある step（4 番目）から開いた状態でも、5 秒動かして落ちないことを確かめました（gallery のページを一時的に変えて確かめ、元に戻してあります）。

## 決めたこと

- **gallery の中身**: easyui.site の部品ページの実演（`src/components/docs/detail/demos/items/<slug>.demo.tsx`。中身が `INLINE_DEMO_COMPONENTS` を返すだけのときは `docs/detail/demos/<slug>.demo.tsx`）と同じにしました。AGENTS.md が挙げる `previews/items/<slug>.tsx` ではなく、easyui.site の部品ページに出る方を選びました。統合セッションの指示も同じで、指示が来る前からこの実演に合わせて作っていました。
- **スクロールで動く部品**（Scroll Progress Navigation・Sticky Pages・Glass Navbar）: スクロールする要素の `ScrollHandle` を受け、そのスクロール量で動かします。GPUI に `position: sticky` は無いので、置き場所の位置を毎フレーム測り、止まる位置までずらして描きます。後ろの要素より上に描くため（CSS の `z-index`）、ウィンドウの最後に、スクロールする要素の範囲で切り取って描きます。
- **Sticky Pages の角の丸み・影・枠線**: EasyUI のソースでは宣言だけで、easyui.site には描かれていません。部品の説明どおりに描きました（上の角を `rounded-t-3xl`、上向きの `shadow-2xl`、上の縁に `white/10` の 1px の線）。
- **ウィンドウ全体のキー**（Sidebar の ⌘B と Esc、Glass Navbar・Dynamic Island・Product Tour の Esc や矢印キー）: GPUI のキーの出来事はフォーカスのある要素の経路にしか届かないので、`App::observe_keystrokes` で受けます。
- **Product Tour の対象**: CSS の selector で要素を探せないので、対象の要素の子に `TourTarget::new(名前)` を置き、その名前を `TourStep::target` に渡す形にしました。

## 共通の部分に直してほしいこと

### `motion::animate` を呼ばないフレーム

`motion::animate` は、動きの状態を `window.use_keyed_state` に持ちます。この状態は、描くたびに呼ばれている間だけ残ります。測った大きさを目標にする動きで、まだ測れていないフレームに呼ばないと、状態が消え、次のフレームでは目標の値から始まります（spring で動かずに跳ぶ）。Dynamic Island では、ある形を初めて出すフレームにその中身が測れていないので、初めて開くときだけ大きさが跳んでいました。群の中では、最後に測れた大きさを覚えておき、測れないフレームはそれを目標にして直しました。`motion` の doc にこの決まりを書くか、呼ばないフレームがあっても状態を残す仕組みがあると、ほかの群でも同じ不具合を避けられます。

### 動きの途中を撮る

`EGPUI_SHOT_DELAY_MS` は起動からの時間なので、押したあとの動きの途中は撮れません。今回は、gallery のページに「起動 1.5 秒後に状態を変える」一時的なコードを入れ、部品の中で毎フレームの値を時刻と一緒に書き出して、見本を requestAnimationFrame で読んだ値と比べました（commit していません）。決まった時刻に状態を変える仕組みか、値を書き出す仕組みが gallery にあると、ほかの部品の動きも比べられます。

### 群の共通モジュール `src/nav_layout.rs`

群の中の部品だけが使う private モジュールです。ほかの群でも使えるので、共通に置くかを決めてください。

- `use_measured`・`measure`・`measure_in`: 要素の位置と大きさを毎フレーム記録する。`measure_in` はスクロールする要素の中での位置を記録する
- `animate_bounds`: 測った位置と大きさへ、背景などを spring で動かす（framer-motion の `layoutId` の代わり）
- `glide`: 持ち主が変わる `layoutId`（Sidebar の今の項目の背景）を、前の持ち主の場所から動かす
- `Hover`: hover を keyed state に持ち、色を `Tween::TAILWIND` と `motion::mix_css` で移す（Tailwind の `transition-colors`）
- `Press`: マウスを押してから離すまでを keyed state に持つ（`whileTap` の代わり）
- `use_focus`: 部品の id から作った key で `FocusHandle` を、描かれている間だけ持つ
- `use_tab_stop`: `use_focus` の、Tab で止まる `FocusHandle`
- `focus_after_click`: 押したあとにフォーカスを移す。キーで押したときだけ枠を出す
- `is_link_click`: リンクの押し方か（Space で押したときは、リンクは動かない）
- `ring`: `focus-visible:ring-*`（box に沿った線）を描く
- `on_window_key`: フォーカスの場所によらず、ウィンドウのキーを受ける
- `sticky_offset`・`on_top`・`fixed`: CSS の `sticky`・`z-index`・`fixed` の代わり
- `presence_wait`・`presence_wait_from`: `AnimatePresence mode="wait"`（前の要素が消えてから次が入る）
- `capsule`: canvas に、回した角の丸い帯を描く
- スクロールを 0.45 秒の ease-in-out で動かす処理（`behavior: "smooth"` の代わり）

### GPUI で分かったこと

- `overflow_hidden` は、要素の外形の矩形で切り取ります。角の丸みでも、枠の内側でも切り取りません。Sidebar の gallery では、枠の角の丸みを `Sidebar` 自身にも付けて合わせました。
- `on_hover` は要素ごとに 1 つしか持てません。
- Tab の止まる順は、描いた順です（`FocusHandle::tab_index` を付けなければ）。`deferred` で最後に描く要素は、Tab の順も最後になります。
- `invisible()`（`visibility: hidden`）の要素は、大きさは測られ、描かれず、Tab でも止まりません。描いたまま Tab の並びから外す方法（`inert`）はありません。
- `track_focus` を付けた要素は、マウスを押すとフォーカスを取ります。

## 部品ごとの型と、EasyUI との違い

各モジュールの doc の「EasyUI との違い」と同じ内容です。

### Breadcrumb（`breadcrumb`）

型: `Breadcrumb`・`BreadcrumbItem`・`BreadcrumbSeparator`

- リンク（`<a>` と `as`）の代わりに、押されたリンクの `href` を `Breadcrumb::on_navigate` に渡す。
- 項目の `icon`（ReactNode）は `IconName` で受ける。文字の色に合わせて塗るため（GPUI の svg は親の文字の色を使わない）。
- hover の背景が項目の間を動く `layoutId` は、項目の位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- 隠れた項目を開いたとき、後ろの項目が新しい位置へ動く `layout="position"` は無い（すぐ新しい位置に出る）。
- `aria-*` は無い。

### Animated Tabs（`animated-tabs`）

型: `AnimatedTabs`・`AnimatedTabsVariant`・`TabItem`

- 選んだタブの背景が動く `layoutId` は、タブの位置を毎フレーム測り、背景の位置と大きさを spring で動かす。別の Animated Tabs と背景を共有する `layoutId` の prop は無い。
- タブの `icon`（ReactNode）は `IconName` で受け、タブの文字の色で塗る。
- `backdrop-blur-xl` は無い。
- `aria-*` と `role` は無い。
- `className`・`tabsContainerClassName` は無い。

### Hamburger Menu（`hamburger-menu`）

型: `HamburgerMenu`

- 3 本の線は `canvas` に描く。div は回せない（`rotate`）ので、線を回した形の角の丸い帯として描く。真ん中の線の `scaleX` は、帯の長さを縮めて描く。
- `label`（`aria-label`）は無い。

### Pill Navigation（`pill-navigation`）

型: `PillNavigation`・`PillNavigationChange`・`PillNavigationItem`・`PillSubItem`

- 選んだ項目の背景が動く `layoutId` は、項目の位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- 押したときに縮む `whileTap`（`scale: 0.96`・`0.95`）と、下の段が出入りするときの `scale: 0.96` は無い（div は拡大・縮小できない）。下の段は opacity と上下の位置だけが動く。
- 全体の大きさが変わるときの `layout` の動きは無い（すぐ新しい大きさになる）。
- 上の段の `shadow-inner`（内側の影）と、下の段の `backdrop-blur-md` は無い。`prefers-reduced-motion` は見ない。
- `aria-*` と `role` は無い。
- 子の項目の `badge` は、EasyUI でも描かれないので持たない。

### SlidePagination（`slide-pagination`）

型: `SlidePagination`

- 今のページの背景が動く `layoutId` は、ボタンの位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- `aria-*` と `className` は無い。

### Floating Action Dock（`floating-action-dock`）

型: `FloatingActionDock`・`DockItem`

- 押したときに縮む `whileTap`（`scale: 0.88`）は、ボタンの場所の大きさを保ったまま、中のボタンとアイコンを縮めて描く。ボタンの中の吹き出しと点は縮まない。
- 項目の `icon`（ReactNode）は `IconName` で受け、hover で文字の色に合わせて塗り替える。
- `backdrop-blur-md` と `aria-label` は無い。項目の `badge` は EasyUI でも描かれないので持たない。

### Small Floating Dock（`small-floating-dock`）

型: `SmallFloatingDock`・`SmallFloatingDockItem`・`SmallFloatingDockPosition`・`SmallFloatingDockSize`・`SmallFloatingDockVariant`

- `fixed` の代わりに、親の中で `absolute` に置く。親（`relative` にする）を画面いっぱいにすると `fixed` と同じになる。
- div は拡大・縮小できない（`scale`）ので、全体の `scale`（0.92・0.95・1）は、余白・ボタン・アイコン・文字の大きさを掛けて描き、中心が動かないように位置をずらす。ボタンの `whileHover`（`scale: 1.12`）と `whileTap`（`scale: 0.95`）は、ボタンの場所の大きさを保ったまま、中のボタンを大きさを変えて描く。吹き出しの `scale` と数の札の `scale` も同じ。
- `hideOnScroll` は、ページのスクロールの代わりに、`SmallFloatingDock::hide_on_scroll` に渡したスクロールする要素のスクロール量を見る。
- 項目の `icon`（ReactNode）は `IconName` で受け、ボタンの文字の色で塗る。
- `backdrop-blur-xl` と `aria-*` は無い。

### Stepper（`stepper`）

型: `Stepper`・`Step`・`StepPanels`・`StepperOrientation`

- 今の段の輪が段の間を動く `layoutId` は、丸の位置を毎フレーム測り、輪の位置と大きさを spring で動かす。
- 段の間の線が伸びる `scaleX`・`scaleY` は、線の幅・高さの割合を動かす。
- 済んだ段の✓（svg の `pathLength`）は、`canvas` に 2 本の角の丸い帯として、伸ばしながら描く。
- 横の向きで今の段のほかの名前を隠す `hidden sm:flex` は、ウィンドウの幅が 640px 未満のときに隠す。
- `aria-*`・`sr-only` の文と `className` は無い。

### Scroll Progress Navigation（`scroll-progress-nav`）

型: `ScrollProgressNav`・`NavSectionItem`・`ScrollProgressNavMode`・`ScrollProgressNavPosition`

- ページ（`window`）のスクロールは無いので、スクロールする要素の `ScrollHandle` を必ず受ける（`containerRef`）。節は `#id` で探す代わりに、その要素の子を順に節とする（`sections` の i 番目が i 番目の子）。
- 節へ・先頭へのスクロールの `behavior: "smooth"` は、0.45 秒の ease-in-out で offset を動かす（ブラウザーの速さは決まっていない）。途中で利用者がスクロールすると止まる。
- `mode` の `fixed` は、親の中の `absolute` に置く（親を画面いっぱいにすると `fixed` と同じ）。`sticky` は、スクロールする要素の上から 12px の所で止まるように、毎フレーム位置をずらす（親の下端では止まらない）。後ろの要素より上に描くため（`z-20`）、ウィンドウの最後に、スクロールする要素の範囲で切り取って描く。そのため Tab で移る順も、ページのほかの要素の後になる。
- 上の縁の進み具合の線は、丸い角で切り取る代わりに、角の丸みにかかる左右を除いて描く。
- 大きさが変わるときの `layout` の動きと、`transition-all` は無い。`backdrop-blur-md` と `aria-*` は無い。
- 768px 未満で小さな表示に変わる `md:` は、ウィンドウの幅で分ける。

### Sticky Pages（`sticky-pages`）

型: `StickyPages`・`StickyPage`・`StickyPageItem`

- GPUI に `position: sticky` は無いので、ページの置き場所の位置を毎フレーム測り、スクロールする要素の上端から `top_offset + 番号 × stack_offset` の所で止まるように、ページを下へずらして描く。ページの列の下端を越えては動かない（sticky と同じ）。スクロールする要素は `ScrollHandle` で受ける。止まる位置は、その要素の枠線の外側から測る。
- `rounded`・`shadow`・`border` は、EasyUI では宣言だけで描かれない。ここでは説明どおりに描く: 上の角を `rounded-t-3xl` で丸め、Tailwind の `shadow-2xl` を上向きにした影を付け、上の縁に `white/10` の 1px の線を引く。
- `pageHeight` は CSS の文字列の代わりに px で受け、既定はウィンドウの高さ（`100vh`）。
- `tracking-widest`・`tracking-tight`（字の間隔）は無い。`className` は無い。

### Glass Navbar（`glass-navbar`）

型: `GlassNavbar`・`GlassNavbarVariant`・`NavItem`

- リンク（`<a href>`・`brandHref`・`target="_blank"`）の代わりに、押されたリンクの `href` を `GlassNavbar::on_navigate` に渡す。
- `sticky` は、`GlassNavbar::scroll` に渡したスクロールする要素の上端で止まるように、毎フレーム位置をずらす（親の下端では止まらない）。止まったヘッダーは、後ろの要素より上に描くため（`z-50`）、ウィンドウの最後に、スクロールする要素の範囲で切り取って描く。そのため Tab で移る順も、ページのほかの要素の後になる。スクロールする要素を渡さないときは動かない。
- hover と今の項目の背景が動く `layoutId` は、項目の位置を毎フレーム測り、背景の位置と大きさを spring で動かす。
- 項目の `icon`（ReactNode）は `IconName` で受け、項目の文字の色で塗る。
- 狭い画面のメニューの `height: auto` への動きは、中身の高さを測って高さを動かす。開いている間に背景のスクロールを止める（`body` の `overflow: hidden`）動きは無い。
- `md:`（768px）・`sm:`（640px）は、ウィンドウの幅で分ける。640px 以上 768px 未満でメニューを開いたときは、`cta` をメニューの中に出さない（GPUI では 1 つの要素を 2 か所に描けない）。
- `backdrop-blur-md`・`tracking-tight` と `aria-*`・`className` は無い。

### Sidebar（`sidebar`）

型: `Sidebar`・`SidebarSection`・`SidebarItem`・`SidebarChild`・`SidebarTrigger`

- 項目の `icon`（ReactNode）は `IconName` で受け、項目の文字の色で 18px に描く。
- `header`・`footer` は、畳まれているかを受け取って要素を返す関数で受ける（`useSidebar` の代わり）。EasyUI は、畳まれているとき `header` の 2 つ目からの子を CSS で隠すが、GPUI では子を選んで隠せないので、関数の側で出し分ける。
- `className` は `Styled` で受け、広い画面の `aside` に足す。
- `md:`（768px）は、ウィンドウの幅で分ける。
- 今の項目の背景・子の点（`layoutId`）と hover の背景は、項目の位置を毎フレーム測って動かす。hover の背景は、hover したときの位置ではなく、その項目の今の位置へ動く。
- 狭い画面の引き出しを左へドラッグして閉じる動き（framer-motion の `drag`）は、マウスの位置を追って写す（3px 動いてから追い、`dragElastic` 0.5 で半分だけ動き、離したときに 80px より左か 400px/s より速く左へ動いていれば閉じ、そうでなければ spring 200/40 で戻る）。開いている間に背景のスクロールを止める動き（`body` の `overflow: hidden`）と、`backdrop-blur-[2px]` は無い。引き出しはウィンドウの最後に描くので、Tab で引き出しの項目へ移る順も、ページのほかの要素の後になる（EasyUI は `aside` のすぐ後）。
- ⌘B / Ctrl+B と Esc は、フォーカスの場所によらず受け取る（GPUI の `observe_keystrokes`）。
- `tabular-nums`・`aria-*` は無い。

### Gooey Menu（`gooey-menu`）

型: `GooeyMenu`・`GooeyMenuAlign`・`GooeyOptionColor`

- trigger の pill と落ちる panel を、SVG のフィルター（`feGaussianBlur` と `feColorMatrix` で、近い 2 つの形を液体のようにつなぐ）で描く代わりに、canvas に角の丸い 2 つの四角を描き、2 つの間が 0.95σ（σ はフィルターの `stdDeviation`）より狭い間は、間をくびれた形でつなぐ。くびれは間が広がるほど細くなる。フィルターで形の縁が少し内側に寄り、角が丸まる見た目は無い。
- panel の `scaleX`・`scaleY` は、大きさを掛けた四角として描く（CSS と同じく、角の丸みにも掛ける）。
- `trigger`（ReactNode）を渡したときの `triggerClassName`・`triggerStyle` は、渡す要素の側で大きさと余白を決める。pill の角の丸み（EasyUI は trigger の `border-radius` を測る）は `GooeyMenu::trigger_radius` で渡す。trigger の大きさを測るまでの最初のフレームは、pill と panel を描かない。
- `optionClassName` は、項目ごとの文字の色と hover の色を返す `GooeyMenu::option_color` で受ける。
- 外を押すと閉じる動きは、ウィンドウのマウスを押す出来事で受ける。
- `tracking-[0.1px]`・`useReducedMotion`・`aria-*` と、`className`・`style`・`triggerLabel` は無い。

### Morphing Mega Menu（`morphing-mega-menu`）

型: `MorphingMegaMenu`・`MegaMenuItem`・`MenuLink`・`MenuIcon`

- panel が閉じるときの `scale` 0.97（開くときは 0.97 から 1）は無く、opacity だけで出入りする。trigger を押したときの `active:scale-[0.97]` も無い。
- 中身が入れ替わるときの `filter: blur(2px)` は無い（opacity と x だけ）。
- 45° 回した四角の矢印は、canvas にひし形として描く（上の 2 辺に線を引き、上の角を丸める）。
- panel と矢印は、後ろの要素より上に描くため（`z-50`・`z-20`）、ウィンドウの最後に描く。
- 選んでいない中身は、選んでいる中身の後ろに描き、マウスの出来事を受けない。閉じきった panel は大きさを 0 にして、マウスの出来事を受けない（閉じる途中の 0.12 秒は受ける）。
- リンク（`href`）の代わりに、中身の無い項目を押すと `MorphingMegaMenu::on_navigate` にその `href` を渡す。`MenuLink` は `MenuLink::on_click` で受ける。
- `MenuLink` のアイコン（EasyUI の部品の中の SVG の path）は、同じ path の SVG を画像として描く。
- panel をウィンドウの最後に描くので、Tab で panel のリンクへ移る順も、ページのほかの要素の後になる（EasyUI は trigger の並びのすぐ後）。
- 選んでいない中身と閉じた panel の中身（`inert`）は、消えきるまでの 0.18 秒（閉じるときは 0.12 秒）は Tab で止まる。消えきった後は描かず、Tab で止まらない。
- メニューの中の、フォーカスを取らない所を押しても閉じない（EasyUI はフォーカスが body へ移って閉じる）。
- `sm:`（640px）は、ウィンドウの幅で分ける。`className` と `useReducedMotion`・`aria-*` は無い。

### Dynamic Island（`dynamic-island`）

型: `DynamicIsland`・`DynamicIslandState`・`DynamicIslandSocialItem`・`DynamicIslandSocialPlatform`・`DynamicIslandMetadataItem`

- 島の `layout` の動き（framer-motion は大きさを `scale` で動かすので、中身も伸び縮みする）は、島の幅と高さそのものを spring で動かす（中身は伸び縮みしない）。中身は島の中央に置き、島の外は切り取る。
- 中身の出入りの `scale`（0.95・0.98）は無く、opacity だけで出入りする。出ていく中身（`mode="popLayout"`）は、島の中央に重ねて置く。ボタンの `active:scale-95` も無い。
- avatar の `layoutId` は、中身の中の avatar の場所を毎フレーム測り、島の上に描いた avatar をそこへ spring で動かす。中の人のアイコンは、avatar の大きさの半分で描く（framer-motion では avatar と一緒に伸び縮みする）。
- `avatar` の画像は GPUI の `ImageSource` で受ける。`children`・`profileContent`・`shareContent`（ReactNode）は要素で受ける。
- リンク（`<a href>`）の代わりに、押されたリンクの `href` を `DynamicIsland::on_navigate` に渡す。`socials` のオブジェクトの形は無く、`DynamicIslandSocialItem` の並びで受ける。
- GitHub・X・LinkedIn・Instagram のアイコン（部品の中の SVG）は、同じ SVG を画像として描き、hover の色は 2 つの色の画像を重ねて移す。
- `title` の tooltip、`backdrop-blur-md`・`tracking-tight`・`aria-*`、`useReducedMotion`、`className`・`idPrefix` は無い。`sm:`（640px）は、ウィンドウの幅で分ける。

### Product Tour（`product-tour`）

型: `ProductTour`・`TourStep`・`TourTarget`・`TourPlacement`・`TourCloseReason`

- step の `target`（CSS の selector か要素を返す関数）の代わりに、対象の要素の子に `TourTarget` を置き、その名前を `TourStep::target` に渡す。`TourTarget` は、置かれた要素の位置を毎フレーム記録する。対象の角の丸み（EasyUI は `border-top-left-radius` を読む）は `TourTarget::radius` で渡す。
- 対象が見えないときに見える所までスクロールする動き（`scrollIntoView`、step の `scroll`）と、対象が現れるまで待つ動きは無い。まだ描かれていない対象の step は、対象の無い step と同じく画面の中央に出す。
- 暗い幕と穴（SVG の `mask`）は、canvas に、画面の四角と穴の角の丸い四角を 1 つの形（even-odd）として塗る。
- 幕はページを覆ってマウスとスクロールを受け取らせない（EasyUI は `wheel`・`touchmove` を止める）。
- カードの `scale` 0.96 と、中身の入れ替わりの `filter: blur(3px)` は無い。ボタンの `active:scale-[0.97]` も無い。
- `env(safe-area-inset-bottom)`・`useReducedMotion`・`tabular-nums`・`aria-*` は無い。
- `sm:`・`max-sm:`（640px）は、ウィンドウの幅で分ける。
