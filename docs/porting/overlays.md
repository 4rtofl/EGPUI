# 群 overlays の報告

群 overlays の 19 部品と、その土台の Dialog（EasyUI の `src/lib/AccessibleDialog.tsx`）を、ブランチ `feat/overlays` に部品ごとに commit しました。

- `AGENTS.md` の 4 つのコマンド（`cargo fmt --all`・`cargo clippy … -D warnings`・`cargo test …`・`cargo build --example gallery …`）は、最後の commit で通ります。
- 19 部品の gallery のページを、それぞれ `./target/debug/examples/gallery <slug>` で 5 秒動かし、落ちないことと、ログに panic が無いことを確かめました。開いた状態・状態の変わる途中など、gallery の最初の表示に出ない状態も、手元で一時的に書き換えて同じように動かしました（書き換えは commit していません）。
- 最初のセッションでは画面を撮れなかったので、値が読み取れないところだけ easyui.site を Chrome で開いて測りました（Notification Stack の card の位置、DirectionalTooltip の位置、Intro Loader の ESC の印の余白）。4 回目のセッションで gallery の窓の画像を撮れるようになり、19 部品を見本と並べて比べました（「見本との見た目の比較」の節）。

## 3 回目のセッション: キーボードの操作とフォーカスの枠

`feat/easyui-all`（`b75e527`）まで進めてから、19 部品と Dialog の Tab の止まる所・フォーカスの枠・キーの操作を EasyUI に合わせました。

- Tab で止まる所: EasyUI で Tab の止まる要素（`button`・`[tabindex="0"]`・`input`・`textarea`）を、元の並びの順に tab stop（`FocusHandle::tab_stop(true)` と `.track_focus()`）にしました。`disabled` の button（Stack Unfold Panel の card）は止まりません。
- 枠: 元の class のとおりに描きます。何も書いていない button は `index.css` の枠（`indicator_active` の 2px、2px 外）、`focus-ring` は `accent_ring` の 1px、1px 外、`focus-visible:ring-*` は枠の外の線です。枠はキーでフォーカスを移したときだけ出ます（`focus::is_focus_visible`）。
- キーの操作: button と `role="button"` の要素は、GPUI がフォーカスのある要素の `on_click` を Enter と Space で呼びます。Interactive Timeline の card の `onKeyDown`（Enter・Space）はこれで同じ動きになります。Peek Card の trigger（`tabIndex={0}` の `div`）と DirectionalTooltip は、EasyUI と同じく、中にフォーカスが来ると開き、出ていくと閉じます。Peek Card の trigger は、ブラウザーの `div` と同じく Enter と Space では開け閉めしません。
- modal（Dialog・SettleModal・Morphing Dialog・Sheet）: キーで開くと、最初の tab stop に移したフォーカスに枠が出ます。クリックで開くと枠は出ません。Esc で閉じると、元の button に戻したフォーカスに枠が出ます（easyui.site の Chrome で、Base UI の Dialog がこう動くことを確かめました）。中の Tab は `focus::tab` で移すので、移った先に枠が出ます。
- 写しの置き換え: `overlay::icon_svg` を `Icon`（`color`・`group_hover_color`・`rotate`）に、`duration` だけの tween を `Tween::ease_in_out` に替えました。3 部品にあった `animate-pulse` の写しは、`overlay::pulse` 1 つにまとめました。
- gallery: demo の button を tab stop にし、`index.css` の枠を出します。Sheet のページのフォームの欄は `TextInput` にしました。

## 4 回目のセッション: 見本との見た目の比較

`feat/easyui-all` まで進めてから、19 部品を easyui.site の部品のページの見本と並べて比べ、違う所を直しました。19 部品を比べ、見た目の違いを 5 部品（Sheet・Notification Bell・Loader・Focus Mode・Interactive Timeline）で直しました。ほかに、統合で直した影のぼけ方に合わせて、8 部品と Dialog の影の作り方を換えました。

### 比べ方

