# 群 data の報告

群 data の 4 部品を作り、キーボードの操作とフォーカスの枠を EasyUI に合わせました。統合する側に直してほしい共通の部分は、「共通の部分への提案」の 8 点です。

- ブランチ: `feat/data`（push していません）
- 確かめたこと: `AGENTS.md` の「確かめる」の 4 コマンドが通り、gallery を部品ごとのページから開いて 5 秒（12 秒でも）落ちないこと。画面を撮れないので、見た目と、押す・引っ張る・打つといった操作は手で試していません。Schedule Planner だけは、動いている gallery の中で一時的なコードから操作の関数を呼び、タスクと表示の状態が変わることを確かめました（「決めたことと理由」の「Schedule Planner の操作は、一時的なコードで確かめた」）。キーボードの操作も、画面を撮れないので手で試していません。

## 作ったもの

| EasyUI の名前 | slug | モジュール | 型 |
|---|---|---|---|
| Data Table | `data-table` | `src/data_table.rs` | `DataTable`, `DataTableRow`, `DataTableColumn`, `RowId`, `CellValue`, `Sort`, `SortDirection`, `ColumnAlign`, `ColumnWidth`, `Density`, `Sparkline`, `SparklineTrend`, `DeltaPill`, `GoodWhen` |
| Advanced Data Table | `advanced-data-table` | `src/advanced_data_table.rs` | `AdvancedDataTable`, `AdvancedDataTableRow`, `ColumnDef`, `FilterOption`, `ViewMode`, `ColumnAlign`, `SortDirection` |
| Schedule Planner | `schedule-planner` | `src/schedule_planner.rs` | `SchedulePlanner`, `ScheduleTask`, `ScheduleTaskColor`, `ScheduleViewMode`, `default_schedule_tasks` |
| AI Response | `ai-response` | `src/ai_response.rs` | `AIResponse`, `AIResponseHeader`, `AIResponseContent`, `AIResponseSources`, `AIResponseToolsSummary`, `AIResponseActions`, `AIResponsePart`, `AIResponseSource`, `AIResponseStatus`, `AIResponseTool`, `ToolStatus`, `Feedback`, `CodeBlock`, `safe_href` |

crate の root（`src/lib.rs` の `pub use`）には、`DataTable`, `DataTableColumn`, `DataTableRow`, `DeltaPill`, `Sparkline`, `AdvancedDataTable`, `AdvancedDataTableRow`, `ColumnDef`, `SchedulePlanner`, `ScheduleTask`, `ScheduleTaskColor`, `ScheduleViewMode`, `AIResponse`, `AIResponseSource`, `AIResponseStatus` を出しました。ほかの型はモジュールの下にあります。Data Table と Advanced Data Table は、どちらも `ColumnAlign`・`SortDirection` を持つ（EasyUI でも別の型）ので、root には出していません。

群の中だけで使う共通の部分は `src/data.rs`（crate の外には出しません）です。中身は次のとおりです。

- `transition_color`: 状態が変わったときに、今の色から次の色へ CSS の transition の混ぜ方（`motion::mix_css`）で動かす
- `parse_path`・`PathIcon`・`paint_round_stroke`・`partial`: SVG の path（円弧の `A` も含む）を読み、EasyUI が自前で描くアイコンを、線の端と角を丸めて描く
- `tab_focus`・`tab_button`・`button`・`ButtonLook`・`focus_rings`: Tab で止まり、押すとフォーカスを取るボタンと、キーで移ったときに出す EasyUI の `focus` の class の輪。無効なボタンは Tab で止まらない
- `clicked_by`: キーで押したクリックが、Enter か Space のどちらかで押したものかを見る。リンク（Enter だけ）とチェックボックス（Space だけ）に使う
- `scroll_by_key`: `tabIndex={0}` のスクロールする箱を、フォーカスがあるときに矢印・PageUp・PageDown・Home・End・Space で動かす
- `tabular_nums`・`over`・`hex`・`TwShadow`: Tailwind の `tabular-nums`、半透明の色を下の色に重ねた色、`0xRRGGBB` の色、Tailwind v4 の `shadow-xs`・`shadow-sm`・`shadow-xl`
- `NativeSelect`: ブラウザーの `<select>`。欄を押すと、欄の下に選択肢の一覧を出す

## 部品ごとの「EasyUI との違い」

### Data Table

