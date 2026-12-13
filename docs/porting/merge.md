## merge-text

ブランチ `feat/merge-text`。各群が文字の描き方のために作った関数を、共通のモジュールにまとめた。

### まとめたもの

#### 1. 字間（letter-spacing）: `egpui::text::TrackedText`

- 新しいモジュール `src/text.rs`（`pub mod text`）に、字間を付けて 1 行の文を描く Element `TrackedText` を置いた。`TrackedText::new(文, em)` と `TrackedText::px(文, px)` で作る。crate の直下にも `pub use` した。
- `canvas` の中で描く部品のために、字間を付けて並べたグリフを返す `TrackedLine::shape` と、その `paint`・`paint_on_baseline`・`paint_glyphs`（グリフを選んで描く）も `pub` にした。字の大きさの決まった `div` に `TrackedText` を入れる `text::tracked(文, 大きさ, em)` は `pub(crate)`。
- 消した写し: charts の `chart::Spaced`・`chart::spaced`、forms-2 の `money_card::tracked`、motion-effects の `vector::tracked`（Circular Orbit）、showcase の `showcase::tracked_text`・`tracked_mono`。not_found のグラデーションの文と、cards の `card_canvas::paint_spaced` は、自分で字を 1 字ずつ並べていたのを `TrackedLine` に換えた。pricing と pull-to-refresh（Financial Stats Card）の見出しも `TrackedText` にした。
- 元にしたのは charts の `chart::Spaced`（字ごとに `shape_line` して、字の間に字間を足す）。まとめるときに、次の 3 点を Chrome に合わせた。
  - 1 行をまとめて `shape_line` して、各グリフをその前の字の数 × 字間だけずらす。Chrome は字間を付けても kerning を残すので、字ごとに shape する前の作りより、Chrome の幅に近い。Candlestick Chart の「NASDAQ」（8.5px・500・0.68px）は、前 39.98px、今 39.09px、Chrome の DOM 39.09px。
  - 字間が 0 でないときは、`liga` と `clig` を切る（Chrome と同じ）。
  - 行の高さは、GPUI の `Text` と同じ丸めない値にした（前の `chart::Spaced` は `line_height_in_pixels` の丸めた値だった）。
- 換える前と後の画像を比べた（暗い表示、起動から 4000ms と 4600ms）。Funnel Chart・Earnings・Traffic Card・Interactive Area Chart・Donut Chart・Expandable Data Row・Pricing・Photo Box・Package Box・Bookshelf は画素が同じ。kerning で字が詰まって違ったのは、Candlestick Chart・Wallet Balance（PayPal・WISE・stripe）・Money Card（YOUR BALANCE は 107.61px から 106.00px）・Payment Receipt Printer（店の名前は 99.0px から 91.0px、Chrome 90.50px。barcode の数は 44.0px から 43.0px、Chrome 43.44px）・Airport Matrix Clock・Pull To Refresh・Stat Card（3px）。どれも並び方は変わらない。

#### 2. baseline を揃える関数: `egpui::text::baseline`・`mono_baseline`・`baseline_margins`

- `chart::baseline`・`chart::baseline_margins` を `text` に移し、`pub` にした。JetBrains Mono の分の `mono_baseline`（ascent 1.02、descent 0.30）を足した。GPUI が shape した行の ascent と descent は、Geist で 1.0050049 と 0.29499817、JetBrains Mono で 1.0200043 と 0.30000305 で、式の数と合う。
- charts の呼ぶ所（Funnel Chart・Live Line Chart・Activity Heatmap・Metric HUD・Traffic Card・Candlestick Chart）は `text::` を呼ぶようにした。Metric HUD の値と単位は JetBrains Mono なので `mono_baseline` にした（動きは 0.1px 以下で、画像は同じ）。
- `items_baseline()`（GPUI では下の端を揃える）で、字の大きさの違う文を並べていた 6 か所を、`items_start()` と `baseline_margins` の margin に換えた。行の高さを受け継いでいた文には、EasyUI の行の高さを付けた。下の表の「ずれ」は、値段などの大きい文の baseline に比べて、小さい文の baseline がどれだけ下にあるか（画像の px。上なら −）。

