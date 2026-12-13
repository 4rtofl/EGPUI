# 群 forms-2 の報告

forms-2 群の 5 部品（Login・Sign Up・Activity Feed・Animated File Upload・Money Card）を、EasyUI の値（props と既定値・variant・状態・色・余白・角丸・影・アニメーション）を写して作りました。部品ごとに gallery のページを、EasyUI の docs の見本（`docs/detail/demos/items/<slug>.demo.tsx`）と同じ中身で作りました。Money Card のページには、見本の下に、`MoneyCard.tsx` の終わりにある配線の例（`MoneyCardDemo`）も置いています。

2 回目に、5 部品のキー操作とフォーカスの枠を EasyUI に合わせました。ブラウザで Tab が止まる要素（`disabled` でない `<button>`・`href` のある `<a>`・`<input>`・`tabIndex={0}` の要素）を、元の並びのまま Tab で止まるようにし、キーでフォーカスしたときに、元の class（`focus-visible:ring-*`・`focus-ring`・`outline-none`）と `index.css` の `:focus-visible` の規則のとおりの枠を描きます。あわせて、共通の部分に入った `Button` の `font_weight`・`Tween::ease_in_out`・`motion::mix_css` に置き換え、同じ値の `.line_height()` を消しました。

3 回目に、5 部品を easyui.site の見本と並べて写し、位置・大きさ・色・字を数で比べて、違う所を直しました（「見本との見た目の比較」の節）。

統合する側に頼みたいことは 10 です（次の節）。共通の部分（`focus`・`motion`・`icon`・`icon_names`・`theme`・`tailwind`・`assets`・`button`・`lib.rs`・gallery の `main.rs` と `pages/mod.rs`）と、ほかの群のモジュール（`overlay.rs`・`vector.rs` など）は変えていません。

## 統合する側に頼みたいこと

### 1. `overlay::trap_tab` で移したフォーカスにも枠を出す

`overlay::trap_tab` は `window.focus_next`・`focus_prev` でフォーカスを移すので、`focus::is_focus_visible` が真になりません。ブラウザでは、Tab で移ったフォーカスには `:focus-visible` の枠が出ます。今は Money Card のシート（`src/money_card/sheet.rs`）が、`trap_tab` を呼んだあとに、フォーカスのある handle に `focus::focus_from_key` を呼んでいます。`trap_tab` の中で `focus_from_key` を呼ぶようにしたら、`sheet.rs` のその 3 行を消せます。

### 2. `TextInput` の Tab で移したフォーカスにも枠を出す

`TextInput` は、Tab を押すと `window.focus_next`・`focus_prev` を自分で呼び、親へ渡しません。そのため、入力欄の次の要素（Login の「Forgot password?」、Activity Feed のライブのボタンなど）に Tab で移っても、`focus::is_focus_visible` が真にならず、枠が出ません（gallery に Tab を送って確かめました）。この群では、5 つの入力欄に `tab_navigation(false)` を付けて、Tab を一番外の `focus::tab`（Money Card のメモ欄はシートの `trap_tab`）に任せています。`TextInput` の中で `focus_from_key` を呼ぶか `focus::tab` に任せるようにしたら、`tab_navigation(false)` を外せます。ほかの群の入力欄も同じです。

### 3. 要素ごとの Tab の handle を作る関数を `focus` に置く

`<button>` や `<a href>` を `div` で描くとき、部品の id から key を作って `window.use_keyed_state` に `cx.focus_handle().tab_stop(true)` を持たせる処理を、この群では `auth_card::tab_stop` に 1 つにまとめ、5 部品から呼んでいます（新しいモジュールを足すには `lib.rs` を変える必要があるので、`auth_card.rs` に置きました）。`Button` と、ほかの群の `package_box.rs` なども同じ処理を自分で書いています。`focus` に同じ関数を置いたら、`auth_card::tab_stop` を消してそれを呼ぶようにできます。

### 4. Tailwind の `ease-out` と `animate-pulse` の easing を `motion` に足す

`motion` には Tailwind の `ease-in-out`（`Easing::TAILWIND`、`cubic-bezier(0.4, 0, 0.2, 1)`）はありますが、次の 2 つが無いので、この群が値を書いています。

