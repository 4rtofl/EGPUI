<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group charts

The 12 components of group charts were built on the branch `feat/charts`. Each component has its own commit (nothing was pushed).

- What was checked: that the four commands of "Checking" in `AGENTS.md` (`cargo fmt --all`, `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`, `cargo test --locked --features gpui/runtime_shaders` and `cargo build --example gallery --features gpui/runtime_shaders`) pass; and that each of the 12 gallery pages, opened one at a time with `./target/debug/examples/gallery <slug>`, keeps running for 5 seconds with no panic in the log
- Content of the gallery pages: as the integration session asked, it follows `src/components/docs/detail/demos/items/<slug>.demo.tsx`
- For the look, the values of the original code were copied, and the demos on easyui.site were then compared side by side with images of the gallery's window ("Visual comparison with the demo")

## Focus and keys

The elements that can take the focus in the browser were put in the Tab order in the same order as the original, the focus rings were drawn as the original classes say, and the original `onKeyDown`, `onFocus` and `onBlur` were copied.

- Tab stops: the charts (`<svg tabIndex={0}>`, the `<div tabIndex={0}>` of Stat Card, the plot of Candlestick) and every `<button>` and `<a href>`. In the range switch of Traffic Card, only the selected button is in the order, as in the original (`tabIndex={on ? 0 : -1}`), and the arrows move the selection and the focus. The plot of Candlestick leaves the order when it cannot be shown (loading, error, no data), and takes the focus on a click (`tabIndex={-1}`). The charts of Traffic Card and Interactive Area Chart take the focus only while the original shows its `<svg>` (2 or more points, and once the width is known)
- Focus ring: the rule of `index.css` (2px of `indicator_active`, 2px outside; a component's `outline-none` does not remove it) and the component's `focus-visible:ring-*` (the `focus` of `chart-primitives` is 2px of neutral-400/70, white/40 in the dark theme; the charts are neutral-400/60 and white/30) are drawn with `chart::focus_outlines`. The name buttons of Metric HUD are `focus-ring` (1px of `accent_ring`, 1px outside)
- When the ring appears: when the focus came by Tab, and when a key is pressed on an element that has the focus. In Chrome, a chart that took the focus by a click also becomes `:focus-visible` when an arrow or another key is pressed (it was checked on easyui.site's Bar Chart that there is no ring after a click and that it appears when → is pressed). The charts' key handling calls `focus::focus_from_key` to do the same (`chart::key_pressed`)
- `onBlur`: when the focus leaves a chart, the chosen point is cleared. The legend of Donut Chart and the breakdown of Earnings show the item of the row that has the focus, and clear it when the focus leaves (`onFocus`, `onBlur`). This is copied by comparing, on each draw, whether there is focus with the previous frame (`chart::blurred`)
- For Enter and Space on a button, GPUI calls `on_click`. The "Charts by TradingView" link of Candlestick opens with Enter only
- Where the ring looks different from what the original code says: in Stat Card, the `boxShadow` in the original `style` overrides `ring` and `focus-visible:ring-2`, so there is only the page's ring. The `ring-inset` of Candlestick's plot is painted under the background of lightweight-charts (`surface`) and cannot be seen (checked on easyui.site), so only the page's ring is drawn. Both look the same as the original
- The `ToggleChip` on the gallery's Candlestick page was also made a button that is a Tab stop

## Components

The components' types are `pub use`d directly under `egpui`. The end of each module's doc has the same "Differences from EasyUI", written in English.

### Activity Heatmap (`activity-heatmap`)

- Types: `ActivityHeatmap`, `HeatDay`, `HeatmapMode` and `WeekStart` (`src/activity_heatmap.rs`)
- Differences from EasyUI
  - The SVG cells are drawn on `canvas`. The CSS entrance (`cj-cell`: growing from 0.4 times and fading in) is computed each frame from the time passed since the first draw. Cells added later by a wider layout appear without it
  - Dates are `YYYY-MM-DD` strings (there is no type that corresponds to JavaScript's `Date`). With neither `end_date` nor data, the last day is today in UTC (EasyUI takes the date in the device's local time zone)
  - `role="img"`, `ariaLabel`, the live region for screen readers and `className` were left out (GPUI 0.2.2 has no accessibility tree)
  - `prefers-reduced-motion` is not read. The motion is turned off with `ActivityHeatmap::animated`

### Bar Chart (`bar-chart`)

- Types: `BarChart`, `BarChartVariant`, `BarDatum` and `BarSeries` (`src/bar_chart.rs`)
- Differences from EasyUI
  - The SVG is drawn on `canvas`. The bars are the same shape (a path with its upper corners rounded by two quadratic curves), and the axis labels are text drawn at the same positions
  - The table for screen readers, `role="img"`, `ariaLabel`, the legend's `aria-pressed` and `className` were left out
  - The bars change from the entrance tween to springs at 1.2 seconds (or, if the last bar finishes growing later than that, at that time). This is because `egpui::motion` starts a motion over when its transition changes; framer-motion does not start over
  - `prefers-reduced-motion` is not read. The motion is turned off with `BarChart::animated`

### Candlestick Chart (`candlestick-chart`)

- Types: `CandlestickChart`, `CandlestickChartTheme`, `CandlestickBar`, `CandlestickTime` and `CandlestickTimeframe`. Functions `candlestick_chart::sample_candlestick_data` and `candlestick_chart::default_candlestick_timeframes` (`src/candlestick_chart/`; `data.rs` holds reading the data and the dates, `scale.rs` the axis arithmetic of lightweight-charts)
- Differences from EasyUI
  - EasyUI draws with TradingView's lightweight-charts. Here it is drawn on `canvas` with the same look and the same arithmetic: a price axis as wide as its values, a 26px time axis, 10px labels, the bar spacing and the room of 4 bars on the right, a price range fitted to the visible bars (with EasyUI's margins of 0.08 and 0.26, and 0.76 and 0.02 for the volume), the spacing of the price and time ticks, the widths of the candles and the volume columns, the dotted line of the last value, the dashed lines of the previous close and the crosshair, and the axis labels. The interactions are the ones EasyUI turns on: the wheel zooms around the pointer's position, dragging the plot moves it, dragging the time axis changes the spacing, and a double click on the time axis goes back to the first spacing
  - Of lightweight-charts, kinetic scrolling, touch and pinch, moving overlapping axis labels apart (`alignLabels`) and the error display for a chart that could not be created are not included (here, creating it does not fail)
  - `theme: Auto` follows `cx.theme().is_dark()` (GPUI has no `.dark` class to look for)
  - There is no `locale`. Prices, volumes and dates are written as in `en-US`
  - For times given as strings, `YYYY-MM-DD` and ISO 8601 dates and times are read (`Date.parse` reads more forms)
  - The sizes are those from `sm:` up (`px-5`, the 28px price, the volume in the readout)
  - The letter spacing of the price (-0.03em), the ticker (0.04em) and the exchange (0.08em) was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added)
  - The icons (reset, chart, alert, refresh) are drawn on `canvas`, and their line ends are square (GPUI 0.2.2 cannot set the shape of line ends). The inner ring of the range buttons is a border laid over the button
  - The row of range buttons does not scroll sideways
  - `aria-*`, `role`, the help text, the announcements for screen readers, the table for screen readers, `ariaLabel` and `className` were left out
  - The demo's data (`SAMPLE_CANDLESTICK_DATA`) was checked to be the same, in all 420 bars, as the values from running the original code in Node