- セルの文字は折り返さず、「…」で切る。行を GPUI の `uniform_list` で描き、どの行も 1 行目と同じ高さに並ぶため。自分で描くセルも、高さを揃える必要がある。
- `toolbar`・`emptyState`・`bulkActions` は、要素を毎フレーム作る関数で受ける。GPUI の要素は 1 度しか描けず、表は毎フレーム描くため。
- `getRowLabel`・`ariaLabel`・スクリーンリーダーへの読み上げは無い（GPUI にアクセシビリティの木が無いため）。`className` も無い。大きさと余白は、表を包む要素で付ける。
- `onRowClick` は、チェックボックスや表のほかのボタンが受けたクリックでは呼ばない。EasyUI は、セルの中の `<button>`・`<a>`・`<input>`・`<select>`・`<label>` のクリックでも呼ばない。自分で描くセルでは、そのクリックの伝わりを止める必要がある。
- 表の角丸は行を切らない（GPUI は四角にしか切れないため）。行は hover と選択のときだけ背景を持ち、見出しと最後の行が自分の角を丸める。スクロールの下端で切れた行は、角が四角のまま。
- 行は見出しの下に潜らず、見出しより下の範囲でスクロールする。そのため、見出しの 90% の背景と `backdrop-blur` から行が透けることは無い。スクロールしたときの見出しの影は、EasyUI と同じく見出しの下に描く。
- `min-w-[560px]` と、それで狭い表が横にスクロールする動きは無い。カードに切り替わる幅（既定 640px）より狭いと、行はカードになるため。
- カードのときの並べ替えの `<select>` は、欄の下に選択肢の一覧を出す。
- `active:scale-[…]` はボタンの背景だけを縮め、文字の大きさは変えない（GPUI に `transform` が無いため）。
- hover で変わる文字の色は一度に変わる（`transition-colors` で動くのは背景の色だけ）。
- 並べ替えで動いている途中で見える範囲から出る行は、出るまで描く。`Sparkline` は、行が見える範囲に戻ったときに線を描き直す（GPUI は見える行だけを作るため）。
- 日付は UTC の `M/D/YYYY` で出す（`toLocaleDateString()` はブラウザーの地域と時間帯を使う）。並べ替えと検索は EasyUI と同じ。文字の並べ替えは、ラテン文字・数字・空白・記号では `localeCompare(…, { numeric: true, sensitivity: "base" })` と同じ順で、ほかの文字は文字コードの順。
- 表のスクロールする箱を矢印や PageDown で動かすと、一度に動く（Chrome のように滑らかには動かない）。動く量は Chrome と同じく、矢印で 40px、PageUp・PageDown で箱の高さの 87.5%。
- `useReducedMotion` には従わない（GPUI がシステムの設定を読まないため）。

### Advanced Data Table

- EasyUI の `AdvancedDataTable` の並び（ツールバー、絞り込みの chip、表、ページ送り）だけを作った。`DataTableToolbar`・`DataTableFilters`・`DataTableContent`・`DataTablePagination` を別の順に組むことはできず、`useDataTable` も無い。それらの props は表の builder（`empty_title`・`empty_description`・`page_size_options`）にした。
- 1 ページの行はすべて描き、`uniform_list` を使わない。1 ページは多くて 50 行（EasyUI の一番大きいページの行数）で、表に自分のスクロールが無く、行の高さが違う（開いた詳細、「New」の印）ため。
- 列の幅は、ブラウザーの表の決め方（各列を一番広いセルの幅にし、余った幅をその比で分ける）で、前のフレームで測った幅から決める。中身が変わった最初のフレームは、前の中身の幅で描くことがある。
- チェックボックスと、1 ページの行数の `<select>` は、ブラウザーの明るい表示の部品のように描く（EasyUI が `color-scheme` を指定していないため）。チェックボックスは白に灰色の縁で、選ぶと `accent-color`（文字の色）で塗る。`<select>` は欄の下に選択肢の一覧を出す。
- 列のメニューは一番上に描き、表の角丸で切れない。GPUI は一番上に描いた要素を Tab の順の最後に置くので、`overlay::popover_tab` で、列のボタンの次にメニューのチェックボックスが来るようにした。ただし、メニューの後ろの要素から Shift+Tab で戻ると、最後のチェックボックスではなく列のボタンに戻る。
- `whileTap={{ scale: 0.96 }}` はボタンの背景と縁だけを縮め、アイコンと文字の大きさは変えない。
- `title` のツールチップ、`aria-*`、`accentColor`（EasyUI は CSS の変数に入れるが、どこも読まない）、`priority`（EasyUI はどこも読まない）、`className` は無い。
- 題の `tracking-tight` は無い（GPUI に字間の指定が無いため）。
- `useReducedMotion` には従わない。

### Schedule Planner

