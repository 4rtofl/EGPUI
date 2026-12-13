# 群 data の報告

群 data の 4 部品を作り、キーボードの操作とフォーカスの枠を EasyUI に合わせ、見た目と動きを easyui.site の見本と比べて直しました。共通の部分をまとめたあとの build でもう一度比べ、Advanced Data Table の枠のあるボタンの大きさと、4 部品の字間を直しました（「共通の部分をまとめたあとの比較」）。残る違いは主に、文が easyui.site の `body` から受け継ぐ字間（-0.011em）です。統合する側に直してほしい共通の部分は、「共通の部分への提案」の 12 です。

- ブランチ: `feat/data`（push していません）
- 確かめたこと: `AGENTS.md` の「確かめる」の 4 コマンドが通り、gallery を部品ごとのページから開いて 5 秒落ちないこと。各ページに `EGPUI_SCRIPT` で部品の上の click と Tab・Enter・Space・Escape を送り、最後まで動いて panic が無いこと。見た目と動きは、gallery の窓の画像（`EGPUI_SHOT`・`EGPUI_SCRIPT`）と、Chrome で開いた easyui.site を比べました（「見本との見た目の比較」）。引っ張る・打つといった操作とキーボードの操作は、手では試していません。Schedule Planner の操作は、動いている gallery の中で一時的なコードから操作の関数を呼んで確かめました（「決めたことと理由」の「Schedule Planner の操作は、一時的なコードで確かめた」）。

## 作ったもの

| EasyUI の名前 | slug | モジュール | 型 |
|---|---|---|---|
| Data Table | `data-table` | `src/data_table.rs` | `DataTable`, `DataTableRow`, `DataTableColumn`, `RowId`, `CellValue`, `Sort`, `SortDirection`, `ColumnAlign`, `ColumnWidth`, `Density`, `Sparkline`, `SparklineTrend`, `DeltaPill`, `GoodWhen` |
| Advanced Data Table | `advanced-data-table` | `src/advanced_data_table.rs` | `AdvancedDataTable`, `AdvancedDataTableRow`, `ColumnDef`, `FilterOption`, `ViewMode`, `ColumnAlign`, `SortDirection` |
| Schedule Planner | `schedule-planner` | `src/schedule_planner.rs` | `SchedulePlanner`, `ScheduleTask`, `ScheduleTaskColor`, `ScheduleViewMode`, `default_schedule_tasks` |
| AI Response | `ai-response` | `src/ai_response.rs` | `AIResponse`, `AIResponseHeader`, `AIResponseContent`, `AIResponseSources`, `AIResponseToolsSummary`, `AIResponseActions`, `AIResponsePart`, `AIResponseSource`, `AIResponseStatus`, `AIResponseTool`, `ToolStatus`, `Feedback`, `CodeBlock`, `safe_href` |

crate の root（`src/lib.rs` の `pub use`）には、`DataTable`, `DataTableColumn`, `DataTableRow`, `DeltaPill`, `Sparkline`, `AdvancedDataTable`, `AdvancedDataTableRow`, `ColumnDef`, `SchedulePlanner`, `ScheduleTask`, `ScheduleTaskColor`, `ScheduleViewMode`, `AIResponse`, `AIResponseSource`, `AIResponseStatus` を出しました。ほかの型はモジュールの下にあります。Data Table と Advanced Data Table は、どちらも `ColumnAlign`・`SortDirection` を持つ（EasyUI でも別の型）ので、root には出していません。

群の中だけで使う共通の部分は `src/data.rs`（crate の外には出しません）です。今の中身は次のとおりです。

- `PathIcon`・`paint_round_stroke`・`paint_fill`: EasyUI が自前で描くアイコンを、線の端と角を丸めて描く（SVG の path は `svg_path` で読む）
- `tab_button`・`button`・`ButtonLook`・`Ground`・`focus_rings`・`focus_ring_color`: Tab で止まり、押すとフォーカスを取るボタンと、キーで移ったときに出す EasyUI の `focus` の class の輪。無効なボタンは Tab で止まらない。`ButtonLook` は枠を地の箱にだけ描き、ボタンの大きさには入れないので、余白で大きさの決まるボタンは、余白に枠の 1px を足す
- `over`・`child_id`・`EASE_OUT`: 半透明の色を下の色に重ねた色、部品の id から作る子の id、群の部品が使う ease の曲線
- `NativeSelect`: ブラウザーの `<select>`。欄を押すと、欄の下に選択肢の一覧を出す。`native_arrow` で、Chrome の矢印と、一番長い選択肢の幅の欄にする

共通の部分をまとめたとき（`docs/porting/merge.md`）に、群の関数のうち次のものが共通のモジュールに移りました: `transition_color`（`motion`）、`parse_path`・`partial`（`svg_path`）、`tab_focus`（`focus::keyed_focus`）、`clicked_by`・`scroll_by_key`（`focus`）、`tabular_nums`（`tailwind`）、`TwShadow`（`tailwind::ShadowSize`）、`hex`（`canvas_2d`）、`Scrollbar`・`watch_overflow`（`scrollbar`）、`truncated`（`truncate::TruncatedText`）。