- `ease-out`（`cubic-bezier(0, 0, 0.2, 1)`）: `src/money_card/mod.rs` の `CSS_EASE_OUT`
- `animate-pulse`（`cubic-bezier(0.4, 0, 0.6, 1)`）: `src/activity_feed.rs` と `src/animated_file_upload.rs`

### 5. 同じ計算をしているほかの群の関数をまとめる

この群は、次の関数を使うのをやめて、共通の部分の関数に置き換えました。ほかの群がまだ使っているので、関数は残っています。

- `overlay::tween(d)` は `Tween::ease_in_out(d)` と同じです
- `vector::mix_srgb`・`chart::mix_srgb`・`card_canvas::mix_srgb` は、CSS の色の混ぜ方で、`motion::mix_css` と同じ計算です

### 6. `Dialog` に、閉じるときの動きと、画面の下に出す置き方を足す（要るなら）

Money Card のシートは、狭い画面（640px 未満）では画面の下から出て、上の取っ手を下へ引くと閉じます。広い画面では中央に出ます。どちらも閉じるときに動きます。群 overlays の `Dialog` には閉じるときの動きと下に出す置き方が無いので、シートは `overlay.rs` の関数（`overlay`・`modal_focus`・`trap_tab`）で組みました（`src/money_card/sheet.rs`）。`Dialog` にこれらが入ったら、`sheet.rs` を `Dialog` の上に作り直せます。

### 7. 数・通貨・日付の書き方（`Intl`）と、ローカルの時刻を共通にするか決める

Money Card は `Intl.NumberFormat` と `Intl.DateTimeFormat` で金額と日付を書きます。crate にも GPUI にも代わりが無いので、`src/money_card/format.rs` に自分で書きました。

- 数の区切り・小数点・通貨の記号: 英語・日本語・中国語・韓国語・ドイツ語・フランス語・スペイン語と、同じ区切り方の言語（インドの 3・2 桁の区切りを含む）を表にし、ほかは American English の書き方にしました
- ローカルの時刻: 64 bit の Unix で C の `localtime_r` を呼んで読みます（`unsafe extern "C"`。この crate で初めての `unsafe` です）。ほかの環境では UTC で書きます

ほかの部品も日付や金額を書くなら、`chrono` や `icu` のような crate を足すか、この表を共通の部分に移すかを、統合する側で決めてください。

### 8. 自前の SVG を `Assets` から読めるようにする（要るなら）

`Assets` は Lucide のアイコンしか出さないので、EasyUI がその場に書いている SVG（Login と Sign Up の GitHub と Google のロゴ、Money Card の矢印・閉じる・削除・コピー・六角形・Dribbble の玉・チェック）は、`vector.rs` で path を解いて `canvas` に描いています。`Assets` が自前の SVG のファイルを出せるなら、`svg().path(…)` で描けて、描く処理を消せます。

### 9. 字の間（`tracking-*`）を描く関数を共通の部分に置く

GPUI には letter spacing が無いので、Money Card の残高・「YOUR BALANCE」・金額は、`src/money_card/mod.rs` の `tracked` で描いています。`window.text_system().shape_line` で文字列を 1 行に組み、字ごとの位置から字の幅を読んで、字ごとの要素を「字の幅 + 字の間」の幅に並べます（1 字ずつの要素に余白を足すだけでは、GPUI が文字の幅を測るときに切り上げる分が字の数だけたまり、「YOUR BALANCE」が見本より 5.4px 広くなりました）。折り返す文には使えません。ほかの群にも `tracking-*` の大きい数字や見出しがあるなら、`tailwind` か `theme` に移すと使えます。

### 10. 位置を決めていない absolute の子が padding の内側に置かれることを「分かっている GPUI の動き」に足す

`.absolute()` に `top`・`left`・`inset` のどれも付けない子は、CSS と違い、親の padding の内側（中身の始まり）に置かれます。Money Card の残高の欄の地（`canvas` を `.absolute().size_full()` で置いていました）が、padding の分（右へ 24px、下へ 22px）ずれてカードからはみ出していたので、`inset_0()` に直しました。地や枠を `absolute` で重ねるときは `inset_0()` を付けるよう、`AGENTS.md` に書くとほかの群も避けられます。