| 部品 | 並べる文 | 換える前 | 換えた後 | easyui.site との比べ |
|---|---|---|---|---|
| Pricing | 値段と期間（`text-5xl`・`text-sm`） | 2.1 | −0.75 | 期間の top は 26.07pt、easyui.site 26pt |
| Payment Receipt Printer | TOTAL: と金額（mono の `text-xs`・`text-sm`） | 2.5 | −0.5 | TOTAL: の top は金額の 2.72pt 下、easyui.site 3pt 下 |
| Pull To Refresh | 値の整数と小数（38px・26px） | 4.5 | 1.5 | 小数の top は整数の 10.26pt 下、easyui.site 10.5pt 下 |
| AI Response | 出典の題と host（13px・11.5px） | 1.2（計算） | 0.25 | host の top は題の 1.66pt 下、easyui.site 1.5pt 下 |
| Smart Comparison | 値段と期間（mono の 20px・10px） | 期間の top 13pt | 10.1pt | easyui.site 10pt |
| Schedule Planner | 題と日付（11.5px・11px） | 0.4（計算） | 0 | 日付の top は 0.55pt、easyui.site 0.5pt。画素は同じ |

- 換えた後に残る 1.5px 以下のずれは、GPUI のグリフの置き方から来ていると見ている。gpui 0.2.2 の macOS の `rasterize_glyph` は、グリフの y の端数を 0.25 device px 刻みで切り下げ、それを CoreGraphics の上向きの座標に足して、1 行足した bitmap に描く。このため baseline は、置くべき位置から −0.75〜+0.5 device px ずれる。2 つの文のずれ方は違うことがあるので、差は最大 1.25px になる。Pull To Refresh の 1.5px は、この幅を 0.25px 超えている。margin の数は easyui.site のレイアウトと 0.25pt 以内で合うので、ここではそれ以上追っていない。
- easyui.site（Chrome）は ascent と descent を整数の px に丸めて行に置くので、baseline の位置は式と最大 0.5px 違う（Pricing の期間の top は、式で 26.07、Chrome で 26.0）。

#### 3. `tabular-nums`: `egpui::tailwind::tabular_nums`・`TailwindText::tw_tabular_nums`

- `src/tailwind/mod.rs` に、`tnum` の font feature を返す `pub fn tabular_nums()` と、要素に付ける `TailwindText::tw_tabular_nums()` を置いた。GPUI の text style は font feature の list を 1 つしか持たないので、付けた要素は受け継いだ feature の list を、この list で置き換える（前の関数と同じ）。
- 消した写し: charts の `chart::tabular` と `tnum`（`chart::TextStyle::tabular` は `tailwind::tabular_nums()` を使う）、data の `data::tabular_nums`、forms-2 の `money_card::tabular`、gallery の Data Table と Advanced Data Table のページの `tabular`。
- 換える前と後の画像は、charts の 10 ページ・Money Card・Bar Chart・Data Table・Advanced Data Table・Schedule Planner・AI Response・Activity Heatmap で画素が同じ（Money Card は時計の時刻だけが違う。Live Line Chart と Stat Card は動いているところ）。

#### 4. body の字間の違い

- `src/lib.rs` の crate doc と README の「部品」の節に、easyui.site の `body`・`p` の `letter-spacing: -0.011em` を付けないので、文が 2〜3% 長くなることを書いた。16px の body では -0.176px になり、中の字はこの px をそのまま受け継ぐ（Pricing の「Forever」14px の computed style も -0.176px）。14px の Geist の「Forever」は、easyui.site の DOM で 46.91px、字間を 0 にして 48.13px（2.6%）。
- 依頼文には「1% ほど」とあったが、測った 2 つの文（14px の「Forever」と、AI Response の見本の 14.5px の 1 文）では 2.6% と 2.7% だった。

### まとめなかったもの