- 見本: Chrome で `https://easyui.site/components/<slug>` を開き、`getBoundingClientRect()` と `getComputedStyle()` で、位置・大きさ・余白・角丸・枠・影・文字の大きさと行の高さ・色を読みました。開く・選ぶ・広げるなどの状態は、見本を操作してから読みました。
- gallery: `EGPUI_SHOT` で窓の画像を書き出し、画素を読んで縁の位置と色を見本の値と比べました。開いた状態などは、初めの値を変える一時的な行を足して写しました（commit していません）。
- 明るさ: サイトの明るさは、ほかのセッションも切り替えるため、比べている途中で変わりました。そのときの明るさで比べ、もう一方は、gallery の色が `Theme` の値と元の class（`dark:` の有無）のとおりかをコードで確かめました。`dark` の class を外側に付けて暗い色に決めている見本は、この群にはありません。
- 動き: この Mac は「視差効果を減らす」が on なので、見本は動かずに描かれます。手順書のとおり `matchMedia` を差し替えた新しいタブで Unfold Accordion を開き、開くときの高さと chevron の角度を毎フレーム記録しました。高さは `Spring::GENTLE`（170・26・0.9）で計算した値と 0.5px 以内、chevron は `Spring::SNAPPY`（380・30・0.5）の値と 5° 以内で同じでした。ほかの部品の動きは、spring と tween の値が元の値のままであることをコードで確かめました。
- hover・押した状態・Tab の枠は、元の class と gallery のコードを比べました（枠は 3 回目のセッションで合わせたものです）。

### 部品に共通の違い

- **字間**: easyui.site は html に `letter-spacing: -0.011em`（16px で -0.176px）を付けています。`tracking-tight`（-0.025em）の見出しもあります。GPUI 0.2.2 の文字には字間の指定が無いので、gallery の文は 1 字あたり 0.13〜0.35px 広くなります。文で幅が決まる要素（button・toast・tooltip・trigger）は 1〜6px 広く、文が長いと折り返しの位置が 1 語ずれます（Focus Mode の本文、Stack Unfold Panel の本文）。
- **影**: GPUI の `BoxShadow` は要素の下も塗り、CSS の `box-shadow` は要素の外だけを塗ります。不透明な地の要素では同じに見えます。半透明の地の要素の違いは、部品ごとの doc の「EasyUI との違い」に書きました（Notification Bell の panel、Intro Loader の Skip、Interactive Timeline の In Progress の badge、Stack Unfold Panel の minimal で開いた card、Focus Mode の薄くした card）。統合で直した影のぼけ方（`theme::shadow`）に合わせて、群の中で `BoxShadow` を直接作っていた 9 か所を `theme::shadow` に換え、Intro Loader の `blur-[80px]` の光りを `theme::gaussian_shadow` にしました。
- **ページの幅**: gallery のページの欄の中は 916px、easyui.site の Preview の欄の中は 840px です。幅いっぱいに広がる部品（Interactive Timeline）は、gallery の方が広く描かれます。高さで比べました。

### 部品ごと