## 部品ごとの「EasyUI との違い」

### Data Table

- セルの文字は折り返さず、「…」で切る。行を GPUI の `uniform_list` で描き、どの行も 1 行目と同じ高さに並ぶため。自分で描くセルも、高さを揃える必要がある。
- `toolbar`・`emptyState`・`bulkActions` は、要素を毎フレーム作る関数で受ける。GPUI の要素は 1 度しか描けず、表は毎フレーム描くため。
- `getRowLabel`・`ariaLabel`・スクリーンリーダーへの読み上げは無い（GPUI にアクセシビリティの木が無いため）。`className` も無い。大きさと余白は、表を包む要素で付ける。
- `onRowClick` は、チェックボックスや表のほかのボタンが受けたクリックでは呼ばない。EasyUI は、セルの中の `<button>`・`<a>`・`<input>`・`<select>`・`<label>` のクリックでも呼ばない。自分で描くセルでは、そのクリックの伝わりを止める必要がある。
- 表の角丸は行を切らない（GPUI は四角にしか切れないため）。行は hover と選択のときだけ背景を持ち、見出しと最後の行が自分の角を丸める。スクロールの下端で切れた行は、角が四角のまま。
- 行は見出しの下に潜らず、見出しより下の範囲でスクロールする。そのため、見出しの 90% の背景と `backdrop-blur` から行が透けることは無い。スクロールしたときの見出しの影は、EasyUI と同じく見出しの下に描く。
- 行のスクロールバーは、easyui.site が `::-webkit-scrollbar` で付ける形を表が描く。右端の 6px（出ている間は行が 6px 狭い）に、`border` の色（つまみの上では `border-hover`）の丸いつまみと `bg` の色の溝を描き、カードの角丸で切る。つまみを引っ張るか溝を押すと行が動く。OS の、重ねて出すスクロールバーや隠す設定には従わない。
- `min-w-[560px]` と、それで狭い表が横にスクロールする動きは無い。カードに切り替わる幅（既定 640px）より狭いと、行はカードになるため。
- カードのときの並べ替えの `<select>` は、欄の下に選択肢の一覧を出す。
- `active:scale-[…]` はボタンの背景だけを縮め、文字の大きさは変えない（GPUI に `transform` が無いため）。
- hover で変わる文字の色は一度に変わる（`transition-colors` で動くのは背景の色だけ）。
- 並べ替えで動いている途中で見える範囲から出る行は、出るまで描く。`Sparkline` は、行が見える範囲に戻ったときに線を描き直す（GPUI は見える行だけを作るため）。
- 日付は UTC の `M/D/YYYY` で出す（`toLocaleDateString()` はブラウザーの地域と時間帯を使う）。並べ替えと検索は EasyUI と同じ。文字の並べ替えは、ラテン文字・数字・空白・記号では `localeCompare(…, { numeric: true, sensitivity: "base" })` と同じ順で、ほかの文字は文字コードの順。
- 表のスクロールする箱を矢印や PageDown で動かすと、一度に動く（Chrome のように滑らかには動かない）。動く量は Chrome と同じく、矢印で 40px、PageUp・PageDown で箱の高さの 87.5%。
- 文が easyui.site の `body` から受け継ぐ字間（-0.011em）は付けないので、文は 2% ほど長い。gallery の見本の題の `tracking-[-0.02em]` は `text::TrackedText` で付けた。
- `useReducedMotion` には従わない（GPUI がシステムの設定を読まないため）。

### Advanced Data Table

- EasyUI の `AdvancedDataTable` の並び（ツールバー、絞り込みの chip、表、ページ送り）だけを作った。`DataTableToolbar`・`DataTableFilters`・`DataTableContent`・`DataTablePagination` を別の順に組むことはできず、`useDataTable` も無い。それらの props は表の builder（`empty_title`・`empty_description`・`page_size_options`）にした。
- 1 ページの行はすべて描き、`uniform_list` を使わない。1 ページは多くて 50 行（EasyUI の一番大きいページの行数）で、表に自分のスクロールが無く、行の高さが違う（開いた詳細、「New」の印）ため。
- 列の幅は、ブラウザーの表の決め方（各列を一番広いセルの幅にし、余った幅をその比で分ける）で、前のフレームで測った幅から決める。中身が変わった最初のフレームは、前の中身の幅で描くことがある。
- チェックボックスと、1 ページの行数の `<select>` は、macOS の Chrome の部品の形と色で、easyui.site がページに付ける配色（暗い色のときは `color-scheme: dark`）に合わせて描く。チェックボックスは白に灰色の縁（暗い色では濃い灰色に明るい灰色の縁）で、ポインターが乗ると縁が濃く（明るく）なり、選ぶと `accent-color`（文字の色）で塗る。`<select>` は一番長い選択肢の幅で、Chrome の矢印を描く。ほかのブラウザーと OS では形が違う。`<select>` は欄の下に選択肢の一覧を出す。
- 列のメニューは一番上に描き、表の角丸で切れない。GPUI は一番上に描いた要素を Tab の順の最後に置くので、`overlay::popover_tab` で、列のボタンの次にメニューのチェックボックスが来るようにした。ただし、メニューの後ろの要素から Shift+Tab で戻ると、最後のチェックボックスではなく列のボタンに戻る。
- `whileTap={{ scale: 0.96 }}` はボタンの背景と縁だけを縮め、アイコンと文字の大きさは変えない。
- `title` のツールチップ、`aria-*`、`accentColor`（EasyUI は CSS の変数に入れるが、どこも読まない）、`priority`（EasyUI はどこも読まない）、`className` は無い。
- 題の `tracking-tight` は、字間を付けて「…」で切る `text::TrackedText` の `truncate` で描く。文が `body` から受け継ぐ字間（-0.011em）は付けないので、文は 2% ほど長い。
- `useReducedMotion` には従わない。