## 群の中で共通にした部分

どちらも `lib.rs` に `mod`（crate の外には出さない）で足しました。

- `src/auth_card.rs`: Login と Sign Up に共通の部分。EasyUI の `Login.tsx` と `SignUp.tsx` が同じものを繰り返し書いているところを、1 か所にしました。カードと上の光、見出し、エラーの帯、ソーシャルのボタンとその下の区切り、送信のボタン、下のリンク、入力を確かめる処理（メールの形・空か・文字数）です。`SocialProvider` はここで定義し、`login` から公開しています。5 部品が使う `tab_stop`（要素ごとの Tab の handle を作る関数）もここに置いています
- `src/layout_motion.rs`: framer-motion の `layout` の代わり。リストが変わって行の置き場所が変わったとき、元の場所から新しい場所へ spring で動かします。Activity Feed の行と Animated File Upload のファイルが使います。リストが変わったときだけ動かすために、呼ぶ側が変わるたびに増やす数（`generation`）を渡します

## 決めたこと

`AGENTS.md` から決まらなかったところは、次のように決めました。

- **Money Card をフォルダーにした**: 1 ファイルでは 3,000 行を超えるので、`AGENTS.md` のとおり `src/money_card/mod.rs` と下のファイル（`art.rs` 絵、`format.rs` 数と日付、`sheet.rs` シートの枠、`transfer.rs` シートの中身）に分けました
- **Money Card のシートを群 overlays の `Sheet` で作らなかった**: `Sheet` は EasyUI の Sheet 部品を写したもので、Money Card の `Sheet`（下からの取っ手・中央の 420px の箱・決まった spring）とは見た目も動きも違うからです
- **ファイルを選ぶ画面の `accept`**: システムのファイル選択（`prompt_for_paths`）には種類を絞る設定が無いので、選ばれたあとで `accept` に合わないファイルを外しています。落としたファイルは、ブラウザと同じく確かめません
- **`outline-none` のボタンにも `:focus-visible` の枠を描いた**: `index.css` の `:where(a, button, input, textarea, select, [tabindex]):focus-visible`（2px の `--indicator-active`、外へ 2px）は `@layer utilities` の中にあり、同じ層の `outline-none` より後に書かれているので、`outline-none` のボタンでも枠が出ます（easyui.site の Money Card で、`outline-none` のボタンすべてに 2px の青い枠が出ることを確かめました）。`focus-visible:outline-none` の要素（Activity Feed の検索欄）と、`.focus-ring` の要素（層の外の規則が勝ち、1px の `--accent-ring` を外へ 1px）は、その class のとおりに描きます
- **Money Card の `focus-visible:ring-*` を、inline の `boxShadow` のあるボタンには描かなかった**: 連絡先・Settings・Activity・Receive・Send は、`style` の `boxShadow` が Tailwind の ring の影を上書きするので、easyui.site でも ring は出ず、`:focus-visible` の枠だけが出ます。EGPUI でも枠だけを描きます
- **Money Card のシートの枠**: シートの箱（`tabIndex={-1}`）は Tab では止まりませんが、開くとフォーカスを受けます。easyui.site では、キーで開いたときだけ箱に `:focus-visible` の枠が出るので、`show` を呼んだときのフォーカスがキーによるものなら、開いたあとに `focus::focus_from_key` で箱にフォーカスを移し、箱の外に枠を描きます（箱は中身を切り取るので、外の要素に描いています）
- **Money Card の金額を打つキー**: EasyUI の `onKeyDown` は送金の画面の `div` に付いているので、数字・`.`・`,`・Backspace は、フォーカスがその中のボタンかメモ欄にあるときだけ金額を打ちます。シートの箱や閉じるボタンにフォーカスがあるときは打ちません。EGPUI でも、キーの処理をシートの箱から送金の画面の要素へ移しました。Enter は、ボタンではそのボタンを押し（GPUI がキーを離したときに押します）、メモ欄では送信します
- **`scale` の代わり**: 大きさの変わる動きは、地・枠・影を描く層（`pressable::scaled`）に掛けました。Money Card のボタンと連絡先は、文字とアイコンも小さくなって見える部品なので、文字の大きさとアイコンにも掛けています。Money Card のシートと info の吹き出しの `scale` は、付けずに、透明度と位置だけを動かしています
- **確かめ方（2 回目）**: この Mac では画面を撮れないので、Tab の並びと枠は、元のソースの要素の並びと class を 1 つずつ照らし合わせ、easyui.site の Money Card で、Tab でフォーカスしたときに出る枠を Chrome で読み取って決めました。そのうえで、gallery の 5 部品のページに、Tab・Shift+Tab・数字・Escape を順に送る処理と、フォーカスのある要素と枠を出すかどうかを書き出すログを一時的に足して動かし、並びと枠を確かめてから元に戻しました。Money Card のシートは、キーで開いたときと同じ状態から開く関数を一時的に足して開きました（GPUI の key up は crate の外から送れないので、Enter で押す動きは送っていません）
- **確かめ方**: クリックやキーが要る動き（シートを開いて送る・頼む、取引が増える、ファイルを足して消す、ライブの流れ）は、一時的に最初からその操作をするように変えて 5〜10 秒動かし、元に戻してから commit しました。Activity Feed のコピーを確かめたとき、この Mac のクリップボードに `x` を 1 回書き込みました