- **Scroll Velocity Text**（`scrollvelocitytext`）の字間: 字間と拡大を毎フレーム変え、`vector::shape` と `paint_line` で `canvas` に描いている。1 行の `TrackedText` の形に当てはまらないので、そのままにした。
- **cards の `Lettering`・`lettered_width`・`truncate_lettered`**: 幅を測って「…」で切るための関数で、`TrackedLine` と同じ幅（GPUI の幅 + 字間 × 字の数）を、グリフの list を作らずに出す。違いは、字間のある文で `liga`・`clig` を切らないことだけ。svg の絵の字間は resvg が描く。
- **文字の drop-shadow**: 文字に drop-shadow を描く関数は、effects の gallery の `examples/gallery/pages/effect_controls.rs` の `drop_shadow_text`（Speed Warp が使う）だけだった。Text Scramble Decoder（`drop-shadow-[0_0_8px_…]`）と Liquid Ripple Button（`drop-shadow-sm`）は付けていない。Glitch Text のぼかした写しは文字そのもののぼかしで、Car Smoke Page Transition の `drop-shadow` は画像の影なので、働きが違う。そこで effects に置いたままにした。上の 2 つの部品が影を付けるときは、`text` に移すとよい。`drop_shadow_text` の doc の頭に `muted` の doc の 1 行が付いていたので、`muted` の上に移した。
- **svg の字の書体**（`docs/porting/cards.md` の 8。Bookshelf の背・Photo Box の題・Package Box の判）: gpui 0.2.2 の公開の API では、crate の書体を resvg に渡せない。`SvgRenderer` は、`load_system_fonts()` だけを読んだ private の static `FONT_DB` を使い、`usvg::Options` も中で作る。書体を足す API は無く、gpui は resvg と usvg を re-export していない。代わりのやり方は、resvg 0.45 と usvg 0.45（gpui と同じ版。`Cargo.lock` にある）を直接の依存に足し、`assets/fonts/` の Geist と JetBrains Mono（`src/assets.rs` が持つバイト列）とシステムの書体を読んだ `fontdb` で `usvg::Options` を作り、`canvas_2d::svg_image` で `cx.svg_renderer()` の代わりに `resvg::render` で描くこと。Cargo.toml の依存を変えられないので、していない。
- **Funnel Chart の外側の行**（`items-baseline` の数と文）: easyui.site では 2 つめの `p` が次の行に折り返していて（top 37）、baseline では並んでいない。EGPUI も折り返すので、換えていない。
- **同じ大きさの文を並べる `items_baseline()`**（Funnel Chart・Payment Receipt Printer・Candlestick Chart の 2 か所・Earnings・Traffic Card・Financial Stats Card の値を入れ替える箱）: 下の端を揃えても baseline が揃うので、そのままにした。
- **すべての文を `TrackedText` で描くこと**: しない。速さは、GPUI の `Text` と同じく 1 行を 1 回 `shape_line` して（同じ cache を使う）グリフを描くので、ほぼ変わらない（コードを読んだ見積もりで、時間は測っていない）。手間が大きい。`TrackedText` は 1 行だけで、折り返し・`truncate`・`text_align`・押した所の字を知ること（`InteractiveText`）・文字入力を持たない。部品の文はほとんどが `.child("…")` で GPUI の `Text` になるので、すべてを換えるには、字間を入れた折り返しを作り直したうえで、約 140 の部品の文を換えることになる。

### ほかの群が使えるようになったもの

- `tracking-*` を付けていない部品（doc に、字間が無い・付けていないと書いてあるもの）: Lock Input・Payment Receipt Printer（一部）・Text Scramble Decoder・Smart Comparison・AI Response・AI Agent Activity・Schedule Planner・Glitch Text・Advanced Data Table・Model Picker・Liquid Ripple Button・Profile Card・Gooey Menu・Sticky Pages・Car Smoke Page Transition・Stacked Cards・Chat・Form・Photo Box・Wallet Balance・Story Card・Code Snippet Deck・Glass Navbar・Animated Number・Animated File Upload・Book Call Button。Pricing の値段の `tracking-[-0.035em]` も付けていない。1 行の文なら `TrackedText` で描ける。このまとめでは換えていない（部品ごとに見本と比べる必要がある）。
- `tabular-nums` を付けていない部品: Product Tour・Badge・Sidebar・AI Agent Activity・Calendar・Prompt Input・Package Box。Calendar の doc の「GPUI has no font features in its styles」は誤りで、`tw_tabular_nums()` で付けられる。

### 残る違い

- body の字間（上の 4）。
- 字間のある文で、`liga`・`clig` を切る（Chrome と同じ）。前の `chart::Spaced` は切っていなかった。
- `TrackedText` の行の高さは丸めない値（GPUI の `Text` と同じ）。前の `chart::Spaced` は丸めていた。
- baseline の 1.5px 以下のずれ（上の 2）。

## merge-paint

ブランチ `feat/merge-paint`。各群が描くために作った関数（SVG のパス、Tailwind の影、グラデーションの色、放射状の光、canvas の 2D の道具）を、共通のモジュールにまとめた。途中で `feat/easyui-all`（e0425ca、motion の `with_motion` と merge-text）を取り込んだ。

画像の比べ方: 変える前（bedeb86）と後の gallery で、暗い表示の起動から 4000ms の窓を写して画素を比べた。動き続けるページは、変える前どうしでも 2 回写して比べ、差がその幅に収まるかを見た。

### まとめたもの