### Schedule Planner

- 時間の表の曜日の見出しは、スクロールする範囲の中の `sticky top-0` ではなく、時間の上の別の行にした。見た目は同じ。時間の表は、easyui.site の 6px のスクロールバー（`::-webkit-scrollbar`）を、曜日の見出しの横まで右端に描く。予定の一覧が横に並ぶとき（`xl`）、その一覧のスクロールにはスクロールバーを描かない。
- 「…」で切る題は、前のフレームの箱の幅で切る。幅が変わった最初のフレームは、前の幅で切る。
- 月の表示の週は、`grid-rows-6` ではなく、一番タスクの多い日の高さ（96px 以上）に揃える。taffy は、高さの決まらない表の `minmax(0, 1fr)` の行に高さを付けないため。
- ダイアログの Date・Start・Duration の欄は、`YYYY-MM-DD`・`HH:MM`・数を打つ文字の欄にした（GPUI に日付と時刻を選ぶ部品が無いため）。Duration は、数の欄と同じく ↑ と ↓ で 15 ずつ変わる。読めない値のときは、タスクの値を変えない。
- `scale` は背景だけに描いた。押したボタン、引っ張っている横の一覧（`agenda`）の行（`whileDrag` の 1.02）、選んだ色の見本は、背景と縁の大きさが変わり、文字の大きさは変わらない。ダイアログの `scale` 0.96 は描かない（薄く出ることと 8px 上がることは描く）。Day・Week・Month の切り替えの `layoutId` の下地は、前のフレームで測ったタブの位置へ動く。
- 時間の枠の `ring-inset` は、枠に重ねた 1px の縁にした。ダイアログの後ろはぼかさない（`backdrop-blur-xs`）。
- 週のまとめ（`week_overview`）の棒の縞は、丸い区切りごとに切った多角形で描く。
- `tracking-*` は、付いている 1 行の文（月の題、曜日、ALL DAY、横の一覧の日付、週のまとめの見出し）に `text::TrackedText` で付けた。ほかの文が `body` から受け継ぐ字間（-0.011em）は付けないので、文は 2% ほど長い。
- `title` と `aria-*` の属性、`className`、`MotionConfig` の `reducedMotion` は無い。
- framer-motion の `Reorder.Item` は、離した行が引っ張った速さを引き継いで落ち着くが、ここでは速さ 0 から落ち着く。

### AI Response

- 文字は単語ごとの箱にして、箱の間で行を折り返す。インラインのコード・リンク・太字が、それぞれの書体・大きさ・背景を持てるようにするため（GPUI の 1 つの文字の要素は、大きさが 1 つだけ）。そのため、折り返した行の頭の空白は消えず、行より長い単語ははみ出し、行の中の単語は 1 つの基準線ではなく行の縦の中央に揃う。
- リンクの下線は GPUI が引く位置に出る（`underline-offset` を指定できないため）。許さないリンクの点線の下線は実線。
- 表のセルは折り返さない。答えより広い表は横にスクロールする。列の幅は一番広いセルの比で分け、その幅は前のフレームで測る。
- リストの番号は各項目の前に文字として描き、リストの左の余白の中で右に揃える。`list-disc` の点は、Chrome が描く大きさの丸にする。どちらも項目の 1 行目の縦の真ん中に置く。
- 表とコードが横にはみ出してスクロールするとき、easyui.site の 6px のスクロールバーは描かない。
- 字間は単語の箱ごとに `text::TrackedText` で付ける（見出しの `tracking-[-0.02em]`、easyui.site が `p` に付ける -0.011em、本文の `tracking-[-0.003em]` を引用・リスト・表・インラインのコードが受け継ぐ分）。ヘッダーの題の `tracking-[-0.01em]` は、`TrackedText` の `truncate` で付ける。リンク（`TrackedText` は下線を描かない）、コードの箱、出典、ボタンには字間が無く、easyui.site より少し長い。
- 丸い印の円錐のグラデーションは 120 の扇形で描く。内側の輪は 1px の縁。
- 「Thinking」の光る文字は 1 文字ずつ色を変える。各文字が、動くグラデーションの、その文字の真ん中の位置の色になる（GPUI に `background-clip: text` が無いため）。
- `active:scale` はボタンの背景と、アイコンだけのボタンのアイコンを縮める。文字の大きさは変えない。
- コードの `:focus-visible` の outline は、コードの箱の `overflow-hidden` で上の辺だけが残るので、その辺として描く。コードを ← と → で動かすと、40px ずつ一度に動く（Chrome のように滑らかには動かない）。
- 横にスクロールする表は Tab で止まらない。Chrome 130 から、中に止まる要素の無いスクロールする箱にも Tab で止まるが、EasyUI の表には `tabIndex` が無く、ブラウザーによって動きが違うため。
- リンクは `cx.open_url` で開く。`title` のツールチップ、`aria-*`、`sourceType`（EasyUI はどこにも出さない）、`className` は無い。
- `useReducedMotion` には従わない。