## 見本との見た目の比較

### 比べ方

- gallery は `EGPUI_SHOT` で窓の画像を書き出し、画像の画素の色が変わる所を読んで、要素の端の位置を 0.5px の単位で測りました。easyui.site は Claude in Chrome で開き、見本の要素の `getBoundingClientRect()` と `getComputedStyle()` を読みました。カードの左上からの位置で並べて比べています
- 暗い色と明るい色の両方を写しました。5 部品の見本は、どれも一番外に `dark` の class が無く、サイトの色に従います。サイトの色はほかのセッションも切り替えるので、比べるたびに自分の tab の `html` の class を付け替えてから読みました
- 状態は、見本ではボタンを押す・ファイルを `DragEvent` で落とす・入力欄に字を入れるなどして出し、gallery では最初からその状態にする変更を一時的に入れて写し、commit の前に戻しました（Login の入力の誤り、Sign Up のパスワードの強さ、Activity Feed の開いた行と Live Stream、Animated File Upload のファイルの一覧と重ねたとき、Money Card の Send・Receive・Activity・Settings のシートと「i」の吹き出し）
- 動きは、終わったときの形を写して比べ、時間と曲線は、ソースの `transition`（`springSnappy`・`springGentle`・`duration`・`bounce`・`ease`・`delay`）とコードの値を 1 つずつ突き合わせました。すべて同じ値でした。動きの途中の形は、見本と gallery で始まる時刻をそろえて写す方法が無いので、比べていません

### Login（`login`）

- 同じだったこと: カードの大きさ（448px 幅）、見出し・ソーシャルのボタン・区切り・入力欄・チェックボックスの位置（0.5px 以内）、暗い色と明るい色の地・枠・字の色、入力の誤りを出したときの欄の枠の色（`rose-500/50`）・文の位置・カードの高さ（630.5px、見本 630.25px）
- 直したこと:
  - Sign In のボタンに `mt-2` を足しました。抜けていたので、ボタンから下が見本より 8px 上にありました
  - 下の「Don't have an account? Sign up」の行を、見本と同じく 24px の行の高さにし、ボタンを行の上から 5.5px に置きました（見本ではボタンが 16px の字の行の中に inline で入っています）。カードの高さが見本と同じ 581.5px になりました
  - 上の光り（`blur-2xl`）のぼけ方を、`theme::gaussian_shadow` で 40px の標準偏差にしました
- 残る違い: 字の間（`tracking-tight`・`tracking-widest`・ページの `letter-spacing: -0.011em`）は GPUI に無いので付けていません

### Sign Up（`sign-up`）

- 同じだったこと: 4 つの入力欄・規約の行・ボタン・下の区切りの位置（0.5px 以内）、カードの高さ（731px、見本 730.8px）、明るい色の地（`#ffffff`）・枠（`#e4e4e7`）・入力欄の地（`#f1f1f2`）、パスワードの強さの帯の位置（上から 467px）と幅（92.5px）と色
- 直したこと: Create Account のボタンに `mt-3` を足しました。下の行と上の光りは Login と同じ関数なので、同じく直りました
- 残る違い: Login と同じく字の間です