#### 1. SVG のパスを読む関数: `svg_path::parse`・`flatten`・`contours`（`pub(crate)`）

- `src/svg_path.rs` を共通のモジュールに書き直した。`parse` はすべての命令（M L H V C S Q T A Z、相対と絶対、続けて書いた数、詰めて書いた数と円弧のフラグ）を `Segment` の列にする。`trace` はそれを `PathBuilder` に渡し、`flatten` は渡した細かさ（`Flatness { curve_steps, arc_step }`）で点の列（`Contour`）にする。`contours` は `parse` と既定の細かさの `flatten`。点の列を作る `cubic`・`quadratic`・`arc`、framer-motion の `pathLength` の `partial`、丸い端の線の `stroke` も置いた。
- 元にしたのは path_icon の parser（すべての命令を読み、円弧を SVG 1.1 の F.6.5 の式で中心の形に直す）。
- 消した写し: path_icon の `parse`・`Reader`・`trace`・`cut`、data の `parse_path`・`PathReader`・`quadratic`・`arc`・`partial`、vector の `parse_path`・`tokenize`・`cubic`・`quadratic`、effects の前の `svg_path::parse`、auth_card の GitHub のマークの円弧を自分で計算していた `svg_arc`（今は EasyUI の元のパスをそのまま読む）。
- `pub(crate)` にしたのは、EasyUI の部品を使う人が SVG のパスを読む場面が無いため（アイコンは `Icon` で描く）。
- src にある SVG のパスの文字列 118 個を、古い 4 つの parser と新しいものに読ませて、出す点を比べた（一時の rustc のプログラム）。vector と data の parser とは点が 7.6e-6 以内で同じ、path_icon とは `Segment` が同じ。effects の前の parser とは、円弧のある 4 個で、半円を分ける線の数が 1 本違った（形は同じ）。
- 画像は 31 ページで比べ、data-table・login・sign-up・particle-delete・evil-eye・nimbu-mirchi など動かないページは画素が同じ。

#### 2. Tailwind の影: `egpui::tailwind::ShadowSize`（`pub`）と `.tw_shadow_*()`

- `src/tailwind/mod.rs` に `ShadowSize`（`None`・`TwoXs`・`Xs`・`Sm`・`Md`・`Lg`・`Xl`・`TwoXl`）を置いた。`shadows()` は Tailwind 4 の `shadow-*` の層を `theme::shadow` で返し、`colored(color)` は各層の黒を `color` に置き換える（`shadow-<color>/N`）。`TailwindShadow` の `.tw_shadow_*()` もこれを使う。部品の外から自分の要素に Tailwind の影を付けられるので `pub` にした。`src/lib.rs` の `pub use` には足していない（`egpui::tailwind::ShadowSize` で使える）。
- 消した写し: data の `TwShadow`（`ButtonLook` の `shadow` は `ShadowSize` になった）、chart の `shadow_sm`・`shadow_lg`、chat の `shadow_xs`、interactive_timeline の `theme_shadow_xs`、date_picker の `shadow_lg`。ほかに、EasyUI のソースで Tailwind の class だと確かめた所で、影を数で書いていた 20 ほどのファイル（schedule_planner・batch_gesture_tray・product_tour・smart_comparison・notification_stack・model_picker・avatar_stack・combobox・metric_hud・code_snippet_deck・sheet・money_card・prompt_input・morphing_mega_menu など）を換えた。
- 画像は 31 ページで比べた。interactive-timeline だけ、影の alpha が 0x0d/255（0.051）から Tailwind の 0.05 になり、8 画素が 1 段階違う。prompt-input は文字入力のカーソルの点滅の時刻だけが違う（変える前どうしでも、時刻をずらすと同じ差が出る）。

#### 3. グラデーションの色を出す関数: `canvas_2d::gradient_at`（`pub(crate)`）

- `gradient_at(stops, t, mix)` は、色の stop（`(位置, 色)`。色は `Rgba` か `Hsla`）から `t` の色を出す。`Mix::Premultiplied` は CSS のように alpha を掛けてから混ぜ、`Mix::Straight` は SVG と canvas のようにそのまま混ぜる。stop を作る `rgba_stop` も置いた。
- 元にしたのは canvas_2d の前の `gradient_at`（混ぜ方を bool で受けていた）。
- 消した写し: card_canvas と showcase の `gradient_at`、vector の `color_at`（vector の中だけで使う 1 行にした）と `mix_srgb`、chart の `mix_srgb`（`motion::mix` に換えた）、rainbow_button の `gradient` の中の混ぜ方、ai_response の `sample`、not_found と wallet_card の stop を作る const fn。
- 古い関数の式を読み比べた。端の扱いと混ぜる式は同じで、違いは浮動小数点の丸めの 1 ulp ほど。card_canvas の前の関数は alpha が 0 の色を黒にしていたが、今は色を残す（alpha が 0 なので見た目は同じ）。画像は 25 ページで比べ、動かないページは画素が同じ、動くページは変える前どうしの差の幅に収まった。