## 見本との見た目の比較

この節は、共通の部分をまとめる前の build での比較です。今の形は「共通の部分をまとめたあとの比較」にあります。

比べ方: gallery の窓を `EGPUI_SHOT`・`EGPUI_SCRIPT` で写し、easyui.site を Chrome で開いて見本の欄を gallery と同じ 916px に広げ、`getBoundingClientRect()`・`getComputedStyle()` の数と、画像の画素の位置を比べました。暗い色と明るい色の両方で比べました。動きは、easyui.site を `prefers-reduced-motion` を差し替えた tab で開き、押してから毎フレームの値を記録して、gallery の `motion` のばねの式の値と比べました。gallery の画像は、押してから 150ms 以内に写すと押す前の形が写ることがあるので、途中の形は 1 か所だけ画像でも比べ、あとは終わりの形を画像で比べました。

### Data Table

- 同じだったこと: 検索欄、見出しの行と行の高さ、足元の行、「Show more」の文字、選んだ行と hover の色、Sparkline の色、明るい色の表示。
- 直したこと:
  - easyui.site は `index.css` で、スクロールする箱すべてに 6px のスクロールバー（溝は `bg`、つまみは `border` で丸い端、つまみの上では `border-hover`）を出す。行の右端にこのスクロールバーを描き、出ている間は行を 6px 狭くした。つまみの長さは見本と同じ約 338px。
  - 列の幅が grid の `minmax(0, 1.8fr)` の比になっていなかった（flex の basis 0 に、セルの左右の余白 24px が足されていた）。セルを余白の無い列の箱に入れた。Revenue と Orders の列の右端が見本と 1px 以内で合った（直す前は 8px と 4.6px 左にあった）。
- 動き: 並べ替えで行が動く様子を、見本で毎フレーム測った。gallery の `Spring::from_duration(0.55, 0.04)`（ソースと同じ値）は、8ms ほどのずれの中で見本と 0.03 以内で合う。
- 残る違い: 無し（「EasyUI との違い」に書いたものを除く）。

### Advanced Data Table

- 同じだったこと: ツールバー、絞り込みの行、行の高さ、列の位置、開いた詳細の欄の高さ 192px、明るい色の表示。
- 直したこと:
  - gallery のページを、見本と同じく `mx-auto` で中央に置いた。
  - チェックボックスと select を、easyui.site が暗い色のときに `<html>` に付ける `color-scheme: dark` の Chrome の色にした（地 #3b3b3b、縁 #858585、ポインターが乗ると #acacac。明るい色では白、#767676、#4f4f4f）。select は一番長い選択肢の幅にし、Chrome の矢印を描いた。大きさは見本と同じ 49.5 × 27.5px。
  - 表のチェックボックスを、Chrome が置くのと同じ 20.5px の行の上端に置いた。見出しの行が見本と同じ 48.5px になった。
  - 「Reset」が出ると、絞り込みの chip の間が詰まっていた。taffy 0.9 は、auto の margin が行の余りの幅を取ると、その行の `gap` を置かない。「Reset」を、余りの幅を取って右に寄せる箱に入れた。
  - 枠のあるチェックボックスと select の輪を、`focus::outline_with_border` で枠の外に描いた。
- 動き: 詳細の欄の高さ（0 → 192px）と矢印の回転（0 → 90°）を、見本で毎フレーム測った。高さは、ソースと同じばね（stiffness 300、damping 32、mass 0.6）で、16ms ほどのずれの中で合う。矢印も同じばねで、見本では高さより 1 フレームほど遅れて回り出す。
- 残る違い: 題の `tracking-tight`（GPUI に字間の指定が無い）。チェックボックスと select は macOS の Chrome の形で描くので、ほかのブラウザーの見た目とは違う。

### Schedule Planner