### Activity Feed（`activity-feed`）

- 同じだったこと: 検索欄（224×30px）・絞り込みのボタン（26px の高さ）・行（85.5px の高さ、10px の間）・行のアイコンの箱・右の trace のボタンの位置、カードの高さ（431.5px）、行を開いたときの中の位置と高さ（316.5px、見本 316.4px）、Live Stream を押したときの色。明るい色では、見本と同じく行の題と「All」が `text-white` のまま白く出ます（EasyUI の class のとおりです）
- 直したこと: 枠のある Live Stream・絞り込み・trace のボタンの `:focus-visible` の枠を、`focus::outline_with_border` で枠の外から 2px 離して描くようにしました（今までは枠の幅 1px だけ内側に描いていました）
- 残る違い:
  - easyui.site では、行を開いて一覧が scroll するとき、6px の scrollbar が出て行が 6px 狭くなります。GPUI には scrollbar が無いので、行の幅は変わりません
  - ページの `letter-spacing: -0.011em` が無いので、絞り込みのボタンが 1〜2px 広くなります

### Animated File Upload（`animated-file-upload`）

- 同じだったこと: 落とす欄の大きさ（512×180px）・地（`#0e0e0e`）・点線の枠（`#1f1f1f`）、アイコンの箱の位置（上から 44px）、ファイルの行の高さ（読み込み中 65px、終わったとき 66.5px）・8px の間・下の進み具合の帯（2px）、明るい色の行の地（`emerald-500/5` を Preview の欄の地に重ねた `#e5eeec`）
- 直したこと:
  - 「Drop files here」と下の文が、欄の中央より右にずれていました。文を入れた要素の幅が中身から決まり、taffy が最初に測った狭い幅で中央に置いていたので、その要素を `w_full` にしました
  - ファイルを重ねたときの `scale: 1.01` が、地だけに掛かっていました。見本では欄全体（アイコンの箱と文も）が大きくなるので、アイコンの箱と文の大きさにも掛けました。アイコンの箱の位置が見本と同じ 39px になりました
  - 「Clear Completed」が「CLEAR COMPLETED」と大文字で出ていました。見出しの `uppercase` は Tailwind の preflight（`button { text-transform: none }`）でボタンには掛からないので、元の字のままにしました
- 残る違い: 一覧の見出しの `tracking-wider` は付けていません

### Money Card（`money-card`）

- 同じだったこと: カードの大きさ（480×515px、見本 480×514.9px）、残高の欄の位置（左上から 14.4px）と地の明るい所（左から 36%）、連絡先・最後の取引・下のボタンの並び、シートの大きさと位置（Send 420×698px、Activity 298px の高さと行の線の位置、Receive の入力欄とキーの行の位置）、「i」の吹き出しの大きさと位置（210px 幅、上から 80.5px）、transition の値。カードは明るい色でも中の色が変わらず（色をすべて `neutral-*` で決めているため）、gallery も同じです
- 直したこと:
  - 残高の欄の地（放射状のグラデーション）が、右へ 24px、下へ 22px ずれてカードからはみ出していました。地の `canvas` に位置を付けていなかったためで、`inset_0()` に直しました（頼みたいことの 10）
  - 残高（`tracking-[-0.035em]`）・「YOUR BALANCE」（`tracking-[0.05em]`）・最後の取引の金額（`tracking-[-0.02em]`）・シートで打つ金額（`tracking-[-0.03em]`）の字の間を、字ごとの位置で描くようにしました（頼みたいことの 9）。残高の字の範囲が見本と 1〜2px 以内になり、「YOUR BALANCE」の札が 141px 幅（見本 140.6px）になりました
  - Send のボタンの光り（`blur-[9px]`）のぼけ方を、`theme::gaussian_shadow` で 9px の標準偏差にしました