#### 4. canvas の 2D の道具: `canvas_2d` に 1 つずつ（`pub(crate)`）

| 働き | 残したもの | 消した写し |
|---|---|---|
| `Math.random()` | `canvas_2d::random`（スレッドごとの `Rng`。splitmix64） | vector の `random`（xorshift64*） |
| `Math.random().toString(36)` | `canvas_2d::random_base36` | activity_feed と animated_file_upload の `random_base36` |
| mulberry32 | `canvas_2d::mulberry32` | chart の `rng`、ai_image_reveal の `Mulberry32`（同じ数を出す。テストは canvas_2d に移した） |
| 丸い点 | `canvas_2d::circle` | vector の `dot`、path_icon の `round_dot`、torque_dial の `dot`、not_found と financial_stats_card の `disc`（どれも角を丸めた quad を 1 つ塗るので、画素は同じ） |
| 楕円・角丸の四角・凸の切り抜き・塗り | `canvas_2d::ellipse`・`rounded_rect`・`signed_area`・`degenerate`・`clip_convex`・`fill_polygon`・`fill_even_odd`・`fill_clipped`・`to_point` | card_canvas の同じ名前のもの（元にした）、vector の `ellipse`・`rounded_rect`・`clip_convex`・`to_point`、not_found の `ellipse`・`rounded_rect` |
| Bézier の点 | `svg_path::cubic`・`quadratic` | card_canvas の `cubic`・`quadratic`、not_found の `quad`（どれも同じ式） |
| `#rrggbb` | `canvas_2d::hex`・`hexa` | card_canvas・chart・data の `hex`、card_canvas の `hexa`、hanging の `hex`（alpha を受ける形） |
| BMP | `canvas_2d::bmp` | avatar_stack の `square_bmp` の header を書く所（切り出す所は残した） |

- card_canvas・chart・data・hanging は、消した関数の名前を `pub(crate) use` で canvas_2d と svg_path から出し直した（card_canvas の `fill` は `fill_polygon`、hanging の `hex` は `hexa`）。ほかのセッションが編集している部品のファイルで、呼ぶ所を変えずに済むようにした。
- `clip_convex` は、vector のものから「切り口の向きを面積で決める」と「切り口が 3 点未満なら空を返す」を、card_canvas のものから「短すぎる辺を飛ばす」を取った。今の呼ぶ所はどれも 3 点以上の切り口を渡す。
- 画像は 40 ページで比べた。vector と not_found の角丸の四角は、角を 7 点から 9 点で描くようになり、evil-eye で 4 画素、nimbu-mirchi で 8 画素が違う。乱数の列は変わったが、どちらも時刻から種を取るので、見本の動きは前と同じく毎回違う。ai-agent-activity（176 画素、最大 2 段階）と story-card（25 画素、最大 3 段階）は、使う関数の式が同じなので、写した時刻のずれと見ている。

#### 5. 放射状の光を 1 回ずつ塗る: `canvas_2d::Radial` と `Scene3::radial_local`

- card_canvas の `Radial`（CSS の `radial-gradient`）を、`shrink`・`fill_clipped` とともに canvas_2d に移した。輪の形と色を返す `rings` を足し、`paint` はそれを偶奇の規則で塗る。半透明のときは、外の楕円から内の楕円を抜いた輪を 1 つずつ塗るので、各画素を 1 回だけ塗る。
- card_canvas の `Scene3` に、偶奇の規則で塗る形（`Shape::Polygons`）と、面の座標の `Radial` を輪にして貼る `radial_local` を足した。
- 換えた所（前は、半透明の円を重ねて、重なった alpha が目当ての値になるようにしていた）:
  - package_box の地面の影（`radial-gradient(closest-side, rgba(45,28,10,0.34), rgba(45,28,10,0.14) 58%, transparent 100%)`）: 16 枚の円を 32 本の輪にした。
  - package_box の紙の光（`radial-gradient(120% 80% at 20% 0%, rgba(255,255,255,0.7), transparent 60%)`）: 10 枚の円を 24 本の輪にした。
  - liquid_toggle の blob（`radialGradient`、opacity 1 から 0.75）: 縮めた blob 7 枚を、外の形から 1 つ内の形を抜いた 5 本の輪と、内側の 2 枚にした。いちばん小さい穴（半径およそ 5 device px）の縁で、GPUI が塗らない画素を残した（内の blob を 1 割大きくしても残った）ので、内側の 2 枚だけは前と同じく重ねて塗る。色はほぼ不透明（0.94 と 0.97）なので、8 bit で丸めても色相はずれない。前は `color.opacity(color.a * opacity)` で alpha を 2 回掛けていたので、`color.opacity(opacity)` にした（既定の不透明な色では同じ）。
