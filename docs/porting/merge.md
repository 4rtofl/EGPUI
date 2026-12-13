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
