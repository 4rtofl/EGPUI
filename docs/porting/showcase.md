<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group showcase

The 14 components of group showcase were rebuilt with GPUI 0.2.2. Each component has one commit (branch `feat/showcase`).

- The 4 commands in the section of `AGENTS.md` on checking pass.
- Each component's gallery page was run for 5 seconds, to check that it does not crash and that the log has no panic.
- For states that the default view does not go through (an open row, the middle of printing, hover, being pressed and so on), the initial state was temporarily rewritten, the page was run again, and the state was put back after checking.
- The contents of the gallery pages follow `src/components/docs/detail/demos/items/<slug>.demo.tsx`, not the demos of easyui.site (an instruction from the integrator's session). Only selection-basket follows `docs/detail/demos/selection-basket.demo.tsx`.

In the second round of work, `feat/easyui-all` (b75e527) was merged in, and the tab stops, the focus rings and the keys were matched to EasyUI. The copies of values that are now in the shared `motion` were also removed from the group. What was fixed in each component is in the section "Keyboard and focus".

## Keyboard and focus

The tab stops are in the order of the original DOM. The rings are drawn as the original classes say. A ring that is not described is the page's `:focus-visible` ring (2px of `indicator_active`, 2px outside).

| Component | Tab stops (in order) | Rings and keys |
|---|---|---|
| Airport Matrix Clock | Each row's × → country → city → Add | The × is not a tab stop when there is only one row, nor is Add when nothing can be added. The country and the city are operated with the keys of a `<select>` (see "Types by component, and differences from EasyUI") |
| Animated Number | None | The 5 buttons on the gallery page were made tab stops |
| Batch Gesture Tray | Each item → Select all → the tray's actions → close | Enter and Space toggle an item's selection (the original `onKeyDown`). The rings of the items and the actions are `focus-visible:ring-2`. Escape clears the selection wherever the focus is (the original `keydown` on `window`) |
| Density Lens | None | |
| Dependency Trace | None | |
| Depth Corridor | The box → each card → previous → each dot → next | The box's ring is `ring-2` in `indicator_active` when it is reached with Tab, and white at 20% when it is reached by a press. The arrow keys move between the cards (the original `onKeyDown`) |
| Expandable Data Row | Each row's header → the open row's actions | The header has `.focus-ring` (1px of `accent_ring`, 1px outside). The ring's left and right sides are cut off by the table's `overflow-hidden` (as in EasyUI) |
| Not Found | Home → back → each suggestion | The focus moves to the heading when the page opens (the original `headingRef.current?.focus()`). The heading is not a tab stop (`tabIndex={-1}`) |
| Payment Receipt Printer | Replay Print → Copy Order | `.focus-ring`. Replay Print is not a tab stop while printing |
| Pricing | Each card's button | The button's `focus-visible:ring-2 ring-offset-2` and the card's `focus-within:ring-2 ring-offset-2` appear over 0.3 seconds |
| Pull to Refresh | The box → the card's tabs → Deposit → Transfer → the screen-reader button | The box is not a tab stop when it is `disabled`. `R` refreshes. The tabs have `.focus-ring` |
| Recovery Ledger | Each entry's Revert → the button that opens it | The button that opens an entry has `.focus-ring`. While any entry is being reverted, Revert is not a tab stop |
| Selection Basket | Select all → each action → clear | The actions and the clear button have `.focus-ring` |
| Wallet Card | The payment button | `focus-visible:outline-2 outline-white outline-offset-3`. It is not a tab stop while it cannot be pressed |

For Enter and Space on a button, GPUI calls `on_click` when the key is released.

## Types by component, and differences from EasyUI

### Airport Matrix Clock (`airport-matrix-clock`)

Types: `AirportMatrixClock`, `AirportMatrixCity`, `AirportMatrixCountry` and `AirportMatrixFormat`

- A dot-matrix character is 20px wide (28px high), and the characters are 2px apart. These are the largest values of EasyUI's `clamp(10px, 3.4vw, 20px)` and `clamp(0.5px, 0.2vw, 2px)`. GPUI has no lengths based on the width of the screen (`vw`).
- The times are computed from the rules of the 7 time zones the cities are in, which are written in the code. EasyUI asks the browser's `Intl.DateTimeFormat`. India, the UAE and Japan have no daylight saving time. The US switches by the rules in force since 2007, and the UK by the rules in force since 1996.
- The country and city selectors are buttons that open a list below them when pressed. EasyUI uses the browser's `<select>`. The keys follow a closed `<select>` in Chrome on Windows, and its open list.
  - When closed: Up and Down choose the option before or after. Enter, Space and Alt+Down open the list.
  - When open: Up, Down, Home and End move the mark, and Enter and Space choose. Escape and Tab close the list.
  - Typing a letter does not jump to an option.
- The border color of the country and the city does not change with the focus. EasyUI has no `accent-blue` color, so `focus-visible:border-accent-blue` colors nothing on easyui.site.
- `tracking-[0.18em]` and `tracking-[0.12em]` (letter spacing) were reproduced by placing the characters of the labels apart, one by one.
- `prefers-reduced-motion` is not read. The aria labels are not set either.

### Animated Number Morph (`animated-number`)

Type: `AnimatedNumber`

- The width and height of a digit's column (`w-[0.58em]` and `h-[1.15em]`) were calculated from the size of the text the number is drawn in. GPUI has no `em` lengths.
- `tracking-tight` was drawn with `text::TrackedText`, which spaces the text glyph by glyph.
- `aria-label` is not set.

### Batch Gesture Tray (`batch-gesture-tray`)

Types: `BatchGestureTray`, `BatchItem`, `BatchAction` and `BatchActionColor`

- The growing and shrinking of framer-motion's `whileHover` and `whileTap` was reproduced by changing the width and height of the boxes of the items and buttons while keeping their centers. The size of the text inside does not change. The `scale: 0.96` of the tray as it appears also narrows its width while keeping its center.
- The tray was placed below the list. EasyUI attaches it to the bottom of the scrolled page with `sticky`. GPUI has no `sticky`. `backdrop-blur-xl` became a background at 95% opacity.
- What an action does is taken as a `gpui::Task` that ends in `Ok` or `Err`. EasyUI waits for a `Promise`.

### Density Lens (`density-lens`)

Types: `DensityLens`, `LensPosition` and `LensShape`

- The content is taken as a function that builds elements. It is called once more for the magnified copy inside the lens. EasyUI renders the same children twice.
- The copy was magnified by drawing it with a rem size `zoom_scale` times the window's. Sizes set in rem (`p_4`, `text_xs` and so on) grow, and sizes set in px (borders, `px(…)`) do not change. CSS's `scale()` magnifies everything. The copy is laid out at the magnified width of the content.
- The round edge of the lens was made by dividing the copy into bands 2px high and cutting each band to the width of the lens at that height. GPUI can only clip to rectangles.
- The `scale: 0.8` when appearing and disappearing shrinks the box while keeping its center, and the content is also drawn with a rem size that is smaller by the same amount.
- `backdrop-blur-sm` became a background at 90% opacity.

### Dependency Trace (`dependency-trace`)

Types: `DependencyTrace`, `TraceNode`, `TraceNodeType` and `TraceConnection`

- The diagram is drawn on a `canvas` in the same 400 × 280 units as EasyUI's `<svg viewBox>`. As with `preserveAspectRatio="xMidYMid meet"`, it is sized to fit and centered.
- Each dash of a dashed line has square ends and was made 1 unit longer than EasyUI's 4-unit dash with round ends. They look almost the same. GPUI's path has no setting for the shape of a line's ends.
- The weight of a label changes from medium to bold at once. framer-motion moves `fontWeight` through the weights in between.
- The `backdrop-blur` of the status band became a background at 90% opacity.

### Depth Corridor (`depth-corridor`)

Types: `DepthCorridor` and `DepthLayer`

- The 3D scene was projected by calculation. A card's `z` (with `perspective`) and `scale` shrink its offset from the center and its size by a factor of `perspective / (perspective - z)`, and the card is drawn with a rem size that is smaller by the same amount. Everything set in rem shrinks, including the corner radius and the shadow. The 1px border keeps its thickness.
- `rotateY` is not reproduced. GPUI cannot draw a card turned in depth. The cards do move with the pointer.
- `filter: blur()` on the cards behind is not reproduced. They are dimmed by opacity alone.
- The `backdrop-blur-md` of the band of controls became a background at 90% opacity.

### Expandable Data Row (`expandable-data-row`)

Types: `ExpandableDataRow`, `DataRowItem`, `DataRowUser`, `DataRowStatus`, `DataRowMetadata` and `DataRowActivity`

- The wide view and the narrow view are switched by the width of the window (768px, Tailwind's `md`). This is the same as EasyUI's `md:` switching by the width of the screen.
- A row's details open to their measured height. framer-motion animates to `height: auto`.
- The `tracking-wider` of the labels was reproduced by placing the characters apart, one by one.
- The user's `avatar` and `role` are accepted but, as in EasyUI, not drawn.

### Not Found (`not-found`)

Types: `NotFound`, `NotFoundIllustration` and `NotFoundSuggestion`

- The illustration is drawn on a canvas. For gradients with 3 or more colors, the shape was divided into thin bands, and each band was filled with the color the gradient has at that position.
- The glass has no `backdrop-filter`. It takes the opaque gradient that EasyUI shows in browsers without `backdrop-filter`. The weakening of the blur on hover goes too.
- The shadows of the "404" and the X were drawn as their shapes enlarged little by little 4 times and laid over each other faintly. The blurred radial gradients of the surrounding light, and the light under the glass, became blurred box shadows.
- The round joins of the lines were made by placing a circle over a beveled join.
- The heading's gradient was drawn by dividing the text into thin horizontal bands and drawing each band in the color the gradient has at that position.
- The letter spacing of the label above the heading was reproduced by placing the characters apart, one by one. The heading is filled with a vertical gradient, so its `tracking-[-0.03em]` is drawn by spacing the text glyph by glyph, and its lines are also broken inside the component (because `text::TrackedText` paints in one color).
- As there is no browser, the following was changed.
  - The path is not read from the browser's location.
  - The "Go back" button appears only when one of `on_back`, `on_secondary_action` and `secondary_action_label` is given.
  - Links call `on_navigate` instead of `LinkComponent`. Without `on_navigate`, `http(s)` links are opened in the browser.
  - `include_document_metadata` changes the window's title.
- `headingLevel`, `LinkComponent`, `className` and `prefers-reduced-motion` are not taken.
- In EasyUI, the X's layer covers the whole illustration, so the glass's `whileHover` lift does not happen. It was not built here either.

### Payment Receipt Printer (`payment-receipt-printer`)

Types: `PaymentReceiptPrinter`, `ReceiptItem`, `ReceiptAmount`, `ReceiptStatus` and `PaperTheme`

- GPUI has no `z-index`, so the printer is laid over the slot the paper comes out of, and is drawn above the paper.
- The printer's 3-color gradient was drawn with 2 colors, the first and the last. The difference is at most one step of shade. The highlight along the top edge and the line inside the slot each became two gradients. Both fade out toward their ends.
- The inner shadow of the slot became a dark gradient along its top edge.
- The letter spacing of the merchant's name and of the barcode's number was reproduced by placing the characters apart, one by one. The `tracking-tight` of the printer's name and of the text below the merchant's name was drawn with `text::TrackedText`.
- `date` is taken as text. The caller decides how a `Date` is formatted. `className`, `printerClassName`, `receiptClassName` and `prefers-reduced-motion` are not taken.
- As in EasyUI, after printing the LED repeats between the brightness at which its blinking stopped and full brightness (framer-motion repeats the motion back). An item's `tag` is not drawn either.

### Pricing (`pricing`)

Types: `Pricing`, `PricingTier`, `PricingFeature` and `PricingColumns`

- The light on the Pro button (which grows stronger up to the middle and then fades again) became two gradients. The band of light that crosses the button on hover is clipped to the button's rectangle. It is not clipped to the rounded corners.
- The Pro button in the light theme is `#1A1A1A`, and `#2A2A2D` on hover. These are the colors written in EasyUI's comment. With `bg-surface`, as the class says, white text would sit on a white surface.
- The growing and shrinking of the buttons was reproduced by changing their width and height. The size of the text does not change.
- The letter spacing of the label above the heading was reproduced by placing the characters apart, one by one. The `tracking-[-0.035em]` of the price and the heading is also drawn with `text::TrackedText`, and the heading wraps with `wrap()`. The heading's box is a block box, as in the demo.
- `className` and `prefers-reduced-motion` are not taken. As in EasyUI, a feature's `description` is not drawn.

### Pull to Refresh (`pull-to-refresh`)

Types: `PullToRefresh`, `PullState` and `PullStatus`, and, for the demo's content, `FinancialStatsCard`, `FinancialDataPoint` and `FinancialAction`

- The pulling is done with the mouse. Pressing the button on the content starts a pull. Pressing the card's tabs, chart or buttons does not start one. In content passed as children, pressing on an element that takes the focus when pressed (such as a button) does not start a pull. EasyUI does not start a pull when the press is inside a `button`.
- framer-motion moves the content with a spring that follows a value, and that value returns with a spring when the pointer is released. Both springs are kept here. The return after release starts from rest.
- The card's value is swapped by crossfading, without the 2px blur. The light of the chart (`feGaussianBlur`) was reproduced by laying faint, thick lines under it. The round indicator has no `backdrop-blur`.
- The letter spacing of the card's labels was reproduced by placing the characters apart, one by one. The `tracking-wide` of the tabs, and the negative spacing of the value, the change and the text shown while pulling, were also drawn with `text::TrackedText`.
- The card's chart is drawn at the width of its box × 116px, just as EasyUI stretches it. Circles and lines keep their shape.
- The screen-reader button (`sr-only`) became an invisible element placed after the content. It is a tab stop, and Enter and Space refresh. GPUI has no mechanism for screen readers (accessibility tree), so the button's text is not read out.
- `className` and `prefers-reduced-motion` are not taken.

### Recovery Ledger (`recovery-ledger`)

Types: `RecoveryLedger`, `LedgerEntry`, `LedgerDetails` and `LedgerVariant`

- An entry's details open to their measured height. framer-motion animates to `height: auto`.
- `timestamp` is taken as text. The caller decides how a `Date` is formatted. `details.metadata`, which EasyUI does not draw, and `className` are not taken.

### Selection Basket (`selection-basket`)

Types: `SelectionBasket`, `SelectionAction`, `SelectionActionVariant` and `SelectionBasketMode`

- GPUI has no `position: fixed`, so `Fixed` lays the toolbar over the window with `anchored`.
- The growing and shrinking of the toolbar was reproduced by changing the rem size. The spacing and the text are set in rem, so their sizes change together. The icons are changed by the same ratio.
- An action's `icon` is taken as an `IconName` and drawn in the color of the button's text (the same as `currentColor`).
- The toolbar has no `backdrop-blur`. While the row of actions overflows, it scrolls horizontally as in the demo, and easyui.site's scrollbar (`scrollbar::Scrollbar`) is shown below it. It does not scroll to an action focused with Tab. The focus rings of the buttons at both ends are cut off. The link's underline has no `underline-offset`. `className` is not taken.

### Wallet Card (`wallet-card`)

Type: `WalletCard`

- The radial and linear gradients of the blue surface, the light that follows the pointer and the diagonal light are drawn on a canvas by calculating their colors. The surface is divided into rows 2px high, each row is divided into pieces 12px wide, and each piece is filled with a gradient between the colors at its two ends. The surface's corner radius was made by painting over the corners in the card's black.
- The light and shadow on the inside of the surface became 1px lines along its top and bottom edges. The radial gradient of the toggle's knob became a linear gradient from the top left. The inner shadows of the toggle and the button are not reproduced.
- The blue-green light under the surface is not drawn. In EasyUI it is under the surface's opaque gradient and cannot be seen.
- The button's `brightness-110` on hover was reproduced by making its colors 10% lighter. The letter spacing was drawn with `text::TrackedText`. `className` and `prefers-reduced-motion` are not taken.
- As in EasyUI, the light is drawn at the pointer's position within the card, measured from the corner of the surface. The light therefore appears 84px below the pointer.

## Visual comparison with the demo

In the third round of work, the 14 components were compared side by side with the demos on easyui.site, and the places that differed were fixed. The demo was taken as correct, and the gallery was given the same form.

- How it was compared: the gallery's window was captured with `EGPUI_SHOT`, and the colors and positions of the pixels were read. The demo was opened in Chrome, its sizes and colors were measured with `getBoundingClientRect()` and `getComputedStyle()`, and an enlarged screen was captured to read the top and bottom of each line of text. Both the dark theme and the light theme were compared.
- For states (an open row, hover, a selected item, the next card), the initial state was temporarily rewritten and captured, then put back after the capture (not committed).
- With this Mac's "Reduce motion" setting as it is, the demos appear with their motion stopped, so they were opened in a window where `matchMedia` was overridden. For all 14, the demo's `dark` class is only on `<html>`, so in the light theme the demo also appears in light colors.

### Remaining differences overall

- **Letter spacing**: the body of easyui.site has `letter-spacing: -0.011em`. GPUI has no letter-spacing, so text is slightly wider than in the demo, and in some places a line breaks one word off (the paragraph of Density Lens, Recent Activity in Expandable Data Row). Only the text drawn with its characters apart (the small text with `tracking-*`, and Not Found's heading) has the same spacing as the demo.
- **Column width**: the demo's column is 840px, and the gallery page's column is 916px. Components with `w_full` (such as Pricing's cards) are wider in the gallery.
- **Typefaces added by easyui.site's CSS**: easyui.site sets `p` and `h1` to `h6` in Geist, and colors `h*` with `text-primary`. A `p` inside `font-mono` also appears in Geist, so the text on the paper of Payment Receipt Printer was set in Geist to match the demo.
- **What the CSS hides**: where the demo's CSS makes something invisible, it was shown as the original intends. There are 3 such places: the merchant's name in Payment Receipt Printer (in the dark theme it appears in `text-primary` on white paper), Pricing's Pro button in the light theme (white text on white), and the round background of the selected range in Pull to Refresh (`-z-10` puts it behind the card's background). Differences in typeface follow the demo.
- **Translucent backgrounds and blurred shadows**: GPUI paints a shadow under the element too, so a translucent background becomes darker by the shadow's color. This applies to the row of actions in Selection Basket (background 95%, shadow 0 20 50 black 60%), the tray of Batch Gesture Tray (background 95%, shadow 0 20 50 black 40%), the magnifier of Density Lens (background 90%, shadow 0 8 32 black 60%) and the cards behind in Depth Corridor (background 90%, `shadow-md`).

### Results by component

#### Airport Matrix Clock

- Same: the box 575×287, the header row 40px, the area below 79.5px (labels 13.5px, select fields 33px), the size of the dots (radius 0.34, cell 20×28) and the colors (dark theme #202020, light theme #F5F5F5).
- Fixed: a row was 49px (demo 55.5px). The demo's dot characters are `inline-flex` and sit on the baseline of a CSS line. Below them comes the 6.5px descent of the surrounding text (Geist 16px, line height 1.5). 6.5px was added below the time and city columns, which made the rows 55.5, 55.5 and 54.5px.
- Remaining differences: none.

#### Animated Number Morph

- Same: the card's width, the number's row 55.2px, the position of the row below, the button height 30px and the colors.
- Fixed (the gallery page): the card was 177.5px (demo 173.2px). The demo's "LIVE PRODUCTION ARR" is a `span`, so it sits on the 24px line of the card's 16px text. As it is an inline element, it does not get the space below from `space-y-3` either. That line was made 24px, and 12px was left only below the number. "Simulate Ticker" in the lower card inherits the line height ratio 4/3 of its parent's `text-xs`, so 4/3 was set on that line (lower card 95.5px, demo 95.3px).
- Remaining differences: a digit's column is 0.6em (the demo has `w-[0.58em]`), and there is no `tracking-tight`. $12,450 is therefore 7px wider. The reason is that GPUI has no em lengths and no letter-spacing. "LIVE PRODUCTION ARR" appears 1.5px higher than in the demo. In CSS the 11px text sits on the baseline of the 16px text, but GPUI places it in the middle of the line.

#### Batch Gesture Tray

- Same: the items 512×60.5px with 6px between them, the background, border and ring of the items with 2 selected (dark theme and light theme), the tray 512×48px, the buttons and the display of the number selected.
- Fixed: the `ring-1` of a selected item, its `ring-2` when reached with Tab, and the `ring-2` of the tray's buttons were changed from spread shadows to lines outside the border (`focus::outline_with_border`), because a ring drawn as a shadow also paints under the element.
- Remaining differences: the translucent background of the tray ("Remaining differences overall").

#### Density Lens

- Same: the position, colors and shadow of the card 576×196, the heading's row, the magnifier (a 140px circle, a #4A4A4A ring, shadow 0 8 32 black 60%, position) and the light theme.
- Fixed (the gallery page): the boxes of the 3 nodes were crushed to 16px, and the card was 161px (demo 196px). taffy 0.9 makes the row height 0 when a grid item hides its overflow (`truncate`). `truncate` was moved to the div of the text inside the item, which made the card 195px and a node 165×33px. The magnifier's `ring-1` was changed to a line outside the border.
- Remaining differences: where the paragraph wraps (letter spacing). The magnifier's frosted glass (`backdrop-filter`) is drawn as a translucent background (a difference that already existed).

#### Dependency Trace

- Same: the box 576×320, the rows of nodes (centers 58, 160 and 262px), the area below (Hover node to trace dependencies) 542×29px, the color and thickness of the hovered node and its lines, and the nodes and lines that fade. The original colors are fixed regardless of the theme, so they are the same in the light theme too.
- Fixed: nothing.
- Remaining differences: none.

#### Depth Corridor

- Same: the box 576×384, the front card 320×110.5 (137px from the top), the position, size and opacity of the 3 cards behind, the area below (previous, dots, next) 150×38px, the dots, the light theme, and the state after moving to the 2nd card.
- Fixed: the card's description and status line were centered. The demo's card is a `<button>`, so the browser centers its text by default. The card's focus ring was moved outside the card's border.
- Remaining differences: `filter: blur` and `rotateY` on the cards behind are not drawn (a difference that already existed). The box's `ring-2` is still a spread shadow, because the box hides its overflow and its background is opaque, so only the outer 2px can be seen.

#### Expandable Data Row

- Same: the table 672×530, the header row 41.5px, the column positions (Status 290, Revenue 398, Date Added 505px), the position and width of the 3 columns of the open row, the action buttons 127px, the row positions, the colors of the status labels (Active, Pending, Paused) and the light theme (the #1F1F1F lines between the rows are also as in the demo).
- Fixed: "Details" in the header broke into 2 lines (Detai / ls). The demo writes a word wider than its column (37.8px) from the left of the column without breaking it, and it overflows to the right. GPUI breaks even in the middle of a word, so it was made to write from the left without breaking. The focus ring of the action buttons was moved outside the border.
- Remaining differences: where the text of Recent Activity wraps (letter spacing).

#### Not Found

- Same: the illustration 460×360, the spacing of "ERROR 404", the heading, the description, the path and the buttons, and the light theme.
- Fixed: the illustration's canvas was laid out at 852×0, and the illustration was far out of place. taffy lays out a `size_full` inside a `max_w` box at the width before `max_w` narrows it. The canvas was made `absolute` with `inset_0`, and the column (a flex with `max_w` 576px) was wrapped in a block div. The heading was drawn glyph by glyph with a letter spacing of `-0.03em`, which fits it in 1 line (559.5px) as in the demo. `on_back` was passed on the gallery page to show "Go back" (it appears in the demo because the browser has history to go back to). The 2 places with `filter: blur` became `gaussian_shadow`. The focus rings of Go back and of the suggestion cards were moved outside the border.
- Remaining differences: the blur of the glass's `backdrop-filter` (a difference that already existed).

#### Payment Receipt Printer

- Same: the "Payment Complete" area 57px, the printer 79px and the gap 12px, the colors, the borders, the buttons and the light theme.
- Fixed: the text on the paper (the text below the merchant's name, the item descriptions, the thank-you line and the AUTH line) was set in Geist, and the merchant's name in Geist bold (the typefaces of easyui.site's `p` and `h3`). The buttons' focus ring was moved outside the border.
- Remaining differences: the item descriptions are not italic, because the assets have no Geist italic font (Chrome makes an italic by slanting the letters).

#### Pricing

- Same: the card height 489px, the inner padding 41px, the divider lines, the size, weight and color of the text, the position of the buttons, and the light theme.
- Fixed: the card's `focus-within` ring was moved outside the card's border.
- Remaining differences: the width of the cards (404px and 432px). This comes from the difference in column width. The Pro button's text in the light theme stays at the #1A1A1A of the original comment ("Remaining differences overall").

#### Pull to Refresh

- Same: the card 360×332.5, the position of each row (value, change, chart, range and figures; the difference is within 0.5px), the colors and the light theme.
- Fixed: nothing. The decision to show the round background of the selected range was written in the component's doc.
- Remaining differences: the round background of the selected range ("Remaining differences overall"). The value has no negative tracking, so $43,128 is 6px wider.

#### Recovery Ledger

- Same: the box 512×370, the header row 46px, the position (87, 191 and 292px) and height of the entries, the open entry 145.5px and its code box 34px, and the colors (dark theme and light theme).
- Fixed: Revert's focus ring was moved outside the border.
- Remaining differences: none.

#### Selection Basket

- Same: the box 576×340, the position of the 42px rows, the colors (dark theme and light theme), the white text of the selected rows and the buttons.
- Fixed: the focus rings of the actions and the clear button were moved outside the border.
- Remaining differences: the row of actions is 52px, and the demo's is 58px. In the demo, Chrome shows a scrollbar on the overflowing row, which makes it taller by that amount. GPUI does not reserve space for a scrollbar.

#### Wallet Card

- Same: the box 448×279, the blue surface (84px from the top, 190px high), the color of the light on the right of the surface, the Use Wallet button, the text, and the light theme (the card is always dark).
- Fixed: nothing.
- Remaining differences: the letter spacing of $4,566.00.

## Comparison after merging the shared parts

The 14 components were compared with easyui.site's demos once more, in a build that includes `feat/easyui-all` up to 9f1bd08 and f46b701.

### How it was compared

- Settled states were captured in the dark theme and the light theme with `EGPUI_SHOT` as before, and the width and position of the ink (the pixels of letters and lines) were compared with the enlarged screen of the demo. The images of the new shot.rs do not include the title bar.
- States in the middle of a motion were captured at fixed times after the press with `at` of `EGPUI_SCRIPT`, and the value in each image was converted to the time at which the demo has it. The state captured is the one about 70ms after the press, but this delay varies by 0 to 100ms from launch to launch (load average 11 to 16). So several captures were made, to see whether time advances as it does in the demo. Differences finer than 50ms cannot be determined.
- The entering motions right after the window opens (Pricing and Not Found) are over by the time they can be captured, because the first frames are slow in a runtime_shaders build. For these two, the values in the original code and in the gallery's code were compared.
- With this Mac's "Reduce motion", the CSS transitions and animations of the demo become 0.01ms (`@media (prefers-reduced-motion: reduce)` on line 88 of `src/styles/index.css`). framer-motion was measured as before in a window where `matchMedia` was overridden, and CSS was measured after removing that rule through the CSSOM, only inside that tab.

### Overall

- **Letter spacing**: the components' `tracking-*` was drawn with the shared `text::TrackedText`, for one-line text, for text that wraps and for text cut short with "…". The spacing of easyui.site's body, `p` and `h*` (such as -0.011em) is not drawn, as the integrator's session decided. Text without `tracking-*` is therefore still 1 to 5px wider than in the demo (Depth Corridor's description by 3px, Payment Receipt Printer's TOTAL: by 1px).
- **Keyframes without an ease**: framer-motion moves keyframes whose transition has no `ease` with ease-out (0, 0, 0.58, 1). It is applied per segment for scale, and once per cycle for opacity. The ring of Dependency Trace was measured in the demo frame by frame, and this form matched with an error within 0.0005. In the earlier work it had been ease-in-out.
- **Using `TrackedText::wrap()` in a `flex_col().items_center()` box**: at 0d02144 the heading ran out of the box without wrapping (at 136ce8f the 1st line was 598px, breaking narrower than the demo's 659.5px). Pricing's heading was put in a block box, as in the demo, so that it wraps. After f46b701 (eca0984) it still breaks at the same place.

### Results by component

#### Airport Matrix Clock

- Same: the box 576×287, the text and the dots, and that a row appears on the frame after Add is pressed and the box becomes 343px (demo 342.5px, with no motion of the height).
- Fixed: nothing.
- Remaining differences: none.

#### Animated Number Morph

- Same: the speed at which the digit columns move on +$1,000 (0.50 to 0.59 at 50ms, 0.94 to 0.96 at 250ms; these are the demo's values at about 120 and 320ms).
- Fixed: a digit's column was made 0.58em of the text size, and `tracking-tight` was drawn. The ink width of the number became 191px (demo 191.5px, 198px before). The difference in the position of each character is within 1.5px.
- Remaining differences: none.

#### Batch Gesture Tray

- Same: the look of the items and the tray, and the motion of the tray appearing (its position and opacity at 0, 50, 100 and 150ms are the demo's values at about 75, 125, 175 and 225ms).
- Fixed: the titles' `truncate tracking-tight` was drawn with `TrackedText::truncate()`. The ink widths of the 4 titles are now within 0.5px of the demo (they were 6 to 7px wider before).
- Remaining differences: the translucent background of the tray (the same as in the earlier comparison).

#### Density Lens

- Same: the look (the only difference from the earlier image is in the pixels at the edges of the letters of "STATUS: HEALTHY"), the lens width 140px, and that the width and the opacity advance alike on the spring (450, 28, 0.2).
- Fixed: nothing.
- Remaining differences: the same as in the earlier comparison.

#### Dependency Trace

- Same: the look (difference from the earlier image: 0).
- Fixed: the size and opacity of the ring of the selected node were made ease-out ("Keyframes without an ease" above).
- Remaining differences: none.

#### Depth Corridor

- Same: the space between the lines (within 0.5px), and the motion of the cards on "next" (`springSmooth`; it matches within the launch-to-launch variation of ±40ms).
- Fixed: the title's `tracking-tight` was drawn. The ink width of the title became 134.5px, the same as the demo.
- Remaining differences: the description and the green line are 3 to 5px wider (because the body's spacing is not drawn).

#### Expandable Data Row

- Same: the look (difference from the earlier image: 0), and the motion of the 2nd and 3rd rows when the 2nd row is pressed (18% at 0ms, 55% at 50ms, 90% at 250ms; from 0 to 250ms the demo's time also advances by 239ms).
- Fixed: nothing.
- Remaining differences: none.

#### Not Found

- Same: the space between the lines of text (label to heading 33px, heading to description 63.5px, description to path 47.5px; demo 33, 63 and 48px), the 8° tilt of the "×", and the values of the entering motion (0.6s, ease [0.23, 1, 0.32, 1], delays 0.15 to 0.58s).
- Fixed: nothing. Compared with the earlier image, the illustration moved up by 2.5px and the text by 0.5px (because of changes to the shared parts).
- Remaining differences: none.

#### Payment Receipt Printer

- Same: the position of the total's row and the barcode (within 0.5px), the barcode 200px, the progress of the paper (from 450 to 1300ms, at the same speed as the 2.4s curve of ease [0.16, 1, 0.3, 1]), and that in the light theme POS-8000 cannot be seen on the black printer (the demo is also rgb(10,10,10)).
- Fixed: the `tracking-tight` of the printer's name and of the text below the merchant's name was drawn (the ink widths 49px and 109px are the same as the demo). The LED's blinking was made ease-out.
- Remaining differences: the time from the press to when the paper starts to move varies greatly from launch to launch (300ms after the press, 31 to 64% of the paper is out), so it could not be compared with the demo more finely than 100ms. The images from 450 to 1300ms lie on the demo's curve if the capture delay is taken as 150 to 170ms (about 70ms for the other components). The wait of 150ms, the 2.4s and the ease are the same as in the original code, so the code was not changed.

#### Pricing

- Same: the ink width of the price 84px, and the values of the entering motion (`springSmooth`, with Pro 0.05s later).
- Fixed: the `tracking-[-0.035em]` of the price and the heading was drawn. The heading's box was made a block box, as in the demo. When a long heading was temporarily passed and captured, the 1st line was 658.5px and the 2nd line 341px, breaking at the same place as the demo (659.5px and 342.4px). The gallery's demo has no heading.
- Remaining differences: none.

#### Pull to Refresh

- Same: that after pulling and releasing it stops at 48px and, after the waits of 1100ms and 380ms, returns with the spring (260, 28, 0.85) (3px at 1800ms; demo 0px at 2007ms). The return right after the release (64.5px at 80ms, 53px at 160ms) also lines up with the demo once the capture delay is added.
- Fixed: the `tracking-*` of the value, the change, the range tabs and the text shown while pulling was drawn. The ink width of the value became 177.5px, the same as the demo.
- Remaining differences: none.

#### Recovery Ledger

- Same: the look, that v2 moves down by 57px when v3 is opened (demo 57.2px), and the speed of that (it matches within the launch-to-launch variation).
- Fixed: nothing.
- Remaining differences: none.

#### Selection Basket

- Same: the outer box 340px, the motion of the row of actions appearing (the images at 0, 50, 100 and 150ms are the demo's values at about 73, 130 and 180ms), and that the names in the selected rows are white in the light theme (the demo is also rgb(255,255,255)).
- Fixed: the row of actions was made to scroll horizontally, as with `overflow-x-auto`, and the shared `Scrollbar` is shown below it while it overflows. The height of the row became 58px, the same as the demo, and its top edge is 269px from the top of the outer box.
- Remaining differences: it does not scroll to an action focused with Tab.

#### Wallet Card

- Same: the shadow in the light theme (its darkness from 2 to 70px below the card's bottom edge is within 3 levels), and the color of the light (within 0 to 6 levels at 6 places). The differences from the earlier image come from the fix to the shared shadow.
- Fixed: the button's 1px lift on hover and its 0.98 when pressed now change at once, as in the demo (Tailwind's `translate-*` and `scale-*` use CSS's `translate` and `scale`, which are not in the button's `transition-[transform,filter,box-shadow]`). The brightness and the shadow still take 150ms. The `tracking-*` of the text was drawn, and the ink width of the balance became 164px, the same as the demo.
- Remaining differences: none.

## What AGENTS.md left open, and what was chosen

- **The group's shared parts**: `src/showcase.rs` was created as `mod showcase;` (private). It holds functions that only the group's components use.
  - `tab_stop`: holds the `FocusHandle` of a tab stop under a key made from the component's id
  - `pointer` and `Pointer`: the hover and pressed states
  - `scale_box` and `RemScaled`: growing and shrinking
  - `tracked_mono` and `tracked_text`: letter spacing
  - `gradient_at`: the color calculation of a gradient with 3 or more colors
  - `pulse_opacity`: Tailwind's `animate-pulse`

  Reason: 2 or more components needed the same calculation. The shared parts (such as `motion`) must not be changed, so these were placed in the group.
- **Escape in Batch Gesture Tray**: `cx.observe_keystrokes` listens to the keys of the window the component is in. Reason: EasyUI listens to `keydown` on `window` and clears the selection wherever the focus is. The listener's `Subscription` is held in the state of `window.use_keyed_state`, so the component stays a `RenderOnce`.
- **The `FocusHandle` of a tab stop**: it is held in `window.use_keyed_state`, under a key made from the component's id (`showcase::tab_stop`). Reason: the component can stay a `RenderOnce`. The group has no text input component.
- **The order of the cards in Depth Corridor**: the cards are drawn from the farthest one, so GPUI's Tab order (the order of drawing) is not the order of the original DOM. Elements without a size were placed before the cards, in the order of the cards, and made the tab stops. When a card is pressed, the focus moves to its element. Reason: changing the order with `tab_group` would put the elements in the group behind the other elements that come later in the window.
- **When Pull to Refresh does not start a pull**: it does not start when the pressed element took the focus (`window.default_prevented()`). Reason: this is close to EasyUI's `target.closest('button')`, and works the same for buttons in content passed as children.
- **The focus on Not Found's heading**: the focus moves to the heading when the page opens, but no ring is shown. Reason: on easyui.site this page is reached by pressing a link, so Chrome does not apply `:focus-visible` to the focus moved by `focus()`. `is_focus_visible` is also true only when the focus moved with Tab.
- **Rings with ring-offset**: Tailwind's `ring-2 ring-offset-2 ring-offset-X` draws, outside the box, a 2px band of X and outside that a 2px band of the ring's color. It was drawn with two `focus::outline`s laid over each other.
- **Rings on the gallery pages**: the ring of Select all on Selection Basket's page is a div drawn in the page. Reason: when it was made, `focus::outline` and `focus_visible` were `pub(crate)` and could not be called from examples. Animated Number's page was changed to `focus::outline_with_border` in the third round of work.
- **The time zones of Airport Matrix Clock**: the rules of the 7 time zones were written in the code. Reason: adding a dependency crate changes `Cargo.lock`, and the commands with `--locked` would no longer pass.
- **The content of Density Lens**: it is taken as a function that builds elements. Reason: a GPUI element can be drawn only once, so it has to be built again for the magnified copy.
- **Not Found's gallery page**: `.path("/components/not-found")` was passed. Reason: the demo on easyui.site shows the browser's location (the path of that page). As in the demo, it was set to `include_document_metadata(false)`.
- **Pricing's Pro button in the light theme**: as written in the differences from EasyUI above, it has the color in EasyUI's comment.
- **Operating Pull to Refresh**: it is dragged with the mouse instead of touch. A refresh also starts when the speed at release is over 0.35 px/ms (the same value as EasyUI's speed check).
- **EasyUI behavior ported as it is**: the repeating of Payment Receipt Printer's LED and the position of Wallet Card's light behave that way in EasyUI too, so they were ported without being fixed.

## Requests for the shared parts

The integrator is asked to consider putting the following in the shared parts. They are now in `src/showcase.rs`.

- Select all of Selection Basket in the gallery shows its focus ring as a div drawn in the page. `focus::focus_visible` can now be called from examples, so this can be replaced.
- Tailwind's `ease-out` (cubic-bezier(0, 0, 0.2, 1)) in `motion::Easing`. The current `Easing::EASE_OUT` is CSS's `ease-out` (0, 0, 0.58, 1), and Pricing has a constant of its own.
- A function that holds the hover and pressed states under a key made from the component's id (`pointer`). It is needed every time `whileHover` and `whileTap` are ported.
- The color calculation of a gradient with 3 or more colors (`gradient_at`). `gpui::linear_gradient` takes at most 2 colors, so this is needed when drawing on a canvas.
- An element that reproduces letter spacing (`tracked_text`). It places the characters apart, one by one.

In the third round of work, the following 3 were sent to the integrator's session and went into the shared parts.

- `focus::outline_with_border` (6a2afd0): on a box with a border, `focus::outline` was drawn further inside by the width of the border, because taffy places absolute children from the inside of the border.
- Saving the gallery's images in sRGB (5a905e3): images were saved with their Display P3 values, and highly saturated colors came out pale (#00d492 became #60d197).
- The overflow of grid items (Density Lens) and the typefaces of easyui.site's `p` and `h*` were passed on to the other groups.
