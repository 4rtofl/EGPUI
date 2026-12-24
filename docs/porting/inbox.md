# 群 inbox の報告

EasyUI の commit `7b8ea60` で増えた部品のうち、Waitlist Card・Inbox Pulse・Crystal Prompt の 3 個を GPUI 0.3.0 で作りました（ブランチ `feat/inbox`）。3 個とも文字入力を持つので、`Entity`（`Render`）です。gallery のページは、easyui.site の部品のページで動く見本（`demos/items/<slug>.demo.tsx`）と同じ中身です。

| 部品 | ファイル | 主な型 |
|---|---|---|
| Waitlist Card | `src/waitlist_card.rs` | `WaitlistCard`・`WaitlistCardTheme`・`WaitlistFormValues` |
| Inbox Pulse | `src/inbox_pulse/`（`mod.rs`・`data.rs`・`dial.rs`） | `InboxPulse`・`InboxPulseLayout`・`InboxPulseViewData` と、中身の型（`InboxHourMetric`・`InboxWaitingThread`・`InboxSavedDay`・`InboxCommandAction`・`InboxAutomationItem` など） |
| Crystal Prompt | `src/crystal_prompt/`（`mod.rs`・`crystals.rs`） | `CrystalPrompt`・`CrystalPromptModel`・`CrystalPromptPalette`・`CrystalPromptTheme`・`CrystalPromptSubmit` |

## EasyUI との違い

3 個に共通すること:

- easyui.site の `body` の字間（-0.011em）は付けていません。文字の幅が少し広くなります（Crystal Prompt の「Auto」のボタンは、見本の幅 71.8px に対して 72.5px ほど）。
- ボタンは、Enter を離したときに押されます（ブラウザーは押したとき）。
- `className`・`aria-*`・`role` と、`prefers-reduced-motion` の扱いは省きました。

### Waitlist Card

- `onSubmit` の Promise は `Task<Result<()>>` にしました。エラーで終わると「Something went wrong. Please try again.」が出ます。
- ストラップとリボンは path から描きます。リボンの `drop-shadow` は、ぼかしたリボンの画像です。リボンが 0.6° 回る間も、影は動きません。
- 送信のボタンの `scale` は、地の大きさと文字の大きさを変えて写しました。

### Inbox Pulse

- 24 時間の円のグラフは `canvas` に描き、pointer のある時刻は角度から求めます。
- 2 枚のカードは、部品の幅が 580px 以上のとき横に並びます。幅は描いたときに測るので、狭い場所に置くと最初の 1 フレームだけ横に並びます。
- `automations` を親が持つときは、`set_automations` で渡します。
- 行の `title` は、ブラウザーの表示の代わりに EGPUI の tooltip で出します。

### Crystal Prompt

- 文字は部品が持ちます。親は `value` で読み、`set_value` で書き、`on_change` で変化を受けます（`value` を親が持つ形は作っていません）。`listening` と `model` は、親が持つことも部品に任せることもできます。
- `onSubmit` は `Task<Result<()>>` を返します。エラーで終わると、文字と添付が欄に戻ります。
- 添付はファイルの path で持ち、種類は拡張子から決めます。ファイルを選ぶ画面は `accept` で絞れないので、合わないファイルは選んだあとで断ります。コピーしたファイルは貼り付けで添付できます。スクリーンショットのようにファイルでない画像は、path が無いので添付できません。
- 格子の四角は quad で描きます。GPUI は quad の端を画面の画素にそろえるので、画素の途中にある端は、薄い quad を重ねて描きます。
- `backdrop-blur-*` は省きました。ボタンと添付のチップの地は、後ろを 5〜15% 通します。そこには、下にある格子の色を上半分と下半分で平均した色を敷きます。
- モデルの一覧の `scale`（0.97）は省き、透明度と縦の移動だけを写しました。
- モデルの一覧で Tab を押すと、一覧を閉じて次の要素へ移ります。EasyUI では、閉じる途中の一覧の中へフォーカスが移り、一覧と一緒に消えます。
- 入力欄が `maxHeight` を超えると、スクロールバーを出さずにスクロールします（`TextInput` にスクロールバーが無いため）。

## 共通の部分への提案

変えずに残した点です。