- 時間の表の曜日の見出しは、スクロールする範囲の中の `sticky top-0` ではなく、時間の上の別の行にした。見た目は同じ。スクロールする範囲にスクロールバーは出ない。
- ダイアログの Date・Start・Duration の欄は、`YYYY-MM-DD`・`HH:MM`・数を打つ文字の欄にした（GPUI に日付と時刻を選ぶ部品が無いため）。Duration は、数の欄と同じく ↑ と ↓ で 15 ずつ変わる。読めない値のときは、タスクの値を変えない。
- `scale` は背景だけに描いた。押したボタン、引っ張っている横の一覧（`agenda`）の行（`whileDrag` の 1.02）、選んだ色の見本は、背景と縁の大きさが変わり、文字の大きさは変わらない。ダイアログの `scale` 0.96 は描かない（薄く出ることと 8px 上がることは描く）。Day・Week・Month の切り替えの `layoutId` の下地は、前のフレームで測ったタブの位置へ動く。
- 時間の枠の `ring-inset` は、枠に重ねた 1px の縁にした。ダイアログの後ろはぼかさない（`backdrop-blur-xs`）。
- 週のまとめ（`week_overview`）の棒の縞は、丸い区切りごとに切った多角形で描く。
- `tracking-*`、`title` と `aria-*` の属性、`className`、`MotionConfig` の `reducedMotion` は無い。
- framer-motion の `Reorder.Item` は、離した行が引っ張った速さを引き継いで落ち着くが、ここでは速さ 0 から落ち着く。

### AI Response

- 文字は単語ごとの箱にして、箱の間で行を折り返す。インラインのコード・リンク・太字が、それぞれの書体・大きさ・背景を持てるようにするため（GPUI の 1 つの文字の要素は、大きさが 1 つだけ）。そのため、折り返した行の頭の空白は消えず、行より長い単語ははみ出し、行の中の単語は 1 つの基準線ではなく行の縦の中央に揃う。
- リンクの下線は GPUI が引く位置に出る（`underline-offset` を指定できないため）。許さないリンクの点線の下線は実線。
- 表のセルは折り返さない。答えより広い表は横にスクロールする。列の幅は一番広いセルの比で分け、その幅は前のフレームで測る。
- リストの印（`•` か番号）は、各項目の前に文字として描き、リストの左の余白の中で右に揃える。
- 丸い印の円錐のグラデーションは 120 の扇形で描く。内側の輪は 1px の縁。
- 「Thinking」の光る文字は 1 文字ずつ色を変える。各文字が、動くグラデーションの、その文字の真ん中の位置の色になる（GPUI に `background-clip: text` が無いため）。
- `active:scale` はボタンの背景と、アイコンだけのボタンのアイコンを縮める。文字の大きさは変えない。
- コードの `:focus-visible` の outline は、コードの箱の `overflow-hidden` で上の辺だけが残るので、その辺として描く。コードを ← と → で動かすと、40px ずつ一度に動く（Chrome のように滑らかには動かない）。
- 横にスクロールする表は Tab で止まらない。Chrome 130 から、中に止まる要素の無いスクロールする箱にも Tab で止まるが、EasyUI の表には `tabIndex` が無く、ブラウザーによって動きが違うため。
- リンクは `cx.open_url` で開く。`title` のツールチップ、`aria-*`、`sourceType`（EasyUI はどこにも出さない）、`className`、字間（`tracking-*`）は無い。
- `useReducedMotion` には従わない。

## 決めたことと理由

- **Data Table は `uniform_list` で描き、Advanced Data Table はページの行をすべて描く**: Data Table は「Show more」で行がいくらでも増えるので、見える行だけを作る `uniform_list` にした。代わりに、セルの文字を折り返せない。Advanced Data Table はページで 50 行までに区切られ、行の高さも違うので、ふつうの要素で並べた。
- **Tailwind の `sm:`・`xl:` は窓の幅で分けた**: GPUI にメディアクエリが無いので、`window.viewport_size()` の幅で分けた（`sm` は 640px、`xl` は 1280px）。Data Table のカードへの切り替えだけは、窓ではなく表の幅を `card_breakpoint`（既定 640px）と比べる。
- **Schedule Planner の時間の枠のクリックは、easyui.site の動きのままにした**: easyui.site で時間の枠を動かさずにクリックすると、そのタスクの値が入ったまま、題が「Schedule task」で Delete ボタンの無いダイアログが開く。枠の `pointerup` が編集のダイアログを開いたあと、同じクリックが日の列に伝わって新しいタスクのダイアログに変え、開いているダイアログは最初の欄の値を保つため。Chrome で easyui.site を開いて確かめた（12:30 の「Tree revn」で、Start 12:30、Duration 105 の欄が出た）。GPUI のクリックの伝わり方でも同じ順に起きるので、その結果を写した。保存すると、編集ではなく同じ値の新しいタスクが足される。同じ日の列の中で枠を動かして離したときも、クリックが列に伝わり、新しいタスクのダイアログが開く（これはコードから読んだ動きで、サイトでは試していない）。
- **Schedule Planner の操作は、一時的なコードで確かめた**: gallery を開いた直後に、0.4 秒おきに操作の関数を呼ぶ一時的なコードを入れ、25 秒動かして書き出した（gallery が最初のフレームを描くまで数秒かかる回があったため）。枠の移動（4px までは動かない、日をまたぐ、15 分刻み）、下端での伸ばし、押しただけのときのダイアログ、保存・空の題での保存（何も起きない）・編集・削除、横の一覧の並べ替え（行の真ん中を過ぎると時間の枠が入れ替わる、離すと spring で落ち着く）、Day・Week・Month の切り替えと前・次・Today が、元のコードの値どおりに変わることを書き出して確かめた。そのとき、Day・Week・Month の下地の位置が 9px ずれていたのを見つけて直した（下の提案 1 と同じ原因）。確かめたコードは消してから commit した。