| 部品 | 同じだったこと | 直したこと | 残る違いと理由 |
|---|---|---|---|
| Sheet | panel の幅 416、見出し・欄（36・78）・下の欄（69）・閉じる button の位置、背景の色、暗い色と明るい色の色、spring（380・38・0.9） | Open sheet の button が横いっぱいに伸びていたのを真ん中に置いた。欄の label を見本と同じ 24px の行に置いた（欄ごとに 2px 低かった）。SheetTitle の色を `text_primary` にした（サイトは色の class の無い h2 を `--text-primary` にする） | 文の幅（字間） |
| SettleModal | 384×197.5 の位置、枠・影の色、閉じる button、文の大きさ、背景の色（暗い色・明るい色） | — | 背景の `backdrop-blur`（GPUI に無い）、文の幅（字間） |
| Morphing Dialog | dialog の 512×184、中の欄 50、閉じる button の位置 | — | trigger の幅 167（見本 163.4、字間） |
| Undo Toast | 高さ 68.5、下からの位置、icon の欄、Undo・閉じる button、進み具合の線 | — | 幅 384（見本 377.9、説明の文の字間） |
| VelocityToast | 340×68.5、icon の色（emerald-400）、進み具合の線の色 | — | — |
| Notification Stack | card の高さ 63.1、重ねたときと広げたときの位置（広げると 137px おき）、見出しの行 | — | 重ねているときの幅（doc に書いた違い） |
| Notification Bell | card・bell・trigger の大きさ、panel の 384×239.5 と位置（bell の右に揃え 8px 下）、見出し 48、項目 63.5、既読の項目の地 | 数の印が button の枠の線に横切られていたのを、button の外に置いて枠の上に描いた（GPUI は枠を子の後に描く） | panel の影が 95% の地を少し暗くする |
| DirectionalTooltip | 高さ 33.5、trigger との間 8px、横にずれる 8px、矢印の位置、色（暗い色・明るい色）、trigger 39×30.5 と間 24 | — | 幅が 2.6〜3px 広い（字間） |
| Peek Card | 320×240、trigger との間 8px、見出しの線 61.5・客の欄 74.5〜120.5・下の線 200.5、明るい色の色、上下の置き方の計算 | — | — |
| Loader | カードの高さ（arc・rings 194、dots 172.5、line 161）、切り替えの欄の位置、line の 72px の線、rings の形 | dots が点ごとに 2 つ（拡大しない点と拡大する点）描いていて 6 つに見えたのを、3 つにした | カードの幅 321（見本 317.6、字間） |
| Orbital Loading Ring | 外の点線の半径 42.5・内の輪 29・中心 12・説明との間 16、色（`dark:` の無い決まった色） | — | — |
| Morphing Shape Loader | 形の大きさ 125（115.2 と線 9.6）、明るい色の線 #0A0A0A | — | 見本の 0.85 の opacity は動きを止めたときだけで、gallery は動く形を描く |
| Intro Loader | 画面の 672×384、Skip の 30.5 と右上 24px の位置、進み具合の線、明るい色で Replay Intro の字が白い地に白いこと（元の class のまま） | 光りを `gaussian_shadow` で描くようにした | Skip の影が 90% の地を少し暗くする |
| Payment Status | カードの 448×436、区切りの線 227・356、下の button 34 | — | — |
| Focus Mode | 3 列と間 16、card の中の位置（本文の線 156.5・グラフの欄 64・Focus View 30.5）、選んだときの帯 44 と間 16、枠 #4a4a4a、ほかの card の opacity 0.2 | card が余白だけの高さになって中身が消えていたのを、`overflow_hidden` を `min_w_0` に換えて直した（taffy は grid の中で切り取る項目の行を余白の高さにする）。見出しと「892 live deployment pipelines」の文が折り返さずにはみ出し、点が消えていたのを直した。帯の下の間が 2px 狭かったのを直した | 字間で本文が 1 行増え、card が 16px 高い（373、見本 357）。Edge API Throughput が 2 行になる（見本は `tracking-tight` で 1 行）。選んだ card の 1.02 倍は描かない |
| Smooth Accordion | 448×172.5、線の位置 118.5、項目の間の線が明るい色でも rgb(31,31,31) であること（元の class のまま）、折り返し | — | — |
| UnfoldAccordion | 閉じた 160、開いた 221.5（中身 61.5）、開くときの高さと chevron の動き | — | — |
| Stack Unfold Panel | 開いた card 124.5、閉じた card 64.5、間 10、幅 512、色 | — | 本文の折り返しの位置（字間） |
| Interactive Timeline | 段の高さ 75.5・間 16、タグ 21、輪の色 | 数値の欄が 52 だったのを見本の 61 にした（数値は inline の span で、欄の 16px/24px の行に載る）。状態の輪を、地の下を塗らない枠で描くようにした | 幅（ページの欄の幅の違い）、In Progress の badge の光りが 15% の地を明るくする |

## 決めたことと理由

### gallery の中身は、部品のページの demo に合わせた

`AGENTS.md` は gallery の中身を `src/components/registry/previews/items/<slug>.tsx` に合わせるよう書いています。ただ、このファイルは部品の一覧に出る小さな見本で、`https://easyui.site/components/<slug>` に出るのは `src/components/docs/detail/demos/items/<slug>.demo.tsx` です（その中から `demos/<名前>.demo.tsx` を読むものもあります）。部品のページで見るものと同じにするほうが確かめやすいので、demo のほうに合わせました。統合のセッションにもこのことを送ってあります。

