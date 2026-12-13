# 群 forms-2 の報告

forms-2 群の 5 部品（Login・Sign Up・Activity Feed・Animated File Upload・Money Card）を、EasyUI の値（props と既定値・variant・状態・色・余白・角丸・影・アニメーション）を写して作りました。部品ごとに gallery のページを、EasyUI の docs の見本（`docs/detail/demos/items/<slug>.demo.tsx`）と同じ中身で作りました。Money Card のページには、見本の下に、`MoneyCard.tsx` の終わりにある配線の例（`MoneyCardDemo`）も置いています。

統合する側に頼みたいことは 4 つです（次の節）。共通の部分（`motion`・`icon`・`icon_names`・`theme`・`tailwind`・`assets`・`button`・gallery の `main.rs`）は変えていません。`src/lib.rs` と `examples/gallery/pages/mod.rs` には自分の行を足しただけです。

## 統合する側に頼みたいこと

### 1. `Button` に、読み込み中の表示と、押している間に縮む動きを足す

Login と Sign Up の送信ボタンは、EasyUI の `Button` の `isLoading` と `loadingText` を使っています。EGPUI の `Button` には無いので、`src/auth_card.rs` の `submit_button` で、回る `LoaderCircle` を `left_icon` に、`loadingText` を `label` に入れて、`disabled` にしています。`Button` に足したら、`submit_button` をそれに置き換えてください。

ほかに `Button` に無いもので、この群が要ったのは次の 3 つです。今は付けていません。

- 押している間に縮む動き（EasyUI の `Button` の `whileTap` の `scale: 0.97`）
- ラベルの太さの指定（ソーシャルのボタンの `font-normal`。今はラベルを `left_icon` の中に自分で描いて太さを変えています）
- Tab でのフォーカスと、フォーカスの輪（`focus-ring`）

### 2. `Dialog` に、閉じるときの動きと、画面の下に出す置き方を足す（要るなら）

Money Card のシートは、狭い画面（640px 未満）では画面の下から出て、上の取っ手を下へ引くと閉じます。広い画面では中央に出ます。どちらも閉じるときに動きます。群 overlays の `Dialog` には閉じるときの動きと下に出す置き方が無いので、シートは `overlay.rs` の関数（`overlay`・`modal_focus`・`trap_tab`）で組みました（`src/money_card/sheet.rs`）。`Dialog` にこれらが入ったら、`sheet.rs` を `Dialog` の上に作り直せます。

### 3. 数・通貨・日付の書き方（`Intl`）と、ローカルの時刻を共通にするか決める

Money Card は `Intl.NumberFormat` と `Intl.DateTimeFormat` で金額と日付を書きます。crate にも GPUI にも代わりが無いので、`src/money_card/format.rs` に自分で書きました。

- 数の区切り・小数点・通貨の記号: 英語・日本語・中国語・韓国語・ドイツ語・フランス語・スペイン語と、同じ区切り方の言語（インドの 3・2 桁の区切りを含む）を表にし、ほかは American English の書き方にしました
- ローカルの時刻: 64 bit の Unix で C の `localtime_r` を呼んで読みます（`unsafe extern "C"`。この crate で初めての `unsafe` です）。ほかの環境では UTC で書きます

ほかの部品も日付や金額を書くなら、`chrono` や `icu` のような crate を足すか、この表を共通の部分に移すかを、統合する側で決めてください。

### 4. 自前の SVG を `Assets` から読めるようにする（要るなら）

`Assets` は Lucide のアイコンしか出さないので、EasyUI がその場に書いている SVG（Login と Sign Up の GitHub と Google のロゴ、Money Card の矢印・閉じる・削除・コピー・六角形・Dribbble の玉・チェック）は、`vector.rs` で path を解いて `canvas` に描いています。`Assets` が自前の SVG のファイルを出せるなら、`svg().path(…)` で描けて、描く処理を消せます。

## 群の中で共通にした部分

どちらも `lib.rs` に `mod`（crate の外には出さない）で足しました。