- 残る違い:
  - ページの `letter-spacing: -0.011em` が無いので、「i」の吹き出しの文が見本より 1 語早く折り返します（見本は「…moment a payment」、gallery は「…moment a」）。行の数は同じ 3 行です
  - Receive のシートは、高さの上限（窓の高さの 88%）で切れて下の「pay.example/ana」が scroll の先にあります。見本の窓（812px）では字の上が見え、gallery の窓（800px）では見えません。どちらも scroll すると出ます。easyui.site の scrollbar は GPUI には無いので描きません
  - 見本の Receive のシートは scrollbar の分だけ中身が 6px 狭くなります

## 部品ごと

### Login（`login`）

- モジュール: `src/login.rs`（共通の部分は `src/auth_card.rs`）、gallery: `examples/gallery/pages/login.rs`（`-- login`）
- 型: `Login`・`LoginFormData`・`SocialProvider`

EasyUI との違い:

- `logo` は要素を作る関数で受けます（`Login::logo`）。`logo={null}` は `Login::without_logo` です
- カードの上の光（グラデーションの `blur-2xl`）は、ぼかした白い箱を 3 つ重ねて描いています。GPUI は要素をぼかせません
- ソーシャルのボタンのロゴは、SVG の path から描いています（`Assets` が Lucide のアイコンしか出さないため）
- 見出しの `tracking-tight`・区切りの `tracking-widest`・ページの `letter-spacing: -0.011em`（字の間隔）は、GPUI に無いので付けていません
- 入力欄で Enter を押すと送信します。読み込み中は何もしません（ブラウザで送信のボタンが `disabled` のときと同じです）
- `className` はありません

### Sign Up（`sign-up`）

- モジュール: `src/sign_up.rs`（共通の部分は `src/auth_card.rs`）、gallery: `examples/gallery/pages/sign_up.rs`（`-- sign-up`）
- 型: `SignUp`・`SignUpFormData`

EasyUI との違い:

- `logo` と `termsText` は要素を作る関数で受けます（`SignUp::logo`・`SignUp::terms_text`）。`logo={null}` は `SignUp::without_logo` です
- 既定の規約の文の 2 つのリンクは、押しても Enter を押しても何もしません（EasyUI はページの `#terms` と `#privacy` へ移ります。GPUI には移る先のページがありません）。label の中のリンクと同じく、押してもチェックは切り替わりません。下線は文字のすぐ下に引いています（GPUI に `underline-offset` が無いため）
- カードの上の光・ソーシャルのボタンのロゴ・字の間隔・Enter・`className` は、Login と同じです

### Activity Feed（`activity-feed`）

- モジュール: `src/activity_feed.rs`（行の動きは `src/layout_motion.rs`）、gallery: `examples/gallery/pages/activity_feed.rs`（`-- activity-feed`）
- 型: `ActivityFeed`・`ActivityEvent`・`ActivityEventType`・`ActivityEventStatus`・`ActivityActor`・`PayloadValue`

EasyUI との違い:

- `payload`（`Record<string, any>`）は、key と `PayloadValue` の組の並びで受けます。中身の表示は `JSON.stringify(payload, null, 2)` と同じ形で書きます
- `events` は、最初は `ActivityFeed::events`、あとからは `ActivityFeed::set_events` で渡します（EasyUI で新しい `events` を state に写す effect の代わり）
- 行が出るときの `scale`（0.98 から 1）と消えるときの `scale`（0.95）は付けていません。出るときは透明度と 8px 下からの位置、消えるときは透明度だけを動かします
- ほかの行が新しい場所へ動く動き（framer-motion の `layout`、`springSnappy`）は、位置だけを動かしています
- 一覧に scrollbar を描きません（GPUI に無いため）。easyui.site では、一覧が scroll するとき 6px の scrollbar の分だけ行が狭くなります
- ページの `letter-spacing: -0.011em` は付けていないので、絞り込みのボタンが 1〜2px 広くなります
- `className` と `<div>` のほかの属性（`...props`・`role="region"`・`aria-label`）はありません

### Animated File Upload（`animated-file-upload`）

- モジュール: `src/animated_file_upload.rs`（ファイルの行の動きは `src/layout_motion.rs`）、gallery: `examples/gallery/pages/animated_file_upload.rs`（`-- animated-file-upload`）
- 型: `AnimatedFileUpload`・`UploadFileItem`・`FileUploadStatus`・`FileUploadVariant`・`UploadProgress`