demo から足したのは 1 つだけです。Sheet のページに、左・上・下から出す 3 つのボタンの節を足しました。demo は右から出すものだけで、上下の sheet を取っ手で引く動きを確かめられないためです。

### GPUI でできないことの代わり

- **`scale`**: GPUI は `div` と中の文字を拡大・縮小できません。部品ごとに、見た目への影響が大きいものだけを別のやり方で描き、残りは opacity と位置の動きだけにしました（部品ごとの節に書きました）。
  - 大きさで描いたもの: Notification Stack の card、Notification Bell の数の印、Loader の点と輪、Orbital Loading Ring の中心、Payment Status の印、Interactive Timeline の ping、Intro Loader の挨拶（文字の大きさ）
  - 描かないもの: SettleModal・Morphing Dialog・Undo Toast・VelocityToast・DirectionalTooltip・Peek Card・Focus Mode の card など、文字を含む面の 0.94〜1.04 倍の変化
- **回転**: GPUI は `svg` だけを回せます。回る弧や輪（Loader の arc、Payment Status の spinner、Orbital Loading Ring の点）は `canvas` で描くか、点の位置を角度から計算しました。
- **`height: "auto"` へのアニメーション**: 中身を `absolute` に置いて `canvas` で高さを測り、外側の高さを進み具合に合わせて変えます（`src/overlay.rs` の `auto_height`）。測るのは描いている間なので、最初から開いている中身は、最初の 1 フレームだけ閉じて描かれます。
- **`AnimatePresence initial={false}`**: `motion::presence` は最初のフレームから入る動きをするので、最初の状態を動かさないもの（accordion の中身など）は `motion::animate` で進み具合を持ちました。
- **`window` へのキーの listener**: Intro Loader と Focus Mode の Esc は、`cx.intercept_keystrokes` で窓のキー入力を先に受けて扱います。どこにフォーカスがあっても効きます。
- **ブラウザーの下ろし（download）**: Payment Status の Download は、`on_download_receipt` が無いとき、保存先を聞いてから `receipt-<id>.txt` を書きます。

### EasyUI のままにしたところ

- Stack Unfold Panel は、`on_expanded_change` を渡すと、押しても自分の開いている card を変えず、新しい id を親に渡すだけです。EasyUI の `toggleCard` がそう作られているためです。親は受け取った id を `expanded_ids` で渡し返します。
- Morphing Shape Loader の `Circle`・`Hexagon`・`Pentagon` は、EasyUI の計算どおり、同じ八角形です。
- Intro Loader の `show_lang_badge` と Peek Card の `actions`・`avatar` は、EasyUI と同じく受け取るだけで描きません。

### commit について

`Notification Stack を作る`（`16a6d8e`）の時点では、`src/overlay.rs` の `keyframes` がまだどこからも使われていないため、その commit だけを取り出すと clippy が `dead_code` で止まります。次の `Notification Bell を作る` で使い、そこからは通ります。

## 2 回目のセッション（Command Menu・Spotlight Search）へ: Dialog の使い方

`src/dialog.rs` の `Dialog` が、`AccessibleDialog` に当たります。重ねて出す背景、背景を押すと閉じる、Esc で閉じる、Tab のフォーカスを中に閉じ込める、閉じたら元のフォーカスに戻す、を受け持ちます。使い方の例と注意（毎フレーム描くこと、開くのはクリックなどから）は、`src/dialog.rs` のモジュールの doc に書きました。`DialogPlacement::Top { top, side }` で、上に寄せて出せます（Command Menu の `pt-[10vh]` のような出し方）。

## 共通の部分への提案（統合する側で直してほしいところ）

前の提案のうち、framer-motion の既定の transition・`keyframes`・`presence` の `initial`・`Icon` の hover の色・文字の行の高さは、統合で共通の部分に入りました。残りと、今回見つけたものです。