- 同じだったこと: 週の表示の時刻の表、タスクの枠の色とグラデーション、曜日の見出し、横の一覧、明るい色の表示。
- 直したこと:
  - 時刻の表の右端に、曜日の見出しの横まで 6px のスクロールバーを描き、列を 6px 狭くした。
  - タスクの題に「…」が付かなかった。GPUI は折り返さない文を、最初に並べるときに渡された幅で切り、flex で幅の決まる箱では `truncate` の「…」を付けない。前のフレームの幅で並べる `data::truncated` にした（週の枠、月の帯、横の一覧）。見本と同じ「Tree qns c…」になった。
  - 月の表示で週が重なっていた。taffy 0.9 は、高さの決まらない表の `minmax(0, 1fr)` の行に高さを付けない。週を、一番タスクの多い日の高さ（見本と同じ 130.25px）に揃えた。
  - ツールバーのボタンの間が 1px しかなく、右端も 48px 内側で終わっていた（見出しの `mr-auto` で、taffy が `gap` を置かない）。見出しが余りの幅を取るようにし、見本と同じ 12px の間にした。
  - 枠のある箱（追加のボタン、ダイアログの欄、Cancel、完了の丸、前の日のボタン）の輪を枠の外に描いた。
- 動き: Day・Week・Month の選んだ印が動く様子を、見本で毎フレーム測った。gallery の `Spring::SNAPPY`（stiffness 380、damping 30、mass 0.5）を 1 フレーム（17ms）ずらすと 0.03 以内で合う。
- 残る違い: ボタンの文字の字間が無いので、ツールバーのボタンの位置が数 px 違う。

### AI Response

- 同じだったこと: 上の状態の切り替えの行、見出しと本文の大きさと色、引用、コードの箱、出典の一覧、下のボタン、明るい色の表示。
- 直したこと:
  - gallery のページを中央に置いた（見本は `max-w-2xl mx-auto`）。
  - 「Used 3 tools」と「Sources」のボタンが幅いっぱいに広がっていた。外の要素を flex にして、中身の幅（`inline-flex`）にした。
  - `ring-1` を spread の影で描いていた所（インラインのコード、エラーの箱、表、コードの箱、ツールのボタン）を、枠の線で描くようにした。GPUI の影は、半透明の地の下も塗るため。
  - 箇条書きの点を、Chrome が描く丸（直径 5.5px、行の縦の真ん中）にした。前は `•` の文字で、見本より小さかった。
- 動き: 「Used 3 tools」を押して一覧が開く高さ（0 → 92.3px）を、見本で毎フレーム測った。gallery の `Spring::from_duration(0.4, 0.)`（ソースの `{ type: "spring", duration: 0.4, bounce: 0 }`）を 16ms 遅らせると 0.02 以内で合う。gallery の画像でも、106ms で 60px 前後（見本 58.3px）、終わりで 92.5px（見本 92.3px）だった。
- 残る違い: 字間（`p` の -0.011em、h3 の -0.02em）が無いので、1 行に入る文字が少なく、1 段落目の「motion」が次の行に回る。「Used 3 tools」のボタンも 2px 広い。表とコードが横にはみ出したときのスクロールバーは描かない（easyui.site の見本では、はみ出さない）。

## 共通の部分をまとめたあとの比較

`feat/easyui-all` の 63deb53（4 つのセッションが共通の部分をまとめたあと）で、もう一度比べました。

比べ方: gallery の欄（980px、`min-h 440`・`p-8` の真ん中に中身の幅で置く形）と、easyui.site の Preview の欄を JS で 980px にしたものを、欄の左上からの位置で比べました。暗い表示と明るい表示の両方です。動きは、easyui.site を `prefers-reduced-motion` を差し替えた tab で開いて毎フレーム記録し、gallery は一時的なコード（commit していません）で押した時刻と各フレームの値を書き出して、ばねの式と比べました。この間、ほかの群の build で load average が 50〜77 になり、gallery が描く間が 65〜130ms 空いて、押して 120ms の画像が 260ms ほどの形になったためです。

字間の扱い: 元のコードの `tracking-*` を 1 行の文に `text::TrackedText` で付け、AI Response の本文は単語の箱を `TrackedText` にして、`p` の -0.011em も付けました。ほかの文が `body` と `p` から受け継ぐ字間は、merge-text と同じく付けていません（`src/lib.rs` の doc）。取り消し線と下線の付く文は、`TrackedText` が線を描かないので、字間を付けられません。「…」で切る題の 2 つ（Advanced Data Table と AI Response のヘッダー）は、統合する側が `TrackedText::truncate` を足したあと（`0d02144`）に字間を付けました。

### Data Table

- 同じだったこと: 題・説明・検索欄・表・列・足元の行の位置と大きさ、暗い・明るい表示の色、スクロールバー。並べ替えの動き: Revenue の降順から Orders を押すと、見本も gallery も、出ていく行が同じ位置で 0.15 秒で消え、入る行が止まった位置に出て、両方に入る行が動く。動く行（Bamboo Shelf、341 → 906.9px）を見本で毎フレーム測り、gallery の `Spring::from_duration(0.55, 0.04)` と 8〜16ms のずれの中で 0.03 以内で合った。
- 直したこと: gallery のページの題「Top products」に `tracking-[-0.02em]` を付けた。
- 残る違いと理由: 説明の文とセルの文が `body`・`p` から受け継ぐ字間が無く、説明の文は見本より 10px ほど長い。