EasyUI との違い:

- `<input type="file">` は、システムのファイル選択（`App::prompt_for_paths`）です。`accept` を渡せないので、選ばれたあとで合わないファイルを外します。ファイルはその path で持ち（`rawFile` の代わりに `UploadFileItem::path`）、大きさはディスクから読み、種類（`File.type`）は拡張子から決めます（ブラウザと同じく `.ts` は `video/mp2t`）
- `onFilesSelected` は path の並びを受け取ります。`uploadHandler` は `Task` を返し、その error を文言にします（`err.message`。空なら `'Upload failed'`）。進み具合は `UploadProgress` で知らせます
- 落とす場所の `scale`（ファイルが上にある間 1.01）は地と枠と、アイコンの箱と文の大きさに、アイコンの箱の `scale`（1.08）は地・枠・アイコンに掛けています。ファイルの行が出るときの `scale`（0.98）と消えるときの `scale`（0.95）は付けず、透明度と位置だけを動かします
- ファイルの行が新しい場所へ動く動き（framer-motion の `layout`、`springGentle`）は、位置だけを動かしています
- ファイルの一覧の `tracking-wider`（字の間隔）は付けていません
- 1 TB 以上の大きさは GB で書きます（EasyUI は単位が `undefined` になります）
- `className` はありません

### Money Card（`money-card`）

- モジュール: `src/money_card/mod.rs` と下の `art.rs`・`format.rs`・`sheet.rs`・`transfer.rs`、gallery: `examples/gallery/pages/money_card.rs`（`-- money-card`）
- 型: `MoneyCard`・`MoneyCardUser`・`Contact`・`Transaction`・`TransferRequest`・`Avatar`・`BuildAvatar`。既定の値は `default_user`・`default_contacts`・`default_transactions` で取れます

EasyUI との違い:

- `avatar` と `icon`（`ReactNode`）は `Avatar` で受けます。文字（絵文字か画像の URL）・Lucide のアイコン・Dribbble の玉（`BallIcon`）・要素を作る関数のどれかです。取引の `date` は `SystemTime` です
- `onSend` と `onRequest` は `Task` を返し、その error を文言にします（`e.message`。空なら `"Something went wrong. Please try again."`）。親は、その中で `set_balance`・`set_transactions` を呼んで残高と取引を変えます
- 数・通貨の記号・日付は、`format.rs` の表にある言語は `Intl` と同じ形で、ほかは American English の形で書きます。時刻は、64 bit の Unix ではシステムのタイムゾーン（`localtime_r`）、ほかでは UTC です
- カードの `cqw`（幅の 100 分の 1）で決まる大きさは、前のフレームで測った幅から計算します。easyui.site と同じ 480px の幅なら、easyui.site と同じ値です
- 押したときの `scale`（ボタン・連絡先・閉じるボタン）は、地と文字とアイコンに中心を保って掛けています。シートが開くときの `scale`（0.96）、info の吹き出しの `scale`（0.95）は付けず、透明度と位置だけを動かします。完了の画面の丸の `scale`（0.6 から 1）は、地とチェックに掛けています
- 残高の板の放射状のグラデーション（`radial-gradient`）は、`vector::fill_radial` で輪を重ねて描いています
- ぼかし（シートの背景の `backdrop-blur-[2px]`、最後の取引が入れ替わるときの `blur(3px)`）は付けていません。Send のボタンの光（`blur-[9px]`）は、ぼかした影で描いています。`inset` の影は、内側の枠で描いています
- 字の間隔（`tracking-*`）は、残高・「YOUR BALANCE」・最後の取引の金額・シートで打つ金額だけ、字ごとの位置で描いています。ほか（ページの `letter-spacing: -0.011em` も）は付けていないので、「i」の吹き出しの文は見本より 1 語早く折り返します。金額は等幅の数字（`tnum`）で書きます
- 狭い画面のシートは、上をマウスで下へ引いて閉じます（GPUI にタッチはありません）。シートの下のページのスクロールは止めません（GPUI にページのスクロールが無いため）
- `className` と `style` はありません。`useReducedMotion` は読まず、いつも動きます
