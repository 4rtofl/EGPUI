<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group booking

OTP Card, Ticket Booking and Agenda Card, which were added by an update of EasyUI (`bffca39` → `7b8ea60`), were made with GPUI 0.3.0. There is one commit per component (branch `feat/booking`). The content of the gallery pages was matched to `docs/detail/demos/items/<slug>.demo.tsx`.

The shared parts such as `motion`, `icon`, `theme`, `TextInput`, `scrollbar` and the gallery's `main.rs` and `shot.rs` were not changed (`b76285a`, which fixed the gallery's captures, was merged in as instructed).

## Types by component, and differences from EasyUI

In all 3 components, `prefers-reduced-motion` is not read, and `className`, `style` and the other attributes of the div are not offered.

### OTP Card (`otp-card`)

Types: `OtpCard` (`Entity`), `OtpCardStatus` and `OtpCardTheme`

- `value` is changed with `set_value`, and `status` with `set_status`. Unlike React's `value`, the digits in the fields change even if the parent does not pass a new value.
- `on_complete` returns a `Task<bool>` of whether the code was right. An EasyUI `Promise` that fails corresponds to `false`.
- The fields are `TextInput`s side by side, not an `OTPInput`. The fields of `OTPInput` cannot take a color each, a 1.5px border or a hover border.
- The vertical position of the digits on the sphere goes in whole pixels of the display. The glow of the sphere is drawn with 40 rings, and the digits that lie across the rim are drawn cut into strips 1px high.
- The `scale: [1, 1.07, 1]` of a field that has been given a digit was not made. A framer-motion spring moves from the first value to the last, so the fields do not move on easyui.site either.
- The color of the title is the `text_primary` of the card's own theme (light or dark). On easyui.site, a card with `theme="light"` on a dark page has a title about as light as the card, which cannot be read.

### Ticket Booking (`ticket-booking`)

Types: `TicketBooking`, `TicketSeat`, `TicketSeatStatus`, `TicketSelectionMode`, `TicketBookingSummary`, `TicketLegendLabels` and `TicketBookingTheme`

- `on_book` returns a `Task<gpui::Result<()>>`. An error corresponds to a `Promise` that fails.
- While a button is pressed, only its box shrinks; the text and icon in it do not (the seat numbers do shrink). EasyUI's seats also have a CSS `transition` on `transform`, which slows the motion of the spring. Here only the spring moves them.
- The text of the pill that appears over the seats is drawn, while it comes and goes, as text of its size at that moment.
- The color of the title is the same as in OTP Card.
- `TicketSeat::tier` is not shown on screen. EasyUI also uses it only for screen readers.

### Agenda Card (`agenda-card`)

Types: `AgendaCard` (`Entity`), `AgendaEvent` and `AgendaCardTheme`; function `default_agenda_events`

- When `events` is passed, the events change only when the parent passes them with `set_events`.
- `<input type="time">` was made a text input of `HH:MM` (24-hour). ↑ and ↓ step the hours or the minutes, whichever the cursor is in. It does not open a list of times. Text that cannot be read as a time is treated the same as an empty field.
- While the view of the date comes and goes, and while the date's box is pressed, only the box shrinks; the text in it does not.
- The card in the light theme was made opaque white. EasyUI has 95% white and a blur of the background. GPUI's shadows also fill the inside of the box, so they would show through if it were half-transparent.
- "Remove", "Add" and the ring of the selected color follow the card's `theme`. In EasyUI they follow the theme of the page, so "Add" turns white in a card with `theme="light"` on a dark page.
- `IconName` does not have `MapPin` of `lucide`, so the same lines were drawn inside the module.

## Suggestions for the integrator

1. Adding `map-pin` to `IconName` would let `MAP_PIN` in `src/agenda_card.rs` be removed.
2. The doc of `Tween::ease_in_out` says that a framer-motion transition with only a `duration` is `easeInOut`. Measured on easyui.site, OTP Card's `transition={{ duration: 0.16 }}` was `easeOut`. Only this one place was measured, so for other components it is better to measure before deciding.
3. `canvas_2d::Radial` paints circles over each other when the colors are opaque. Used on a rounded box, the half-transparent pixels of the edge pile up and the corners become jagged. For the date's box of Agenda Card, the glow was made into one image and drawn with `paint_image`.
4. Adding a color and a border width for each field, Home and End, and the input of several characters to `OTPInput` would let the fields of OTP Card be made with it.
5. `examples/gallery/shot.rs` passes 0 to `timer` when the drawing does not finish within the time of one frame. GPUI's `timer` ends without waiting when it is given 0, so work started with `cx.spawn` does not run during a `wait`. When the load on the Mac was high (load average 24), an image was captured in which "Booking..." of Ticket Booking had not ended after 2.5 seconds. With a copy that waits at least 1ms, it went on to the confirmation (`.timer(next.saturating_duration_since(now).max(Duration::from_millis(1)))`).
6. When Ticket Booking on easyui.site is opened directly in the dark theme, the seats appear in the colors of the light theme. When comparing with the demo, removing `dark` from `<html>` once and putting it back gives the right colors.

## What was checked

- The 4 commands in "Checking" of `AGENTS.md` pass.
- The pages of the 3 components were run for 5 seconds with `EGPUI_SCRIPT="wait 5000"`, and it was checked that they do not crash and that the log is empty.
- Images in the dark theme and the light theme were compared with the demos on easyui.site for size, color and spacing.
- Images after presses, hover and key operations were looked at.
  - OTP Card: typing, a right code and a wrong code
  - Ticket Booking: choosing seats and the number of tickets, booking in progress, confirmation, failure and choosing the seats again
  - Agenda Card: switching between the 4 views, completing and deleting an event, input errors, the scrollbar and the Tab ring
- Uses that are not on the gallery pages were laid out in a temporary example and looked at in images (the example was deleted).
  - OTP Card: `disabled` and `paused` with `theme` set to light, and `status` set to error
  - Ticket Booking: the parent holding `selected_seats` and `ticket_count`, seats with different prices, `show_confirmation(false)`, and no `on_book`
  - Agenda Card: no events, `theme` set to light, `show_add_button(false)`, `glow_color` and `max_visible_events`
- The tests are 6 for OTP Card (typing, pasting, checking again and so on), 3 for Ticket Booking (groups of seats, the displayed text and the reference number) and 4 for Agenda Card (the color of the glow, reading times, completed events and adding an event).
- For the layout at window widths below 640px, only the initial screen was captured in a window 620px wide, and it was seen not to break. It was not compared with easyui.site.

## What was not checked

- The layout below 640px, and the images of the uses above where the parent holds the values, were not compared with easyui.site.
- For `events` of Agenda Card, only an image with no events passed was looked at. Images after changing them with `set_events` were not looked at.
- Nothing was run on anything other than macOS.