### Advanced Data Table

- 同じだったこと: カードの位置（欄の上から 56px）と幅 896px、題・検索欄・列・行の位置（2px 以内）、行の高さ 51px、暗い・明るい表示の色、行を選んだ形、列のメニューの位置と大きさ（718〜908px、117〜302px）、grid の表示。詳細の欄: gallery の中の値は、押してから 8ms で 0、88ms で 0.48、153ms で 0.757 で、ばねの式（stiffness 300、damping 32、mass 0.6）と合う。終わりの高さも前と同じ。
- 直したこと: `ButtonLook` は枠を地の箱にだけ描くので、余白で大きさの決まるボタンが枠の分だけ小さかった。Export・Delete（見本 26px、gallery 24px）、ページ送り（見本 28px、gallery 26px）、Clear filters の余白に枠の 1px を足した。選んだときの帯が見本と同じ 48px（前は 46px）、カードの高さが見本と同じ 486px になった。題「Component Registry」に `tracking-tight` を `TrackedText::truncate` で付け、題の幅が見本の 128.02px に対して 128.03px になった（前は 134.3px）。
- 残る違いと理由: 文が `body` から受け継ぐ字間が無い。

### Schedule Planner

- 同じだったこと: 週の表示の位置と色（暗い・明るい）、時刻の表のスクロールバー、「…」で切る題、Month の表示（週の高さを含む）、横の一覧の行（高さ 57px 前後、間 63px で 0.5px 以内）、週のまとめ。表示のタブの下地（`layout::animate_bounds` に換わった所）: gallery の中の値は、動き出したフレームから `Spring::SNAPPY` の式と 0.0014 以内で合う。
- 直したこと: `tracking-*` の付いた 1 行の文（月の題 -0.025em、曜日 0.06em、ALL DAY 0.05em、横の一覧の日付と週のまとめの見出し -0.025em）を `TrackedText` で描いた。月の題が見本と同じ 53.5〜197px、「SUN」が 109〜134px になった。
- 残る違いと理由: ツールバーのボタンが見本より 6px ほど左にある。ボタンの文が `body` から受け継ぐ字間が無く、ボタンが広いため。

### AI Response

- 同じだったこと: 状態の切り替えの行、カード、ヘッダー、見出し、引用、コードの箱、リスト、出典、下のボタンの位置（暗い・明るい）。道具の一覧を開いた形（行の間 30.6px）。動きのコード（`motion::animate_from` と `Spring::from_duration(0.4, 0.)`）は前に比べたときと同じで、`motion::animate` も変わっていない。
- 直したこと: 本文の字間を、見本と同じ px で単語の箱ごとに付けた（見出し -0.02em、段落 -0.1595px、引用・リスト・表・インラインのコード -0.0435px）。1 段落目の折り返しが見本と同じになり（1 行目に「motion」が入る）、見出し・引用・リストの行の幅が見本と合った。ヘッダーの題「Assistant」に `tracking-[-0.01em]` を `TrackedText::truncate` で付け、幅が見本の 56.05px に対して 56.07px、右の「Claude 3.7 Sonnet」までが見本の 66.05px に対して 66.5px になった（画像は 0.5px 刻みで測った）。
- 残る違いと理由: リンクの文（下線を親の要素で引くので `TrackedText` にできない）、コードの箱、出典の題と説明、ボタンには字間が無く、出典の説明は見本より 14px 長い。

## 決めたことと理由

- **Data Table は `uniform_list` で描き、Advanced Data Table はページの行をすべて描く**: Data Table は「Show more」で行がいくらでも増えるので、見える行だけを作る `uniform_list` にした。代わりに、セルの文字を折り返せない。Advanced Data Table はページで 50 行までに区切られ、行の高さも違うので、ふつうの要素で並べた。
- **Tailwind の `sm:`・`xl:` は窓の幅で分けた**: GPUI にメディアクエリが無いので、`window.viewport_size()` の幅で分けた（`sm` は 640px、`xl` は 1280px）。Data Table のカードへの切り替えだけは、窓ではなく表の幅を `card_breakpoint`（既定 640px）と比べる。
- **Schedule Planner の時間の枠のクリックは、easyui.site の動きのままにした**: easyui.site で時間の枠を動かさずにクリックすると、そのタスクの値が入ったまま、題が「Schedule task」で Delete ボタンの無いダイアログが開く。枠の `pointerup` が編集のダイアログを開いたあと、同じクリックが日の列に伝わって新しいタスクのダイアログに変え、開いているダイアログは最初の欄の値を保つため。Chrome で easyui.site を開いて確かめた（12:30 の「Tree revn」で、Start 12:30、Duration 105 の欄が出た）。GPUI のクリックの伝わり方でも同じ順に起きるので、その結果を写した。保存すると、編集ではなく同じ値の新しいタスクが足される。同じ日の列の中で枠を動かして離したときも、クリックが列に伝わり、新しいタスクのダイアログが開く（これはコードから読んだ動きで、サイトでは試していない）。
- **Schedule Planner の操作は、一時的なコードで確かめた**: gallery を開いた直後に、0.4 秒おきに操作の関数を呼ぶ一時的なコードを入れ、25 秒動かして書き出した（gallery が最初のフレームを描くまで数秒かかる回があったため）。枠の移動（4px までは動かない、日をまたぐ、15 分刻み）、下端での伸ばし、押しただけのときのダイアログ、保存・空の題での保存（何も起きない）・編集・削除、横の一覧の並べ替え（行の真ん中を過ぎると時間の枠が入れ替わる、離すと spring で落ち着く）、Day・Week・Month の切り替えと前・次・Today が、元のコードの値どおりに変わることを書き出して確かめた。そのとき、Day・Week・Month の下地の位置が 9px ずれていたのを見つけて直した（下の提案 1 と同じ原因）。確かめたコードは消してから commit した。