- `src/auth_card.rs`: Login と Sign Up に共通の部分。EasyUI の `Login.tsx` と `SignUp.tsx` が同じものを繰り返し書いているところを、1 か所にしました。カードと上の光、見出し、エラーの帯、ソーシャルのボタンとその下の区切り、送信のボタン、下のリンク、入力の確かめ（メールの形・空か・文字数）です。`SocialProvider` はここで定義し、`login` から公開しています
- `src/layout_motion.rs`: framer-motion の `layout` の代わり。リストが変わって行の置き場所が変わったとき、元の場所から新しい場所へ spring で動かします。Activity Feed の行と Animated File Upload のファイルが使います。リストが変わったときだけ動かすために、呼ぶ側が変わるたびに増やす数（`generation`）を渡します

## 決めたこと

`AGENTS.md` から決まらなかったところは、次のように決めました。

- **Money Card をフォルダーにした**: 1 ファイルでは 3,000 行を超えるので、`AGENTS.md` のとおり `src/money_card/mod.rs` と下のファイル（`art.rs` 絵、`format.rs` 数と日付、`sheet.rs` シートの枠、`transfer.rs` シートの中身）に分けました
- **Money Card のシートを群 overlays の `Sheet` で作らなかった**: `Sheet` は EasyUI の Sheet 部品を写したもので、Money Card の `Sheet`（下からの取っ手・中央の 420px の箱・決まった spring）とは見た目も動きも違うからです
- **ファイルを選ぶ画面の `accept`**: システムのファイル選択（`prompt_for_paths`）には種類を絞る設定が無いので、選ばれたあとで `accept` に合わないファイルを外しています。落としたファイルは、ブラウザと同じく確かめません
- **ボタンのフォーカス**: どの部品のボタンも、Tab ではフォーカスしません（`Button` と同じです）。文字の入力欄と、Animated File Upload の落とす場所だけがフォーカスします。Money Card のシートは、開いている間 Tab をシートの中に留め、Escape で閉じます
- **`scale` の代わり**: 大きさの変わる動きは、地・枠・影を描く層（`pressable::scaled`）に掛けました。Money Card のボタンと連絡先は、文字とアイコンも小さくなって見える部品なので、文字の大きさとアイコンにも掛けています。Money Card のシートと info の吹き出しの `scale` は、付けずに、透明度と位置だけを動かしています
- **確かめ方**: クリックやキーが要る動き（シートを開いて送る・頼む、取引が増える、ファイルを足して消す、ライブの流れ）は、一時的に最初からその操作をするように変えて 5〜10 秒動かし、元に戻してから commit しました。Activity Feed のコピーを確かめたとき、この Mac のクリップボードに `x` を 1 回書き込みました

## 部品ごと

### Login（`login`）

- モジュール: `src/login.rs`（共通の部分は `src/auth_card.rs`）、gallery: `examples/gallery/pages/login.rs`（`-- login`）
- 型: `Login`・`LoginFormData`・`SocialProvider`

EasyUI との違い:

- `logo` は要素を作る関数で受けます（`Login::logo`）。`logo={null}` は `Login::without_logo` です
- カードの上の光（グラデーションの `blur-2xl`）は、ぼかした白い箱を 3 つ重ねて描いています。GPUI は要素をぼかせません
- ソーシャルのボタンの `font-normal` は、ロゴの横に自分で描いたラベルに付けています（`Button` が太さを決めるため）。ロゴは SVG の path から描いています
- ボタンは押している間に縮まず（`whileTap` の `scale: 0.97`）、`focus-ring` も出ません。Tab でもフォーカスしません（`Button` と同じです）
- 見出しの `tracking-tight` と区切りの `tracking-widest`（字の間隔）は、GPUI に無いので付けていません
- 入力欄で Enter を押すと送信します。読み込み中は何もしません（ブラウザで送信のボタンが `disabled` のときと同じです）
- `className` はありません

### Sign Up（`sign-up`）

- モジュール: `src/sign_up.rs`（共通の部分は `src/auth_card.rs`）、gallery: `examples/gallery/pages/sign_up.rs`（`-- sign-up`）
- 型: `SignUp`・`SignUpFormData`

EasyUI との違い:

- `logo` と `termsText` は要素を作る関数で受けます（`SignUp::logo`・`SignUp::terms_text`）。`logo={null}` は `SignUp::without_logo` です
- 既定の規約の文の 2 つのリンクは、押しても何もしません（EasyUI はページの `#terms` と `#privacy` へ移ります）。label の中のリンクと同じく、押してもチェックは切り替わりません。下線は文字のすぐ下に引いています（GPUI に `underline-offset` が無いため）
- カードの上の光・ソーシャルのボタン・押したときの縮み・字の間隔・Enter・`className` は、Login と同じです

### Activity Feed（`activity-feed`）

- モジュール: `src/activity_feed.rs`（行の動きは `src/layout_motion.rs`）、gallery: `examples/gallery/pages/activity_feed.rs`（`-- activity-feed`）
- 型: `ActivityFeed`・`ActivityEvent`・`ActivityEventType`・`ActivityEventStatus`・`ActivityActor`・`PayloadValue`

EasyUI との違い:

- `payload`（`Record<string, any>`）は、key と `PayloadValue` の組の並びで受けます。中身の表示は `JSON.stringify(payload, null, 2)` と同じ形で書きます
- `events` は、最初は `ActivityFeed::events`、あとからは `ActivityFeed::set_events` で渡します（EasyUI で新しい `events` を state に写す effect の代わり）
- 行が出るときの `scale`（0.98 から 1）と消えるときの `scale`（0.95）は付けていません。出るときは透明度と 8px 下からの位置、消えるときは透明度だけを動かします
- ほかの行が新しい場所へ動く動き（framer-motion の `layout`、`springSnappy`）は、位置だけを動かしています
- 検索欄の placeholder は `#6B6B6B` で、輪（`focus-visible:ring-1 ring-white`）はフォーカスしている間だけ出ます。ボタンは Tab でフォーカスせず、輪も出ません
- `className` と `<div>` のほかの属性（`...props`・`role="region"`・`aria-label`）はありません

### Animated File Upload（`animated-file-upload`）

- モジュール: `src/animated_file_upload.rs`（ファイルの行の動きは `src/layout_motion.rs`）、gallery: `examples/gallery/pages/animated_file_upload.rs`（`-- animated-file-upload`）
- 型: `AnimatedFileUpload`・`UploadFileItem`・`FileUploadStatus`・`FileUploadVariant`・`UploadProgress`

EasyUI との違い:

- `<input type="file">` は、システムのファイル選択（`App::prompt_for_paths`）です。`accept` を渡せないので、選ばれたあとで合わないファイルを外します。ファイルはその path で持ち（`rawFile` の代わりに `UploadFileItem::path`）、大きさはディスクから読み、種類（`File.type`）は拡張子から決めます（ブラウザと同じく `.ts` は `video/mp2t`）
- `onFilesSelected` は path の並びを受け取ります。`uploadHandler` は `Task` を返し、その error を文言にします（`err.message`。空なら `'Upload failed'`）。進み具合は `UploadProgress` で知らせます
- Enter と Space は、キーを離したときに選ぶ画面を開きます（GPUI はフォーカスした要素をキーを離したときに押します。EasyUI は押したとき）
- 落とす場所の `scale`（ファイルが上にある間 1.01）は地と枠に、アイコンの箱の `scale`（1.08）は地・枠・アイコンに掛けています。ファイルの行が出るときの `scale`（0.98）と消えるときの `scale`（0.95）は付けず、透明度と位置だけを動かします
- ファイルの行が新しい場所へ動く動き（framer-motion の `layout`、`springGentle`）は、位置だけを動かしています
- ファイルの一覧の `tracking-wider`（字の間隔）は付けていません
- Tab でフォーカスするのは落とす場所だけです。一覧のボタンはフォーカスせず、輪も出ません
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
- 字の間隔（`tracking-*`）は付けていません。金額は等幅の数字（`tnum`）で書きます
- シートのボタンは Tab でフォーカスせず、輪も出ません。Tab はシートとメモの入力欄の中に留まり、Escape で閉じます。数字・`.`・`,`・Backspace・Enter のキーは EasyUI と同じく金額を打ちます。Enter と Space でボタンは押せません
- 狭い画面のシートは、上をマウスで下へ引いて閉じます（GPUI にタッチはありません）。シートの下のページのスクロールは止めません（GPUI にページのスクロールが無いため）
- `className` と `style` はありません。`useReducedMotion` は読まず、いつも動きます