1. **`focus` の `KeyboardFocus` が、マウスやコードで移したフォーカスで消えない**: `focus::tab` か `focus_from_key` で一度キーで移すと、その後にクリックや `handle.focus()` で移した先も、前の印のまま `is_focus_visible` が true になることがあります（クリックで開いた modal の最初の button に枠が出る）。この群では、`overlay::move_focus` で、使い捨ての handle に `focus_from_key` を呼んで印を外してからフォーカスを移しています。`focus` に、マウスのフォーカスで印を外す仕組みか、印を外す関数があるとよいです。
2. **`TextInput` の Tab が `KeyboardFocus` を付けない**（群 `inputs`）: `tab_navigation` が on の Tab は `window.focus_next()` を呼ぶだけなので、入力欄から Tab で移った button に枠が出ません。`focus::tab` で移すとよいです。Sheet のページの欄は `tab_navigation(false)` にして、Tab を Sheet に渡しています。
3. **後回しにした描画（`deferred`）の tab stop は、Tab の並びの最後に入る**（GPUI）: Notification Bell と Peek Card の panel は trigger の後ろに描くので、`overlay::popover_tab` で、trigger からの Tab を panel に、panel の最後からの Tab を trigger の次に送っています。trigger の次の要素から Shift+Tab で戻ると、panel ではなく trigger に止まります。
4. **`auto_height()`**: `height: 0` から `"auto"` への動きです。Activity Feed・Auth Card・Chat も `overlay` から使っています。共通の部分（`motion`）に移すとよいです。
5. **`delayed()`**: `repeat: Infinity` に `delay` を付けた繰り返しの位置です。`motion` に置けます。
6. **字間**（GPUI）: GPUI 0.2.2 の文字には `letter-spacing` が無く、easyui.site の `-0.011em` と `tracking-*` を写せません。文の幅が 1〜6px 広く、長い文は折り返しの位置がずれます。直すには GPUI の文字の描き方に手を入れることになるので、crate の説明か README に、残る違いとして書くとよいです。
7. **文の最小の幅**（GPUI）: GPUI の文は、min-content の幅を測られると折り返さない 1 行の幅を返します。そのため flex の行の中の文は縮まず、折り返さずにはみ出し、隣の点や icon が押しつぶされます（Focus Mode で起きました）。文の要素に `min_w_0()` を付け、隣は `flex_none()` にすると、ブラウザーと同じに折り返します。crate の説明の、幅を決めておく決まりの隣に書くとよいです。
8. **枠は子の後に描かれる**（GPUI）: GPUI は要素の枠を子の後に描くので、枠に重なる子（Notification Bell の数の印）は枠の線に横切られます。枠の上に出す子は、枠のある要素の外の兄弟にします。
9. **gallery の画像の時刻**: `runtime_shaders` を付けた gallery は、起動してからしばらく描くのが遅く、最初から動く部品は 2 秒ほど遅れて動き出します。`EGPUI_SHOT_DELAY_MS` の既定の 2000 では、開いた状態の opacity が 0.98 のことがありました。動き終えた形を写すときは 4000 ほどにするとよいです。

この群の中の関数で、ほかの群が使うもの（`trap_tab`・`modal_focus`・`Dialog`）は、形を変えていません。動きは次のように変わりました。

- `trap_tab`: 移した先に枠が出ます（`focus::tab` で移すため）。Model Picker と Money Card の sheet も同じになります。
- `modal_focus`: キーで開けた・閉じたときは、移したフォーカスに枠が出ます。
- `Dialog`: 開いた次のフレームで、popup にフォーカスが残っていれば、中の最初の tab stop に移します。Command Menu と Spotlight Search は自分で検索欄にフォーカスを移すので、そちらが先に移せば、Dialog は動かしません。

## 部品ごと

型はどれも `egpui::<モジュール>::` の下にあり、主なものは crate の root にもあります。

### Dialog（`dialog`）— `AccessibleDialog` の移し替え

- 型: `Dialog`、`DialogPlacement`
- EasyUI との違い
  - 背景の `backdrop-blur-sm`（背景の下をぼかす）を描きません。GPUI に `backdrop-filter` が無いためです。背景は暗くする色だけです。
  - `label` と `popupId`（`aria-label`・`id`）を受け取りません。GPUI に accessibility tree がありません。
  - Tab は GPUI の tab stop（`FocusHandle::tab_stop(true)`）の間を移ります。ブラウザーではどの `button` も tab stop ですが、GPUI ではフォーカスを持つ要素だけです。
  - Dialog の中の要素は、Dialog より上に描けません（中の tooltip やメニュー）。GPUI は後回しにした描画（`deferred`）を入れ子にできません。