- **キーのクリックは、群の `tab_button` で止める**: GPUI は、フォーカスのある要素のクリックの処理を、Enter か Space を離したときに呼ぶ。`tab_button` は、離す前に `focus::accepts_click` で、そのキーをこの要素の上で押したかを見て、違えばクリックを止める（ダイアログを閉じた Enter で、フォーカスの戻ったボタンを押さないため）。群のボタンは、どれも `tab_button` を通る。
- **`<select>` は、押してフォーカスが来たときも輪を出す**: Chrome で easyui.site の Data Table と Advanced Data Table の `<select>` を押すと、`:focus-visible` が true になり、輪が出た。チェックボックスとボタンは、押しても `:focus-visible` が false だった。そのため群の `NativeSelect` は、文字の欄と同じく、フォーカスがあれば輪を出す。
- **Data Table の表のスクロールする箱は、見出しの前で Tab が止まる**: EasyUI では、見出しと行を入れたスクロールする箱が `tabIndex={0}` を持つ。そのため、見出しと行を包む要素にフォーカスを持たせた。箱の外側の `overflow-hidden` で、`:focus-visible` の outline は下の辺だけが残る（下に足元の行があるとき）ので、その辺だけを描く。

## 共通の部分への提案

統合する側で直してほしい点です。群の中では直していません。1〜4 と 6〜11 は、共通の部分をまとめたとき（`docs/porting/merge.md`）に済みました。13 は、`text::TrackedText::truncate` として済みました（`4650dfe`・`0d02144`）。5 は、`test-support` を足さないと決まりました。12 は、写し方の変更（`5673638` まで）のあとも、load average が高いときに押してすぐの画像が遅い形になります。

