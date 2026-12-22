# 群 booking の報告

EasyUI の更新（`bffca39` → `7b8ea60`）で増えた OTP Card・Ticket Booking・Agenda Card を、GPUI 0.3.0 で作りました。部品ごとに 1 つの commit があります（ブランチ `feat/booking`）。gallery のページの中身は `docs/detail/demos/items/<slug>.demo.tsx` に合わせました。

`motion`・`icon`・`theme`・`TextInput`・`scrollbar`・gallery の `main.rs` と `shot.rs` などの共通の部分は変えていません（gallery の撮影を直した `b76285a` は、指示を受けて取り込みました）。

## 部品ごとの型と、EasyUI との違い

3 部品とも、`prefers-reduced-motion` は読まず、`className`・`style` などの div の属性は作っていません。

### OTP Card（`otp-card`）

型: `OtpCard`（`Entity`）・`OtpCardStatus`・`OtpCardTheme`

- `value` は `set_value`、`status` は `set_status` で変えます。React の `value` と違い、親が新しい値を渡さなくても欄の数字は変わります。
- `on_complete` は、合っていたかどうかの `Task<bool>` を返します。EasyUI の `Promise` が失敗した場合は `false` に当たります。
- 欄は `OTPInput` を使わず、`TextInput` を並べました。`OTPInput` の欄には、欄ごとの色・1.5px の枠・hover の枠を付けられません。
- 球の数字は、縦の位置が画面の 1 画素ごとになります。球の光は 40 本の輪で描き、縁に掛かる数字は高さ 1px の帯に切って描きます。
- 数字を入れた欄の `scale: [1, 1.07, 1]` は作っていません。framer-motion のばねは最初の値から最後の値へ動くので、easyui.site でも欄は動きません。
- 題の色は、カードの表示（明るい・暗い）の `text_primary` です。easyui.site では、暗いページに `theme="light"` のカードを置くと、題がカードと同じくらい明るくなり読めません。

### Ticket Booking（`ticket-booking`）

型: `TicketBooking`・`TicketSeat`・`TicketSeatStatus`・`TicketSelectionMode`・`TicketBookingSummary`・`TicketLegendLabels`・`TicketBookingTheme`

- `on_book` は `Task<gpui::Result<()>>` を返します。エラーは、`Promise` の失敗に当たります。
- 押している間のボタンは箱だけが縮み、中の字とアイコンは縮みません（席の番号は縮みます）。EasyUI の席は CSS の `transition` も `transform` に掛かっていて、ばねの動きが遅くなります。ここではばねだけで動かします。
- 席の上に出る吹き出しの字は、出入りの間、その時の大きさの字で描きます。
- 題の色は OTP Card と同じです。
- `TicketSeat::tier` は画面に出しません。EasyUI でも読み上げにだけ使っています。

### Agenda Card（`agenda-card`）

型: `AgendaCard`（`Entity`）・`AgendaEvent`・`AgendaCardTheme`、関数 `default_agenda_events`

- `events` を渡すと、予定は親が `set_events` で渡したときだけ変わります。
- `<input type="time">` は `HH:MM`（24 時間）の文字入力にしました。↑ と ↓ は、カーソルのある時か分を動かします。時刻の一覧は開きません。時刻として読めない文字は、空と同じに扱います。
- 日付の画面が出入りする間と、日付の箱を押している間は、箱だけが縮み、中の字は縮みません。
- 明るい表示のカードは、不透明の白にしました。EasyUI は白の 95% と背景のぼかしです。GPUI の影は箱の内側も塗るので、半透明にすると透けて見えます。
- 「Remove」・「Add」・選んだ色の輪は、カードの `theme` に従います。EasyUI ではページの表示に従うので、暗いページに `theme="light"` のカードを置くと「Add」が白くなります。
- `lucide` の `MapPin` は `IconName` に無いので、同じ線をモジュールの中で描きました。

## 統合する側への提案

1. `IconName` に `map-pin` を足すと、`src/agenda_card.rs` の `MAP_PIN` を消せます。
2. `Tween::ease_in_out` の doc は、framer-motion の `duration` だけの transition を `easeInOut` と書いています。OTP Card の `transition={{ duration: 0.16 }}` を easyui.site で測ると `easeOut` でした。測ったのはこの 1 か所なので、ほかの部品では測ってから決めるのがよいです。
3. `canvas_2d::Radial` は、不透明の色だと円を重ねて塗ります。角丸の箱に使うと、縁の半透明の画素が重なって角がぎざつきます。Agenda Card の日付の箱は、光を 1 枚の画像にして `paint_image` で描きました。
4. `OTPInput` に、欄ごとの色と枠の幅・Home と End・複数の文字の入力を足すと、OTP Card の欄をそれで作れます。
5. `examples/gallery/shot.rs` は、描画が 1 フレームの時間に間に合わないと、`timer` に 0 を渡します。GPUI の `timer` は 0 なら待たずに終わるので、`wait` の間、`cx.spawn` した処理が動きません。Mac の負荷が高いとき（load average 24）、Ticket Booking の「Booking...」が 2.5 秒たっても終わらない画像が撮れました。待つ時間を最低 1ms にした写しでは、確定まで進みました（`.timer(next.saturating_duration_since(now).max(Duration::from_millis(1)))`）。
6. easyui.site の Ticket Booking は、暗い表示で直接開くと、席が明るい表示の色のまま出ます。見本と比べるときは、`<html>` の `dark` を一度外して付け直すと正しい色になります。

## 確かめたこと

- `AGENTS.md`「確かめる」の 4 つのコマンドが通ります。
- 3 部品のページを `EGPUI_SCRIPT="wait 5000"` で 5 秒動かし、落ちないことと、ログが空なことを確かめました。
- 暗い表示と明るい表示の画像を、easyui.site の見本と、大きさ・色・余白で比べました。
- 押す・hover・キーの操作のあとの画像を見ました。
  - OTP Card: 入力・正しいとき・違うとき
  - Ticket Booking: 席と枚数の選択・予約中・確定・失敗・席の選び直し
  - Agenda Card: 4 つの画面の切り替え・予定の完了と削除・入力の誤り・スクロールバー・Tab の輪
- gallery のページに無い使い方は、一時の example で並べて画像を見ました（example は消しました）。
  - OTP Card: `theme` が明るい表示で `disabled`・`paused`、`status` がエラー
  - Ticket Booking: 親が `selected_seats` と `ticket_count` を持つ使い方、値段の違う席、`show_confirmation(false)`、`on_book` なし
  - Agenda Card: 予定が空、`theme` が明るい表示、`show_add_button(false)`、`glow_color`、`max_visible_events`
- テストは、OTP Card 6 件（入力・貼り付け・確かめ直しなど）、Ticket Booking 3 件（席の組・表示の文・参照番号）、Agenda Card 4 件（光の色・時刻の読み取り・完了した予定・予定の追加）です。
- 窓の幅が 640px 未満の形は、幅 620px の窓で初めの画面だけを写し、崩れないことを見ました。easyui.site とは比べていません。

## 確かめていないこと

- 640px 未満の形と、上の「親が値を持つ使い方」の画像は、easyui.site と比べていません。
- Agenda Card の `events` は、空の予定を渡した画像だけを見ました。`set_events` で変えたあとの画像は見ていません。
- macOS 以外では動かしていません。