- **キーのクリックは、群の `tab_button` で止める**: GPUI は、フォーカスのある要素のクリックの処理を、Enter か Space を離したときに呼ぶ。`tab_button` は、離す前に `focus::accepts_click` で、そのキーをこの要素の上で押したかを見て、違えばクリックを止める（ダイアログを閉じた Enter で、フォーカスの戻ったボタンを押さないため）。群のボタンは、どれも `tab_button` を通る。
- **`<select>` は、押してフォーカスが来たときも輪を出す**: Chrome で easyui.site の Data Table と Advanced Data Table の `<select>` を押すと、`:focus-visible` が true になり、輪が出た。チェックボックスとボタンは、押しても `:focus-visible` が false だった。そのため群の `NativeSelect` は、文字の欄と同じく、フォーカスがあれば輪を出す。
- **Data Table の表のスクロールする箱は、見出しの前で Tab が止まる**: EasyUI では、見出しと行を入れたスクロールする箱が `tabIndex={0}` を持つ。そのため、見出しと行を包む要素にフォーカスを持たせた。箱の外側の `overflow-hidden` で、`:focus-visible` の outline は下の辺だけが残る（下に足元の行があるとき）ので、その辺だけを描く。

## 共通の部分への提案

統合する側で直してほしい点です。群の中では直していません。

1. **`pressable::measure` の canvas に `top_0()`・`left_0()` を**: `absolute()` で位置を付けない子は、GPUI（taffy）では親の左上ではなく、親の余白の内側の流れの位置に置かれる。`size_full()` で大きさは合うが、測った `origin` が親の余白の分ずれる。`liquid_ripple_button` と `magnetic_button` が測った位置を使っている。群の中では、測った位置を使う canvas（Schedule Planner と、群の `NativeSelect`）を直した。`NativeSelect` は、直す前は欄の右端の 12px ほどを押すと一覧が閉じていた。大きさだけを使う canvas は、そのままにした。
2. **CSS の色の transition を `motion` へ**: `data::transition_color` は、状態が変わったときに今の色から次の色へ、`motion::mix_css` で混ぜながら動かす。`motion::animate` は `motion::mix` で混ぜるので、CSS の `transition-colors` を写すほかの群も使える。
3. **`vector::parse_path` に円弧（`A`）を**: `data::parse_path` は `A` を含むすべての命令を読む。`vector` に足せば、群のアイコンの読み方を 1 つにできる。
4. **Tailwind の `tabular-nums` と `shadow-*` を `tailwind` か `theme` へ**: `data::tabular_nums`（数字を同じ幅にする font の機能 `tnum`）と `data::TwShadow`（`shadow-xs`・`shadow-sm`・`shadow-xl` の値）は、ほかの群も使う値。
5. **操作のテストのために `gpui` の `test-support` を**: GPUI の `TestAppContext` があれば、押す・引っ張る操作をテストで確かめられる。この Mac では、`--offline` で `gpui/test-support` を有効にすると、`Cargo.lock` に無い依存が要って build できなかった。統合する側で dev-dependencies に足すかを決めてほしい。
6. **リンクとチェックボックスのキーを `focus` へ**: ブラウザーでは、`<a href>` は Enter だけで、`<input type="checkbox">` は Space だけで押せる。GPUI はどちらのキーでもクリックの処理を呼ぶので、群は `data::clicked_by(event, KeyboardButton::Enter)` で分けている。ほかの群のリンクとチェックボックスにも要る。
7. **キーでスクロールする関数を `focus` へ**: `data::scroll_by_key` は、`tabIndex={0}` のスクロールする箱を、Chrome と同じ量だけキーで動かす（矢印で 40px、PageUp・PageDown で箱の 87.5%、Home・End で端、Space で 1 画面）。GPUI はフォーカスのあるスクロールする箱をキーで動かさないので、ほかの群の `tabIndex={0}` の箱にも要る。
8. **`overlay::popover_tab` を `focus` へ**: 群 overlays のモジュールの関数だが、群 data の Advanced Data Table も、一番上に描くメニューの Tab の順を直すのに使っている。`deferred` で描くメニューを持つ部品の共通の処理として、`focus` に置くとよい。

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