- easyui.site（Chrome、2 倍）と比べた。明るい表示で、箱の下の角から決まった 7 点で、背景よりどれだけ暗いか: 見本 10.3・6.0・16.0・16.7・8.3・15.0・5.7、変える前 11.7・7.3・16.0・16.0・7.3・16.0・7.3、変えた後 10.0・6.3・16.7・16.7・8.0・14.0・6.3。暗い表示では、3 つとも背景との差が 1 段階ほどで見えない。紙の光は、紙の縁の 10 点で、変える前も後も見本と 0.7 段階以内。liquid-toggle は、変える前との差が 1 段階以内（533 画素）なので、見本とは比べていない。

### まとめなかったもの

- **ぼかしの写し**（card_canvas の `shadow_layers`・`soft_shadow`（Photo Box・Package Box）、package_box の封のシール、morphing_blob の `blur_layers`、not_found の 404 と X の影、financial_stats_card の光、glitch_text の文字の写し）: CSS の `filter: blur` と `box-shadow` を、形を少しずつ広げた半透明の層で写している。形が角丸の四角や文字で、楕円の輪にならず、外の形を抜く `outside` とも組み合わさっているので、今回は換えなかった。
- **GPUI の影を重ねて描く光**（auth_card、rainbow_button、prompt_input、glyph_matrix）: パスではなく GPUI の影（quad）なので、8 bit の中間の texture で色が丸められる問題は出ない。
- **すでに 1 回ずつ塗っているもの**: card_canvas の `Radial` を使う spotlight_card・reveal_card・profile_card、`canvas_2d::radial_gradient`（shooting_stars・dot_shader・ai_image_reveal・car_smoke_page_transition）、`vector::fill_radial`（thinking_orb・evil_eye・nimbu_mirchi・money_card）。
- **ファイルの中だけの `hex`・`hsla` の 1 行の関数**（50 ほど）: ほかのセッションが編集しているファイルに散らばっていて、どれも `gpui::rgb(…).into()` の 1 行なので残した。
- **not_found の `faded`**: 掛ける数を 0〜1 に切ってから掛ける。`canvas_2d::faded` は掛けた後の値を切る。ばねが 1 を越えたときに違うので残した。bookshelf・package_box・candlestick の `with_alpha` も、`Hsla::opacity`（掛ける数を切る）・`Hsla::alpha` と働きが少し違うので残した。
- **pull_to_refresh の xorshift**: 部品ごとに決まった種から f64 を出し、見本の数の動きを決めている。換えると見本の数が変わるので残した。
- **丸い端の線の描き方**（data の `paint_round_stroke`、`svg_path::stroke`、card_canvas の `stroke_round`、path_icon、vector の `stroke_round`）と、**2 つの `PathIcon`**（path_icon と data）: 線を三角形で塗って各画素を 1 回塗るもの（半透明の色用）と、線の上に円を重ねるもの（不透明の色用）があり、継ぎ目の画素が多くのページで変わる。今回は換えなかった。
- **vector の `fill_even_odd`・`stroke`**: 色の代わりに `Paint`（グラデーション）と opacity を受けるので、canvas_2d の同じ名前のものとは別にした。
- **rainbow_button の `over`**: グラデーションではなく、2 つの層を重ねる色なので残した。

### 残る違い

- interactive-timeline の影の alpha が 0.051 から 0.05 になった（上の 2）。
- evil-eye・nimbu-mirchi・not-found の角丸の四角の角が 9 点になった（上の 4）。
- path_icon の `PathIcon` は、線を途中まで描くとき（`length` が 1 未満）に円弧を弧のまま点にする。前は弦にしていた。今これを使うのは Model Picker の check（線だけ）なので、絵は変わらない。
- package_box の地面の影と紙の光が、輪で塗る形になった（上の 5。見本に近づいた）。