### Donut Chart (`donut-chart`)

- Types: `DonutChart`, `DonutChartVariant` and `DonutDatum` (`src/donut_chart.rs`)
- Differences from EasyUI
  - The SVG arcs are drawn on `canvas` by filling the outlines of the same round-ended lines
  - The `tracking-[-0.03em]` of the center value was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added)
  - `role="img"`, `ariaLabel`, the legend's `aria-pressed` and `className` were left out
  - It is drawn from the second frame, when the width is known (React measures before the first paint)
  - `prefers-reduced-motion` is not read. The motion is turned off with `DonutChart::animated`

### Earnings (`earnings`)

- Types: `Earnings`, `EarningsPeriod`, `EarningsSource` and `EarningsPayout`. Constant `earnings::SOURCE_COLORS`, function `earnings::resample` (`src/earnings.rs`)
- Differences from EasyUI
  - The trend line is drawn on `canvas`. For the motion when the period changes (framer-motion moves the SVG's `d` with a spring), each of the 32 points is moved with a spring. The `pathLength` entrance draws the line from its start for that part of its length
  - The `scaleY` of the breakdown's split bar changes the height around the middle, and the `scaleX` of the bars in the breakdown's rows changes the width. This keeps the shape of the round ends
  - The `tracking-[-0.04em]` of the total was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added)
  - The ▲ and ▼ of the breakdown's rows are drawn with the system font. This is because Geist does not have them, and the browser shows them in the system font too
  - The sizes are those from `sm:` up (`p-6`, the 44px total, the 32px period buttons)
  - There is no `locale`. Amounts are written as in `en-US`, and the currency symbols are those of `en-US` too
  - The trend line is drawn from the second frame (its width is measured first)
  - `aria-*`, `role`, the live region, the table for screen readers and `className` were left out
  - `prefers-reduced-motion` is not read. The entrance is turned off with `Earnings::animated`