1. **`pressable::measure` の canvas に `top_0()`・`left_0()` を**: `absolute()` で位置を付けない子は、GPUI（taffy）では親の左上ではなく、親の余白の内側の流れの位置に置かれる。`size_full()` で大きさは合うが、測った `origin` が親の余白の分ずれる。`liquid_ripple_button` と `magnetic_button` が測った位置を使っている。群の中では、測った位置を使う canvas（Schedule Planner と、群の `NativeSelect`）を直した。`NativeSelect` は、直す前は欄の右端の 12px ほどを押すと一覧が閉じていた。大きさだけを使う canvas は、そのままにした。
2. **CSS の色の transition を `motion` へ**: `data::transition_color` は、状態が変わったときに今の色から次の色へ、`motion::mix_css` で混ぜながら動かす。`motion::animate` は `motion::mix` で混ぜるので、CSS の `transition-colors` を写すほかの群も使える。
3. **`vector::parse_path` に円弧（`A`）を**: `data::parse_path` は `A` を含むすべての命令を読む。`vector` に足せば、群のアイコンの読み方を 1 つにできる。
4. **Tailwind の `tabular-nums` と `shadow-*` を `tailwind` か `theme` へ**: `data::tabular_nums`（数字を同じ幅にする font の機能 `tnum`）と `data::TwShadow`（`shadow-xs`・`shadow-sm`・`shadow-xl` の値）は、ほかの群も使う値。
5. **操作のテストのために `gpui` の `test-support` を**: GPUI の `TestAppContext` があれば、押す・引っ張る操作をテストで確かめられる。この Mac では、`--offline` で `gpui/test-support` を有効にすると、`Cargo.lock` に無い依存が要って build できなかった。統合する側で dev-dependencies に足すかを決めてほしい。
6. **リンクとチェックボックスのキーを `focus` へ**: ブラウザーでは、`<a href>` は Enter だけで、`<input type="checkbox">` は Space だけで押せる。GPUI はどちらのキーでもクリックの処理を呼ぶので、群は `data::clicked_by(event, KeyboardButton::Enter)` で分けている。ほかの群のリンクとチェックボックスにも要る。
7. **キーでスクロールする関数を `focus` へ**: `data::scroll_by_key` は、`tabIndex={0}` のスクロールする箱を、Chrome と同じ量だけキーで動かす（矢印で 40px、PageUp・PageDown で箱の 87.5%、Home・End で端、Space で 1 画面）。GPUI はフォーカスのあるスクロールする箱をキーで動かさないので、ほかの群の `tabIndex={0}` の箱にも要る。
8. **`overlay::popover_tab` を `focus` へ**: 群 overlays のモジュールの関数だが、群 data の Advanced Data Table も、一番上に描くメニューの Tab の順を直すのに使っている。`deferred` で描くメニューを持つ部品の共通の処理として、`focus` に置くとよい。
9. **`data::Scrollbar` を共通へ**: easyui.site は、スクロールする箱すべてに `::-webkit-scrollbar` で 6px のスクロールバーを出す。群 inputs の Combobox も自分で描いている。溝とつまみの色、つまみの長さ（箱の高さ²÷中身の高さ、6px 以上）、引っ張る・溝を押す操作、角丸で切る処理を、1 つにできる。
10. **`data::truncated` を共通へ**: GPUI 0.2.2 の折り返さない文は、最初に並べるときに渡された幅で切るので、flex で幅の決まる箱では `truncate()` の「…」が付かない。`truncated` は前のフレームで測った幅で並べ直す。ほかの群の「…」で切る文にも要る。
11. **`AGENTS.md` の「GPUI 0.2.2 に無いもの」の表に足す**: (a) taffy 0.9 は、auto の margin（`mr-auto`・`ml-auto`）が行の余りの幅を取ると、その行の `gap` を置かずに並べる。余りの幅を取る `flex_grow` の箱で写す。(b) 高さの決まらない grid の `grid_rows(n)`（`minmax(0, 1fr)`）の行は高さが 0 になり、中身が重なる。(c) `minmax(0, fr)` の列を flex の basis 0 で写すと、各列の左右の余白が basis に足されて比がずれる。セルを余白の無い列の箱に入れる。
12. **`examples/gallery/shot.rs` の画像**: 78742bb でも、写した画像が真っ白になったことが 1 回、全体が薄い灰色を重ねた色になったことが 1 回あった。写し直すと直った。また、`click` のあと 150ms 以内に写すと、押す前の形が写ることがあった。

13. **`truncate::TruncatedText` に字間を**: 「…」で切る文に `tracking-*` を付けられない。Advanced Data Table の題（`tracking-tight`）と AI Response のヘッダーの題（`tracking-[-0.01em]`）がこれで字間を持たない。`TruncatedText` が `text::TrackedLine` で並べて切れば、両方を付けられる。

## commit

- `ee07841` Data Table を作る
- `9aa4834` Advanced Data Table を作る
- `8cd63e1` AI Response を作る
- `a8d0d7e` Schedule Planner を作る（群の `ButtonLook` に影の指定を足した変更を含む）
- `739a633` 群の select が欄の枠を左上から測るようにする
- `f306c9a` 群のボタンが、キーで移ったときだけフォーカスの枠を出すようにする
- `8b698ab` Data Table のキーボードの操作とフォーカスの枠を EasyUI に合わせる
- `1e187cf` Advanced Data Table のキーボードの操作とフォーカスの枠を EasyUI に合わせる
- `bf32c5f` Schedule Planner のフォーカスの枠を、キーで移ったときだけ出すようにする
- `6f7086e` AI Response のキーボードの操作とフォーカスの枠を EasyUI に合わせる
- `b121b60` Data Table の行に easyui.site のスクロールバーを描く
- `533e1ba` Schedule Planner の見た目を easyui.site の見本に合わせる
- `5d4186f` Advanced Data Table の見た目を easyui.site の見本に合わせる
- `642b8de` AI Response の見た目を easyui.site の見本に合わせる
- `f012448` Schedule Planner のツールバーのボタンの間を見本と同じ 12px にする
- `9642bbb` Advanced Data Table の絞り込みの行の間を、Reset が出ても詰めないようにする
- `58a72c4` Data Table の列の幅を grid の minmax(0, fr) と同じ比で分ける
- `3081cf6` Data Table の見本の題に tracking-[-0.02em] を付ける
- `c41e391` Advanced Data Table の枠のあるボタンを見本と同じ大きさにする
- `a1616d1` Schedule Planner の tracking-* を text::TrackedText で描く
- `4636eed` Advanced Data Table の doc に、題の字間を付けない理由を書く
- `6693c3a` AI Response の本文に見本と同じ字間を付ける
- `60562de` Data Table の doc に、body の字間を付けないことを書く
- `b079c36` 群 data の報告に、共通の部分をまとめたあとの比較を足す
- `8858e5b` Advanced Data Table の題に tracking-tight を付ける
- `19beb0f` AI Response のヘッダーの題に tracking-[-0.01em] を付ける
