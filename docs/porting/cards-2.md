# 群 cards-2 の報告

EasyUI の更新（commit `bffca39` → `7b8ea60`）で増えた 4 個の部品を、GPUI 0.3.0 で作りました。部品ごとに 1 つの commit があります（ブランチ `feat/cards-2`）。

| 部品 | 型 | モジュール |
|---|---|---|
| Before After Slider | `BeforeAfterSlider`・`BeforeAfterImage`・`BeforeAfterSliderOrientation` | `src/before_after_slider.rs` |
| Wave Slider | `WaveSlider`（別名 `WakeSlider`） | `src/wave_slider.rs` |
| Developer Card | `DeveloperCard`・`DeveloperCardTheme` | `src/developer_card.rs` |
| Lookbook Folder | `LookbookFolder` | `src/lookbook_folder/mod.rs`・`src/lookbook_folder/art.rs` |

## EasyUI との違い

4 個に共通する違いは、`className` が無いこと、`prefers-reduced-motion` に従わないこと（GPUI にこの設定が無い）、`aria-*` を付けていないことです。

### Before After Slider

- 画像の `imageClassName` は、見本が使う 3 つの filter（`brightness`・`contrast`・`saturate`）を `BeforeAfterImage` のメソッドにしました。GPUI に `filter` が無いので、読み込んだ画像の画素を裏のスレッドで 1 回計算し、終わってから表示します。
- ラベルの `backdrop-blur-md` は描きません。半透明の黒を、ぼかさない画像の上に重ねます。
- 画像の周りの `ring-1` は描きません。easyui.site でも、inline の `box-shadow` に置き換わって見えません。

### Wave Slider

- 波で伸びた棒は、伸びた高さの角丸で描きます。`scaleY` は端の半円も縦に伸ばしますが、ここでは半円のままです。
- 波を止めるときは `wake(0.)` を使います。

### Developer Card

- 似顔絵は、EasyUI の SVG を表示する画素の大きさの画像にし、円に切ります。
- `whileTap` は、ボタンの地・文字・アイコンを中心に向けて縮めます。
- `liveClock` は、Unix（macOS・Linux）では地方時刻、ほかでは UTC です。
- カードの周りの `ring-1` は描きません（Before After Slider と同じ理由）。

### Lookbook Folder

- 表紙・台紙・罫線のページは、CSS のグラデーション・ぼかし・影を SVG に書き直し、大きさごとに 1 回、裏のスレッドで画像にします。画像ができるまで（最初のフレームから 1 秒足らず）、フォルダーは表示されません。
- 表紙が回る間は、画像を幅 4px の縦の帯に分け、`rotateY` と `perspective: 1400px` で決まる高さで描きます。hover で傾いて止まっている間は、画素ごとに計算した 1 枚の画像を使います。帯のままだと、上の縁に 1 画素の段が見えたためです。
- 表紙の文字は 1 字ずつ、表紙と一緒に動かして縮めます。字の横幅だけを縮めることはしません。裏返った表紙には文字を描きません。
- 閉じた表紙から透ける `backdrop-filter: blur(9px)` は、表紙と一緒に傾きます。
- 大きさは `sm:`（幅 640px 以上）の値だけです。
- 閉じるボタンは、開いている間だけ Tab で止まります。EasyUI では、見えない間も止まります。
- メッセージの文は選択できません（`select-text`）。

## 確かめたこと

- `AGENTS.md`「確かめる」の 4 つのコマンドが通ります。
- 4 個とも、gallery のページを 5 秒動かし、落ちずに終わり、ログに panic がありません。
- 暗い表示と明るい表示、hover・押す・ドラッグ・Tab の枠・キーの操作のあとを画像で確かめ、easyui.site の見本と大きさ・色・余白を比べました。残る差は、文字の太さと、斜めの線の縁の濃さです。
- 見本に無い props（縦向き、長い文字、`default_open`、親が持つ `open`、`child`・`signature`、狭い幅など）は、gallery のページを一時的に書き換えて確かめ、元に戻しました。
- Before After Slider のダブルクリックと、Developer Card のクリップボードは、テストで確かめました。`EGPUI_SCRIPT` は `clickCount` が 1 の click しか送れず、gallery で押すと Mac のクリップボードを書き換えるためです。

## 確かめていないこと

- 見本の動きとの比較: 使った Chrome が `prefers-reduced-motion: reduce` で、Developer Card の banner と `whileTap`、Lookbook Folder の表紙の回転が見本で動きませんでした。spring と時間は、元のソースの値です。
- Before After Slider・Wave Slider・Developer Card の動きの途中の画像は、`b76285a` より前の `shot.rs`（書いた時刻の 50〜75ms 後が写る）で撮りました。
- Wave Slider の `disabled` の見た目、Developer Card の `hire_href` で開くページとその focus の枠。
- macOS 以外での表示。

## 共通の部分への提案

- **`examples/gallery/shot.rs`**: 1 フレームの描画が画面の 1 フレーム（1/120 秒）より長いと、`wait` の間、`cx.spawn` の処理が進みません。`next.saturating_duration_since(now)` が 0 になり、GPUI の `timer` は 0 のとき待たずに返るので、主スレッドがほかの処理に移りません。load average が 11 のとき、Lookbook Folder の画像は 0.3 秒でできたのに、`wait 4000` が終わるまで表示されませんでした。待つ時間を最低 1ms にすると直ると考えていますが、試していません。それまでは、手順の途中で 1 回 `shot` を撮ると、その後の画像には写りました。
- **`examples/gallery/shot.rs`**: 手順に `move` が無いと、そのときの本物のマウスの位置で hover になることがあります。hover の無い形を撮るときは、先に `move 5 700` のように部品の外へ動かします。
- **`examples/gallery/shot.rs`**: `clickCount` が 2 の click を送る手順があると、ダブルクリックを gallery で確かめられます。
- **地方時刻**: `localtime_r` を呼ぶ同じコードが、`calendar.rs`・`money_card/format.rs`・`developer_card.rs` にあります。1 つの関数にまとめられます。
- **`text.rs`**: `break_lines` を `pub(crate)` にすると、`lookbook_folder` の `wrap`（1 字ずつ描く文字の折り返し）を消せます。
- **`canvas_2d::svg_image`**: `&App` の代わりに `SvgRenderer` を受け取る形があると、裏のスレッドで SVG を画像にできます。今は `lookbook_folder/art.rs` の `draw` に同じ処理があります。