### SettleModal（`settle_modal`）

- 型: `SettleModal`、`SettleModalSize`
- EasyUI との違い
  - panel の `scale`（0.94 → 1.02 → 1）と中身の `scale`（0.98 → 1）を描きません。panel と中身は、EasyUI の tween で現れながら 8px・4px 上がります。
  - 閉じると panel はすぐ消えます。easyui.site でも同じです。`AccessibleDialog` が `AnimatePresence` なしに外すので、EasyUI のコードの `exit` は動きません。
  - 背景はぼかしません。ほかは Dialog の違いと同じです。

### Morphing Dialog（`morphing_dialog`）

- 型: `MorphingDialog`、`OpenDialog`
- EasyUI との違い
  - panel に共有レイアウト（`layoutId`）の動きがありません。easyui.site にもありません。trigger のどの要素も panel と `layoutId` を共有していないので、panel は開く場所にそのまま現れます。
  - 閉じると panel はすぐ消えます。easyui.site でも同じです。
  - trigger に `aria-expanded`・`aria-controls`・`aria-haspopup` がありません。
  - 背景はぼかしません。ほかは Dialog の違いと同じです。

### Sheet（`sheet`）

- 型: `Sheet`、`SheetSide`、`SheetHeader`、`SheetTitle`、`SheetDescription`、`SheetBody`、`SheetFooter`
- EasyUI との違い
  - 開いているかは親が持ちます（`open` と `on_open_change`）。`defaultOpen`・`SheetTrigger`・`SheetClose` はありません。自分のボタンのクリックで開け閉めします。
  - 左・右から出す sheet は引けません。EasyUI でも touch でしか引けず、GPUI に touch の入力がありません。上・下から出す sheet は、EasyUI と同じく取っ手をマウスで引けます。
  - 背景をぼかしません（`backdrop-blur-[2px]`）。
  - 閉じるボタンは押している間に縮みません（`active:scale-95`）。
  - `role="dialog"`・`aria-labelledby`・`aria-describedby` を付けません。
  - Tab は、Dialog と同じく GPUI の tab stop の間を移ります。

### Undo Toast（`undo_toast`）

- 型: `UndoToast`、`UndoToastVariant`、`UndoToastPosition`
- EasyUI との違い
  - toast の `scale`（現れるとき 0.96、消えるとき 0.94）を描きません。`springSnappy` で、16px 動いて現れ、10px 動いて消えます。
  - Undo の後に文が変わると、toast はすぐ新しい大きさになります。GPUI に `layout` アニメーションがありません。
  - `role="status"`・`aria-live` を付けません。

### VelocityToast（`velocity_toast`）

- 型: `VelocityToast`、`VelocityToastVariant`、`VelocityToastPosition`
- EasyUI との違い
  - toast の `scale`（現れるとき 0.94、消えるとき 0.96）を描きません。`springSnappy` で、22px 動いて現れ、12px 動いて消えます。
  - `role="status"`・`aria-live` を付けません。

### Notification Stack（`notification_stack`）

- 型: `NotificationStack`、`NotificationItem`、`NotificationKind`、`sample_notifications()`
- EasyUI との違い
  - card の `scale`（後ろの card ほど小さく、現れるとき 0.95、消えるとき 0.9）は、card の幅と高さを真ん中を保って縮めて描きます。中身は縮めず、card の外にはみ出た分を切ります。
  - 外すほど引かずに離した card は、0〜100px の範囲の離した位置に止まり、その後に勢いで動きません（framer-motion の `dragMomentum`）。
  - 重ねているときも、幅は `max-w-sm`（384px）までいっぱいです。easyui.site では、重ねているとき見出しの幅になります。

### Notification Bell（`notification_bell`）