### Funnel Chart (`funnel-chart`)

- Types: `FunnelChart` and `FunnelStage` (`src/funnel_chart.rs`)
- Differences from EasyUI
  - The SVG's bars, bridges and labels are drawn on `canvas`. For the shape of a bridge, each of its 4 corners is moved with a spring
  - The `tracking-[-0.03em]` of the headline was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added). Where text of different sizes sits on one baseline (`items-baseline`), it is lined up with top margins (GPUI's text gives taffy no baseline)
  - The table for screen readers, `role="img"`, `ariaLabel` and `className` were left out
  - It is drawn from the second frame, when the width is known
  - `prefers-reduced-motion` is not read. The motion is turned off with `FunnelChart::animated`

### Interactive Area Chart (`interactive-area-chart`)

- Types: `InteractiveAreaChart` and `ChartPoint`. Functions `interactive_area_chart::make_series` and `interactive_area_chart::default_area_chart_data` (`src/interactive_area_chart.rs`)
- Differences from EasyUI
  - The SVG is drawn on `canvas`. The reveal from left to right is drawn by clipping to the same width
  - When the range is changed twice within 0.2 seconds, only the last two axes are swapped (`AnimatePresence` can fade out 3 or more at once)
  - The `tracking-tight` of the value was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added). The `active:scale-[0.97]` of the range buttons was left out (there is no transform)
  - `role="img"`, `aria-label` and `className` were left out
  - `prefers-reduced-motion` is not read

### Live Line Chart (`live-line-chart`)

- Types: `LiveLineChart` and `LivePush` (`src/live_line_chart.rs`)
- Differences from EasyUI
  - EasyUI's `source(push)` returns a cleanup function. Here it takes a `LivePush` and returns the `Task` that sends the values. When the chart goes away, the `Task` is dropped and stops
  - The line is drawn on `canvas` every frame (EasyUI too writes directly to the SVG in `requestAnimationFrame`). It keeps drawing while the window is open (there is no `IntersectionObserver` or page visibility state)
  - The dot at the line's head is not drawn until two values have arrived (EasyUI puts it at the top left corner)
  - The `tracking-[-0.035em]` of the value was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added). The `active:scale-[0.97]` of the pause button was left out
  - `role="img"`, `ariaLabel`, `aria-pressed`, the live region and `className` were left out
  - `prefers-reduced-motion` is not read

### Metric HUD (`metric-hud`)