- `Tween::ease_in_out` の doc は「transition が `duration` だけのときは `easeInOut`」と書いています。easyui.site で Waitlist Card の動きを 1 フレームずつ測ると、`duration` だけの transition は `easeOut` で動いていました。この 3 個では `Easing::EASE_OUT` を使いました。
- `IconName` に無い lucide のアイコンを、部品の中に path で書いています。`AlarmClock`・`Calendar`・`Flame`・`Pencil`・`TextAlignStart`（Inbox Pulse）、`Mic`・`MicOff`・`FileCodeCorner`・`FileSpreadsheet`（Crystal Prompt）です。
- `Zap` は、easyui.site が使う lucide の版で形が変わっています。`IconName::Zap` は前の形です。
- `accept` の判定とファイルの大きさの表示が、`prompt_input`・`animated_file_upload`・`crystal_prompt` にそれぞれあります。
- Prompt Input の doc には、GPUI のクリップボードはファイルを渡さないとあります。GPUI 0.3.0 は `ClipboardEntry::ExternalPaths` で path を渡すので、Crystal Prompt と同じ方法で貼り付けを付けられます。
- 下線を文字から離して引く（`underline-offset-*`）関数が無いので、`waitlist_card.rs` の `underlined` で描いています。
- GPUI は影を要素の内側にも塗るので、地が半透明の要素や `opacity` を掛けた要素では、内側が暗くなります。Crystal Prompt の使えない状態では、`outer_shadows` で外側だけに描きました。Prompt Input の `PromptFrame` も、使えない状態で影と `opacity` を一緒に使っているので、同じことが起きるはずです（画像では見ていません）。
- `on_hover` は、キーを押すと外れたものとして呼ばれます（GPUI 0.3.0）。文字を打つ間も hover を保つ部品は、`hover_listener_mode(HoverListenerMode::InputModalityIndependent)` を付けます。

`shot.rs` で気付いたこと（指示どおり、直していません）:

- 手順を流している間、部品の timer と `cx.spawn` の続きが動かないことがあります。Crystal Prompt のページで 500ms ごとの timer を動かすと、4.7 秒の手順が終わるまで 1 回も動きませんでした（debug build、load average 15〜24）。`wait` は、1 フレームの描画が画面の 1 フレーム（8.3ms）より長くかかると、次の待ち時間が 0 になります。GPUI の `timer(0)` はすぐに終わるので、main thread がほかの task を動かす間がありません。`EGPUI_SCRIPT="wait 5000"` で確かめても、timer のあとの動きは通らないことになります。描画が遅れたときも、1 フレームごとに短い時間（1ms など）を待つようにすると動くはずです。
- `key enter` は、GPUI の `dispatch_keystroke` で送られます。この関数は、部品がキーの伝わりを止めないと改行の文字も入力欄に入れるので、Enter で送信する複数行の欄に改行が残ることがあります。macOS の実際のキー入力では、Enter は文字ではなく命令として届くので、改行は入らないはずです（GPUI のソースを読んだだけで、実際のキーでは試していません）。

## 確かめたこと

- `AGENTS.md`「確かめる」の 4 つのコマンドが通ります。
- 3 個の gallery のページを `EGPUI_SCRIPT="wait 5000"` で動かし、落ちないことと、ログに panic が無いことを見ました。
- 暗い表示と明るい表示の画像と、押す・hover・キーの操作のあとの画像を撮り、easyui.site の見本と大きさ・色・余白を比べました。
- Crystal Prompt の格子は、元の `drawCrystalField` を JavaScript で動かした結果と、四角の数・大きさ・色の合計が一致します（test に残しました）。
- Inbox Pulse の switch と、待ち時間の棒が 0 から伸びる動きは、途中の形も画像で見ました。
- 見本では出ない状態は、gallery のページを一時的に書き換えて画像を撮り、元に戻しました。Crystal Prompt では、添付・上限のエラー・長い文・`streaming`・`disabled`・`palette`・`theme`・`paused`・ファイルを重ねたときの覆いです。
- Crystal Prompt の貼り付け（文字とファイル）・Escape・送信の失敗で文字と添付が戻ること・エラーが 4 秒で消えることは、一時的な test で確かめ、消しました。

## 確かめていないこと

- Finder からファイルを重ねて落とす操作と、ファイルを選ぶ画面。どちらも窓を画面に出さないと試せません。
- 窓の幅が 640px より狭いときの寸法（gallery の窓は 1200px）。
- 日本語入力（IME）で変換している間の Enter。
- Inbox Pulse の行の tooltip。