- 型: `NotificationBell`、`Notification`
- EasyUI との違い
  - 揺れるのは bell のアイコンだけで、周りのボタンは揺れません。GPUI は `svg` だけを回せます。
  - ボタンは hover で大きくならず、押しても縮みません（`whileHover`・`whileTap`）。panel は開け閉めで `scale`（0.95）しません。panel は現れながら 8px 動きます。
  - 数の印は、大きさ・文字・縁を真ん中から大きくして出し入れします。
  - panel の後ろをぼかしません（`backdrop-blur-xl`）。panel は窓の中に収まるように動きます。
  - ボタンに `aria-expanded`・`aria-label` がありません。
  - panel は窓の上に後回しで描く（`deferred`）ので、panel の button は GPUI の Tab の並びの最後に入ります。bell からの Tab は panel の button に移り、その最後からの Tab は bell の次の要素に移ります（EasyUI の DOM の順と同じ）。bell の次の要素からの Shift+Tab は、ブラウザーでは panel の最後の button に移りますが、ここでは bell に移ります。

### DirectionalTooltip（`directional_tooltip`）

- 型: `DirectionalTooltip`、`TooltipSide`、`TooltipAlign`
- EasyUI との違い
  - tooltip の `scale`（現れるとき 0.94、消えるとき 0.96）を描きません。`springSnappy` で現れながら動きます。
  - trigger の中の要素にフォーカスが来ると出て、出ていくと消えます（React の `onFocus`・`onBlur` と同じ）。その要素は、`Button` のように自分の focus handle を持つ必要があります。
  - `role="tooltip"`・`aria-describedby` を付けません。
  - overlay（Sheet・Dialog）の中の tooltip は、その overlay の後の要素の下に描かれます。
  - 位置は EasyUI のままです。四方の `margin: offset` のため、中央揃えの tooltip も辺に沿って `offset` だけずれます（上下なら右へ、左右なら下へ）。easyui.site で測って同じことを確かめました。

### Peek Card（`peek_card`）

- 型: `PeekCard`、`PeekCardData`、`PeekCustomer`、`PeekAction`、`PeekPlacement`
- EasyUI との違い
  - card の `scale`（0.96）を描きません。現れるとき 6px、消えるとき 4px 動きます。
  - card は窓の上に後回しで描くので、copy の button は GPUI の Tab の並びの最後に入ります。trigger からの Tab は copy の button に移り、そこからの Tab は trigger の次の要素に移ります。trigger の次の要素からの Shift+Tab は、ブラウザーでは copy の button に移りますが、ここでは trigger に移ります。
  - `actions` と customer の `avatar` は、EasyUI と同じく受け取るだけで描きません。

### Loader（`loader`）

- 型: `Loader`、`LoaderVariant`
- EasyUI との違い
  - arc は `canvas` で描き、毎フレーム少しずつ回します（薄い輪と、円周の約 3 分の 1 の弧。どちらも大きさの 3/40 の太さ）。
  - 点と輪の `scale` は、真ん中を保って大きさを変えて描きます。輪の縁は 1px のままです。
  - 遅れて始まる点と輪も、最初から周期の途中にいます。framer-motion では、遅れの間は動かない姿（元の大きさ、不透明）で出ます。
  - `label` は描きません（EasyUI では読み上げ用の `sr-only` と `role="status"`）。

### Orbital Loading Ring（`orbital_loading_ring`）

- 型: `OrbitalLoadingRing`、`OrbitalVariant`
- EasyUI との違い
  - 軌道の `div` を回さず、点ごとに、その時の角度から円の上の位置を計算して置きます。薄い 2 本の軌道（外は点線、内は実線）は `canvas` で描きます。
  - 中心の `scale`（0.96〜1.04）は大きさを変えて描きます。
  - システムが動きを減らすよう求めても動き続けます。GPUI は `prefers-reduced-motion` を読みません。
  - `label` は描きません。

### Morphing Shape Loader（`morphing_shape_loader`）

- 型: `MorphingShapeLoader`、`ShapeKind`
- EasyUI との違い
  - 輪郭は `canvas` で描きます。辺ごとに端を切った線で描き、角ごとに点を置いて、丸い角と端にします（GPUI の線に丸い角が無いためです）。
  - システムが動きを減らすよう求めても動き続けます（EasyUI ではそのとき最初の形を 85% の不透明度で止めて出します）。
  - `filled` の塗りは、形の枠に 135° の向きで 95% から 55% の不透明度に変わります。EasyUI は枠の対角線に沿います。
  - `label` は描きません。