- Types: `MetricHUD`, `MetricItem`, `MetricDelta`, `MetricTrend` and `MetricStatus` (`src/metric_hud.rs`)
- Differences from EasyUI
  - The small trend line is drawn on `canvas`. EasyUI stretches a 400×120 SVG to its box with `preserveAspectRatio="none"`, so the line's width and the dots stretch too. The line's outline is therefore made inside 400×120 and stretched the same way, and the dots are ellipses
  - Where the number, the unit and the delta badge sit on one baseline (`items-baseline`), they are lined up with top margins (GPUI's text gives taffy no baseline)
  - `role="region"`, `aria-label`, `aria-pressed`, `title`, the HTML attributes passed through (`...props`) and `className` were left out

### Stat Card (`stat-card`)

- Types: `StatCard`, `StatGrid` and `GoodWhen` (`src/stat_card.rs`)
- Differences from EasyUI
  - The small trend line is drawn on `canvas`. The `pathLength` entrance draws the line from its start for that part of its length
  - The `tracking-[-0.035em]` of the number was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added)
  - The card's `overflow-hidden` clips the sparkline at the round corners. GPUI clips to a rectangle, so the fill and the line are drawn cut along the corners' curves (`chart::area_in_rounded_bottom`). The dot at the line's head and its ripple are not cut
  - `StatGrid` measures its width and picks the same number of columns as `repeat(auto-fit, minmax(min(100%, 210px), 1fr))` (GPUI's grid has no `auto-fit`)
  - `role="group"`, `aria-label`, the live region and `className` were left out
  - `prefers-reduced-motion` is not read. The motion is turned off with `StatCard::animated`

### Traffic Card (`traffic-card`)

- Types: `TrafficCard`, `TrafficChannel`, `TrafficPoint` and `TrafficRange`. Constant `traffic_card::TRAFFIC_COLORS` (`src/traffic_card.rs`)
- Differences from EasyUI
  - The SVG's tall round bars are drawn on `canvas`. Their entrance (`scaleY` from 0.9 around the bottom, and a fade in) is computed from the time the range was first shown (React makes the columns again for each range)
  - The `tracking-[-0.04em]` of the number was copied with `chart::spaced` (it shapes the characters one at a time and places them with the spacing added). The `tracking-[-0.01em]` of the title (0.14px) and the `backdrop-blur` of the tooltip were left out
  - `aria-label`, the live region, the table for screen readers and `className` were left out
  - It is drawn from the second frame, when the chart's width is known
  - `prefers-reduced-motion` is not read. The motion is turned off with `TrafficCard::animated`

### Wallet Balance (`wallet-balance`)

- Types: `WalletBalance` and `WalletAccount`. Function `wallet_balance::default_accounts` (`src/wallet_balance.rs`)
- Differences from EasyUI
  - EasyUI draws a 340×400 stage and fits it to the width with `transform: scale`. GPUI 0.2.2 has no transform, so every length (positions, sizes, text, corner radii, shadows) is multiplied by that scale. The `scale` of the cards when hidden (0.89 times around the top center) multiplies the lengths in the same way
  - A card's logo is a function that takes the scale it is drawn at (`WalletAccount::logo`), so that it shrinks with the card. In EasyUI the logo is required, but here a card without a logo shows the account's name (EasyUI uses the name only for `aria-label`)
  - The pouch and the eye icon are drawn on `canvas`. The pouch's `drop-shadow` is replaced by the shadow of a box with the same corners. The round ends of the stitches are square ends 1px longer
  - The letter spacing (`tracking-*`) was copied with `chart::spaced`. The `tracking-[0.01em]` of the label (0.15px) was left out
  - The card's `overflow-hidden` clips the content at the round corners. GPUI clips to a rectangle, so the layer of the white gradient over the card's color was given the same corner radius as the card
  - The characters of the WISE and PayPal logos are not italic (the assets have no italic Geist)
  - Swapping the value and its mask moves only the opacity (there is no `filter: blur`)
  - The card's bright `inset` line at the top is a 1px top border that follows the card's corners
  - `role`, `aria-*`, the live region, `className` and `style` were left out
  - The eye button shrinks while the mouse is pressing it (`active:scale-[0.92]`). It does not shrink while Space is held down
  - There is no `locale`. Amounts are written as in `en-US`
  - `prefers-reduced-motion` is not read

## Visual comparison with the demo

All 12 components were compared side by side with the demos on easyui.site, and the places that differed were fixed in the 12 components.

### How it was compared

- gallery: images of the window in the dark theme and the light theme were written out with `EGPUI_SHOT` and `EGPUI_SCRIPT`. The images are at twice the size, so their px were divided by 2 to compare. Hover was made with `move`, the state after a press with `click`, and the Tab ring with `key tab`
- Demo: the component's page was opened in Chrome, the component in Preview was measured with `getBoundingClientRect()` and `getComputedStyle()`, and it was put side by side with the zoomed screen. The `w-full` demos were fixed to the same width as the gallery (768px for Bar Chart and Live Line Chart, 896px for Activity Heatmap and Candlestick Chart, 916px for Stat Card and Metric HUD)
- States compared: the default form, hover (the 11 components other than Wallet Balance, which has no hover), selected states (Stacked of Bar Chart, Gauge of Donut Chart, By hour of Activity Heatmap, Week of Traffic Card, the breakdown rows of Earnings), the Tab ring (12 components), and Wallet Balance after its eye button is pressed
- Motion: the final form and 1 or 2 points on the way. The number of Traffic Card was 42,296 at 30ms after pressing Week, which agreed with the value from the original curve (0.9 seconds, `cubic-bezier(0.23, 1, 0.32, 1)`). The values of the motions (spring, duration, delay, curve) were checked in the code to be the same as the original

### By component

- Activity Heatmap
  - The same: the card (896×285), the layout of the cells (the first cell at 50, 127.3, pitch 15.6, size 12.6), the hover outline and the position of the tooltip (294, 108), the By hour display, the Tab ring
  - Fixed: the color of the cells was fainter than in the demo (`Hsla::opacity` multiplies the alpha, but the opacity was applied twice). The two texts of the heading were put on one baseline. The tooltip was placed with a provisional size when it first appeared, and came up from below
  - Remaining differences: the tooltip is 3px wider (the letter spacing in "Remaining differences overall")
- Bar Chart
  - The same: the bars, axes and legend of Grouped and Stacked, the position (467, 100) and height of the hover tooltip, the Tab ring
  - Fixed: the position of the tooltip when it first appears (the same fix as in Activity Heatmap)
  - Remaining differences: the tooltip is 3.4px wider (the letter spacing, and the rounding up of text widths)
- Candlestick Chart
  - The same: the layout and colors in light and dark, the crosshair and the readout box (484, 185, height 108), the Tab ring
  - Fixed: the price axis was 7px wider, and the bars and the axis were shifted to the left (it is now computed with lightweight-charts' formula for the width). The letter spacing of the price, the ticker and the exchange. The `ring-1` of the NASDAQ badge and others was painted, as a shadow, over the background too. Places where a color's opacity was applied twice
  - Remaining differences: the items of the OHLC row are about 2.9px wider each, and the range buttons are 2 to 3px to the left (the letter spacing, and the rounding up of text widths). The demo's axis labels are narrower by the page's letter spacing
- Donut Chart
  - The same: the arcs and the legend, the hover color of the rows, the Gauge display, the Tab ring
  - Fixed: the letter spacing of the center value
- Earnings
  - The same: the card (520×683), the hover on the trend line (Oct 15, $266.90), the hover on the breakdown rows (the row's background, the other rows fading, the split bar getting thicker), the Tab ring
  - Fixed: ▲ and ▼ are not in Geist and came out in characters of a different width (they are now drawn with the system font). The letter spacing of the total. Places where a color's opacity was applied twice
  - Remaining differences: the ▲ of the rows is about 1.5px to the left (the letter spacing, and the rounding up of text widths)
- Funnel Chart
  - The same: the bars, bridges and number chips, the hover tooltip (176.5, 217.8, 159×105), the strength of the selected stage's bridge and the faintness of the other stages, the Tab ring
  - Fixed: the text of the 2.9% row was put on one baseline. The letter spacing of the headline. It was sometimes not redrawn after the width was measured, and the bars stayed missing. The position of the tooltip when it first appears
- Interactive Area Chart
  - The same: the card (638×402), the hover tooltip (285, 120), dotted line, dot, and the value and date of the heading, the Tab ring
  - Fixed: the letter spacing of the value
- Live Line Chart
  - The same: the Paused mark on hover, the dotted line, the dot and the placement of the tooltip (66px above the dot), the Tab ring. The values are random numbers, so the numbers were not compared
  - Fixed: the letter spacing of the value. Places where a color's opacity was applied twice. The position of the tooltip when it first appears
  - Remaining differences: the description is about 8px wider (the letter spacing)
- Metric HUD
  - The same: the card (916×392), the hover on the graph (Indexed: 19.0 ms, the dotted line, the elliptical dots), the background and border color of a hovered card (light theme #f1f1f2 and #d4d4d8, dark theme #18181a and #343438), the Tab ring
  - Fixed: the number, the unit and the delta badge were put on one baseline (the top edge of the delta badge is now at 130.5, the same as in the demo)
  - Remaining differences: the note on the right is 6px wider (the letter spacing)
- Stat Card
  - The same: the 4 cards (height 161), the dot and dotted line on hover and that day's value and date, the Tab ring
  - Fixed: the sparkline's fill came out beyond the card's round corners. The letter spacing of the number. Places where a color's opacity was applied twice
  - Remaining differences: the dot at the line's head and its ripple are not cut at the corners. In the dark theme the large number looks bolder than in the demo (the way characters are drawn, in "Remaining differences overall")
- Traffic Card
  - The same: the outline of the hovered column and the tooltip (147, 134), the form after switching to Week, the motion of the number, the Tab ring
  - Fixed: the letter spacing of the number, and the baseline of the number and "visits". The tooltip's `ring-1`
- Wallet Balance
  - The same: the cards (width 312.9, left 43.5), the positions of the text (within 1px), the eye mark, the form after hiding, the Tab ring (the button is 66 and the outer diameter of the blue line 75; the demo's are 65.9 and 73.9)
  - Fixed: a gray square showed at the upper left corner of the cards. The letter spacing was unified on `chart::spaced`
  - Remaining differences: the characters of WISE and PayPal are not italic

### Remaining differences overall

- The page-wide letter spacing: the `index.css` of easyui.site puts `letter-spacing: var(--tracking-body)` (-0.011em; -0.176px at 16px) on the body, and all text without a letter spacing of its own inherits that value. It is not in the components' classes, so it is not copied. The longer the text, the wider the gallery is (about 8px at 55 characters). The canvas inherits it too, so only for the width of Candlestick's price axis is this amount subtracted
- The rounding up of text widths: GPUI rounds the width of a text element up to a whole px (`gpui-0.2.2/src/elements/text.rs:419`). The positions of texts in a row shift by less than 1px for each one
- The way characters are drawn: in the dark theme, easyui.site uses `-webkit-font-smoothing: antialiased`, and light characters are drawn thin. The gallery's characters look bolder. The weights that are set (600 and so on) are the same
- Italics: the assets have no italic Geist, so `italic` characters are upright
- Clipping at round corners: GPUI's `overflow_hidden` clips to a rectangle. In Stat Card and Wallet Balance, what is drawn was fitted to the corners instead
- The middle of a motion: after a press with `EGPUI_SCRIPT`, the first draw is sometimes delayed by tens of ms, so the forms in the middle of Wallet Balance's spring (it is 81% of the way at 0.15 seconds) could not be captured at the exact times. When 2 or more images are captured in one run, the ones from the second on are late by the time the capturing takes. The forms in the middle were compared by capturing only one image per run

## Comparison after merging the shared parts

With builds made after the functions of the 4 groups were merged into the shared parts (63deb53 of `feat/easyui-all`, and 0d02144, which added `wrap()` and `truncate()` to TrackedText), the 12 components were compared with the demos on easyui.site once more. Five places were fixed.

### How it was compared

- Demo: the frame of Preview (the `sm:min-h-[440px]` div) was made 980px wide and placed at the upper left of the screen. The gallery's frame is 980 wide too, so adding (220, 65) to the demo's coordinates gives the coordinates in the gallery's window. The double-size images were captured with Chrome's zoom, an area of 490px or less at a time
- In Chrome on this Mac, `prefers-reduced-motion: reduce` is true, so the demo's motion was measured after replacing the `matchMedia` of a new tab to make reduce false. The `getBoundingClientRect()` of the moving elements was recorded at every `requestAnimationFrame` after the press
- gallery: it was pressed with `EGPUI_SCRIPT` and captured one image per run, with different waiting times. While the load average was 44 to 59 because of the other groups' builds, the first draw came 45 to 140ms after the press. The forms in the middle were therefore not compared by the time of capture, but by whether two values in the same image (the bars and the switch's background in Bar Chart, the 3 cards in Wallet Balance) agree with the demo's values at one and the same time
- States compared: the default form in the dark theme and the light theme (12 components), the Tab ring (12 components), the form after switching (Stacked of Bar Chart, Gauge of Donut Chart, By hour of Activity Heatmap, Week of Traffic Card, 7D of Earnings and Interactive Area Chart, 7d of Metric HUD, 1M of Candlestick Chart, the eye button of Wallet Balance), and the middle of a motion (Bar Chart, Donut Chart and Wallet Balance)
- No crashes: on the 12 pages, the component was pressed and then Tab, Enter, Space and Escape were sent; all of them ended with exit code 0, and there was no panic in the log

### By component

- Activity Heatmap
  - The same: the default form in light and dark, the By hour form, the Tab ring (Calendar)
- Bar Chart
  - The same: the default form in light and dark, the Tab ring (Grouped), the Stacked form (the Web bar of Jan at 173.0 to 208.0; in the demo 172.9, width 35.4)
  - The same: the middle of the motion. The demo's bars are 41.7% of the way at 100ms, 84% at 200ms and 96.3% at 300ms, which agrees with the gallery's `chart_spring()` (0.5 seconds, bounce 0) when the roughly 20ms from the press to the first paint are added. The switch's background (0.3 seconds, bounce 0.15) is 49.7% of the way at 64ms and 96.6% at 147ms in the demo. In the gallery's 4 images, the progress of the background (43%, 90%, 90%, 94%) and the progress of the bars (21%, 61%, 61%, 67%) were in every case the values of one and the same time (47ms, 105 to 110ms, 120 to 125ms). Since the code that moves the background changed to `layout::animate_bounds`, it still moves at the same times as the bars
  - Remaining differences: the switch's buttons are 1 to 4px wider (the body's letter spacing)
- Candlestick Chart
  - The same: the bars, the price axis (width 56), the price line and the labels (within 2px), the Grid and Volume buttons in the light theme, the 1M form, the Tab ring (Auto)
  - Fixed: letter spacing was added to the gallery's heading (`tracking-[0.16em]`) and title (`tracking-[-0.01em]`). The symbol (`truncate` and `tracking-[-0.01em]`) is drawn with `TrackedText::truncate()`. The characters of NVDA are at 105 to 139, the same as in the demo, and the left edge of the NASDAQ badge went from 146.0 to 145.0 (144.5 in the demo)
  - Remaining differences: the OHLC row is about 14px wider, and the buttons at the upper right are 6 to 8px to the left (the body's letter spacing)
- Donut Chart
  - The same: the default form in light and dark, the Gauge form, the Tab ring (Donut)
  - The same: the middle of the motion. When Gauge is pressed, the left end of the Compute arc in the demo is 15% of the way at 50ms, 46% at 100ms, 87% at 200ms and 97% at 300ms. The gallery's 4 images (20%, 48 to 61%, 75 to 88%) are the demo's forms at 60 to 200ms, advanced by the delay from the press to the draw. The end of the arc is the center of the path's line in the demo and the painted pixels in the gallery, so either form is measured off by half the line's width (8px)
- Earnings
  - The same: the default form in light and dark, the 7D form, the Tab ring (7D). The bottom edge of the card is cut off in the capture by the height of the gallery's window (800)
- Funnel Chart
  - The same: the default form in light and dark, the Tab ring (the chart's box)
- Interactive Area Chart
  - The same: the default form in light and dark, the 7D form, the Tab ring (7D)
- Live Line Chart
  - The same: the default form in light and dark, the Tab ring (Live). The values are random numbers, so the numbers were not compared
- Metric HUD
  - The same: the default form in light and dark, the 7d form, the Tab ring (1h)
  - Fixed: the range switch drew a background for the selected range. The original background (`absolute inset-0 bg-surface border border-border -z-10`) is painted, because of `-z-10`, under the switch's opaque background, so it cannot be seen on easyui.site. Now the background is not drawn, and only the text color of the selected range changes (Earnings, Interactive Area Chart and Traffic Card use a `-z-10` background too, but theirs can be seen on easyui.site, so they were left as they are)
- Stat Card
  - The same: the default form in light and dark, the Tab ring (the Revenue card)
  - Fixed: the dot at the head of the Churn line and its ripple came out beyond the card's round corner. They are now drawn as polygons cut along the corner's curve (`chart::circle_in_rounded_box`). As in the demo, the part of the dot outside the corner can no longer be seen
- Traffic Card
  - The same: the default form in light and dark, the Week form, the Tab ring (Day)
  - Fixed: the title (`truncate` and `tracking-[-0.01em]`) is drawn with `TrackedText::truncate()`. The characters moved to the left by 0.14px each, and their right edge is still at 360, inside the box of the demo's characters (320 to 360.7)
- Wallet Balance
  - The same: the default form in light and dark, the Tab ring (the eye button), the form after hiding (the top edges of the 3 cards at 145.0, 186.5 and 226.5; in the demo 144.2, 185.4 and 226.6, which is within 1px when the differences of the default form, 1.2, 1.0 and 0.2, are added)
  - The same: the middle of the motion. In the gallery's 3 images, the distances the 3 cards had moved were in every case the demo's values at one and the same time (about 130ms, about 148ms, about 195ms). The delay of each card (the stagger) and the spring agree with the demo
  - Fixed: Total Balance (the `tracking-[0.01em]` of a `<p>`) is drawn with `TrackedText::wrap()`. The width of the characters went from 107.5 to 109.5 (the box of the demo's characters is 110.8)

### Remaining differences overall

- The body's letter spacing (-0.011em) is not copied, because the integrator decided in `docs/porting/merge.md` not to add it. As in the earlier comparison, the longer the text, the wider the gallery is
- The way characters are drawn in the dark theme (`-webkit-font-smoothing: antialiased`) and the missing italic Geist (WISE and PayPal of Wallet Balance) are the same as in the earlier comparison
- The dot at the head of Stat Card's line, which remained in the earlier comparison, was fixed this time

## The parts shared in the group (`src/chart.rs`)

These are the copies of `src/lib/chart-primitives.tsx` and `src/lib/dashboard-chart-utils.ts`, and the parts for drawing on `canvas` (splitting curves into points, drawing text, circles and dashed lines). What is public: `ChartCard`, `SegmentedControl`, `Dot`, `CHART_COLORS`, `chart_color`, `chart_spring`, the number formats (`format_number`, `full_format`, `compact_format`, `usd`, `currency`, `pct_text`, `js_round`, `to_fixed`, `nice_step`), the dates (`days_from_civil`, `civil_from_days`) and the parts of the flowing line (`TimestampedPoint`, `value_at`, `visible_extent`).

- Differences from EasyUI
  - The `backdrop-blur` of the tooltip was left out, leaving only the same half-transparent color
  - `useDismissOutside` (touching outside clears the selection) happens when the mouse is pressed outside the chart
  - The sizes are always those from `sm:` up (when the window is wider than 640px)
  - `ring-1` is drawn as a 1px border laid over the element (`chart::ring`). GPUI's shadows paint under the element too, so a spread shadow would fill even a badge that has no background
  - Letter spacing is drawn with `chart::spaced`. It shapes the characters one at a time with the text system and places them with the spacing added to their widths
  - Where text of different sizes sits on one baseline, it is lined up with top margins computed from the font sizes and line heights (`chart::baseline_margins`)

## Decisions

| Decision | Reason |
|---|---|
| Use the sizes from `sm:` up | The gallery's window is wider than 640px, so they are the same sizes as seen on easyui.site |
| Draw the components that measure their width from the second frame, when it has been measured | In GPUI the width is not known before drawing. Drawing the first frame at a provisional width makes the form jump |
| Leave out `aria-*`, `role` and the tables for screen readers | GPUI 0.2.2 has no accessibility tree |
| Do not include the `locale` prop | Only the `en-US` part of the number and date formats was copied. Copying other ways of writing would take something like ICU |
| Copy the letter spacing of the large numbers and the logos with `chart::spaced`. Leave out small spacings of about 0.15px (after merging the shared parts, they are drawn with `text::TrackedText`, and text that wraps and text with `truncate` were given it too) | GPUI 0.2.2 has no letter spacing. With one div per character, GPUI rounds the widths up to whole px and the text gets several px longer, so it was made an Element that places the characters by the widths measured with the text system |
| Make Wallet Balance 400px wide in the gallery | On easyui.site, the demo's `max-w-[360px]` loses to the component's `max-w-[400px]` and has no effect (a width of 400px was measured) |
| Add `pill_radius` to `chart::PillStyle` | In Metric HUD, the corner radius of the moving background (`rounded-md`) differs from the corner radius of the row of buttons (`rounded-lg`) |
| Do not draw the background of the selected range in Metric HUD's range switch | The original background is `-z-10`, is painted under the switch's opaque background, and cannot be seen on easyui.site. The look of the demo was followed |
| Compute the width of Candlestick's price axis with the `optimalWidth` formula of lightweight-charts, and subtract the page's letter spacing that the canvas on easyui.site inherits (0.352px per character) | On easyui.site, the width 56 of the axis's canvas and the width 36.30 of "$100.00" measured with the context of the plot's canvas (38.76 in a canvas outside the page) were checked |

## Requests for the shared parts (`motion` and others)

The shared parts were not changed. These are places that would be worth changing.

- `chart::follow` (a value that follows a moving target with a spring; it jumps to the first target and to a target after `None`) looks usable in the other groups too. Moving it to `motion` would be good
- `motion::animate` starts the motion over from the beginning when the transition changes. framer-motion keeps the current position and velocity and switches to the new transition. Bar Chart has code to match this when it switches from the entrance tween to the spring
- `focus::outline` can be used only inside the crate, so a function that draws the same ring was written in the gallery's Candlestick page. Making it public would be good, so that the gallery and the components of apps can use it
- Chrome makes an element that has the focus `:focus-visible` when a key is pressed on it, even if the focus came by a click. Group charts copied this by calling `focus::focus_from_key` from the charts' key handling, but doing the same in the key capture of the window's outermost element would make all components consistent
- `focus::is_focus_visible` stays true when an element that was reached by Tab is then pressed with the mouse (`KeyboardFocus` is not cleared by a mouse press). Chrome should drop `:focus-visible` when the mouse is pressed, but this was not measured on easyui.site. Clearing `KeyboardFocus` in the mouse down capture of the window's outermost element would bring it closer to the browser
- `chart::spaced` (letter spacing) and `chart::baseline_margins` (the top margins that put text of different sizes on one baseline) are needed in the other groups too. Moving them to the shared parts would be good (in the integration they became `text::TrackedText` and `text::baseline`)
- The integrator should decide whether to copy the page-wide letter spacing (`--tracking-body`, -0.011em). Copying it takes a mechanism that adds it to all text without a letter spacing of its own
- The assets have no italic Geist, so `italic` characters are upright (the logos of Wallet Balance)
- The `notify` of a state created with `window.use_keyed_state` in that same frame sometimes did not redraw the view. In group charts, `window.request_animation_frame()` is also called once the width is measured (`chart::probe`). This can happen in any component that creates state in the same way, so shared parts such as `motion` should be looked at too
- The `PathBuilder` of GPUI 0.2.2 cannot set the shape of line ends (lyon's `LineCap`). Round ends are drawn by adding circles in `chart::stroke_line`. This is noted for reference, for when gpui is upgraded or when `icon` needs the same