### Intro Loader（`intro_loader`）

- 型: `IntroLoader`、`GreetingItem`、`default_greetings()`
- EasyUI との違い
  - ぼかしを描きません。周りの光は円の柔らかい `BoxShadow` で描き、挨拶と消える画面はぼけません。挨拶の `scale`（0.94〜1）は文字の大きさで描き、消える画面（1.02）と Replay Intro のボタン（0.95〜1）の `scale` は描きません。
  - 進み具合の線の 3 色のグラデーションは、2 色のグラデーションを 2 つ横に並べて描きます。
  - Esc は、窓のキー入力をほかより先に受けて扱います（EasyUI の `window` の listener と同じ働きです）。
  - システムが動きを減らすよう求めても挨拶を出します（EasyUI ではすぐ終わります）。
  - 挨拶を読み上げません（`aria-live`）。
  - 時間は、繰り返しの timer ではなく、始めた時刻から数えます。

### Payment Status（`payment_status`）

- 型: `PaymentStatus`、`PaymentLifecycleStatus`、`PaymentReceiptItem`、`PaymentAmount`
- EasyUI との違い
  - `processing` と `verifying` の spinner は `canvas` で描きます（薄い輪と、上の 4 分の 1 の明るい弧を回します）。
  - 印の `scale`（0.8〜1）は、印とアイコンの大きさを真ん中を保って変えて描きます。
  - Download は、`on_download_receipt` が無いとき、保存先を聞いて `receipt-<id>.txt` を書きます（ブラウザーは自分で downloads に置きます）。
  - `date` は文字で受け取ります。GPUI に書式を付ける `Date` がありません。
  - `title` の tooltip がありません。

### Focus Mode（`focus_mode`）

- 型: `FocusMode`、`FocusModeItem`、`default_items()`
- EasyUI との違い
  - focus した card の `scale`（1.02）を描きません。縁・影・ほかの card の不透明度は `springGentle` で変わります。
  - EasyUI の `layout` アニメーションは、`springGentle` で変わる 2 つの高さで描きます。grid の上の banner の分の空き、と card の Focus View ボタンが消える・戻るときの分の空きです。
  - Esc は、窓のキー入力をほかより先に受けて扱います。
  - 影は focus が変わるとすぐ変わります。framer-motion も、数の合わない 2 つの影は混ぜずにすぐ切り替えます。
  - card の縁は hover で明るくなりません。EasyUI では動かす `borderColor` が inline の style で、`hover:border-border-hover` より強いためです。
  - `title` の tooltip がありません。

### Smooth Accordion（`smooth_accordion`）

- 型: `SmoothAccordion`、`AccordionItem`
- EasyUI との違い
  - 中身の高さは描いている間に測ります。最初から開いている項目は、最初の 1 フレームだけ閉じて描かれます。
  - `aria-expanded` がありません。

### UnfoldAccordion（`unfold_accordion`）

- 型: `UnfoldAccordion`、`UnfoldAccordionItem`
- EasyUI との違い: Smooth Accordion と同じです。

### Stack Unfold Panel（`stack_unfold_panel`）

- 型: `StackUnfoldPanel`、`StackCard`、`StackUnfoldVariant`
- EasyUI との違い
  - 中身の高さは描いている間に測ります。最初から開いている card は、最初の 1 フレームだけ閉じて描かれます。
  - `aria-expanded`・`aria-controls` がありません。

### Interactive Timeline（`interactive_timeline`）

- 型: `InteractiveTimeline`、`TimelineItem`、`TimelineStatus`、`TimelineMetric`、`TimelineAuthor`
- EasyUI との違い
  - `animate-spin` はアイコンを回して、`animate-ping` は真ん中を保って大きさを変えて描きます。
  - 伸びる線の 3 色のグラデーション（青、80% の青、透明）は、2 色のグラデーションを 2 つ縦に並べて描きます。
  - 詳細の高さは描いている間に測ります。最初から開いている段は、最初の 1 フレームだけ閉じて描かれます。
  - `aria-*` と `title` の tooltip がありません。
