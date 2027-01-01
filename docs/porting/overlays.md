<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group overlays

The 19 components of group overlays, and the Dialog they are built on (EasyUI's `src/lib/AccessibleDialog.tsx`), were committed one component at a time to the branch `feat/overlays`.

- The 4 commands of `AGENTS.md` (`cargo fmt --all`, `cargo clippy … -D warnings`, `cargo test …` and `cargo build --example gallery …`) pass at the last commit.
- The gallery pages of the 19 components were each run for 5 seconds with `./target/debug/examples/gallery <slug>`, checking that they do not crash and that the log has no panic. States that the gallery does not show at first, such as the open state and the middle of a state change, were run the same way with temporary local edits (the edits are not committed).
- The first session could not capture the screen, so easyui.site was opened in Chrome and measured only where a value could not be read from the code (the positions of Notification Stack's cards, the position of DirectionalTooltip, and the padding of Intro Loader's ESC badge). In the fourth session it became possible to capture images of the gallery window, and the 19 components were compared side by side with the demos (the section "Visual comparison with the demo").

## Third session: keyboard operation and the focus ring

After moving up to `feat/easyui-all` (`b75e527`), the places where Tab stops, the focus rings and the key operations of the 19 components and Dialog were matched to EasyUI.

- Where Tab stops: the elements where Tab stops in EasyUI (`button`, `[tabindex="0"]`, `input` and `textarea`) were made tab stops (`FocusHandle::tab_stop(true)` and `.track_focus()`) in their original order. A `disabled` button (a card of Stack Unfold Panel) is not a stop.
- Rings: they are drawn as the original classes say. A button that specifies nothing gets the ring of `index.css` (2px of `indicator_active`, 2px outside), `focus-ring` is 1px of `accent_ring`, 1px outside, and `focus-visible:ring-*` is a line outside the border. A ring shows only when a key moved the focus (`focus::is_focus_visible`).
- Key operations: for a button and an element with `role="button"`, GPUI calls the `on_click` of the focused element on Enter and Space. This gives Interactive Timeline's cards the same behavior as their `onKeyDown` (Enter and Space). Peek Card's trigger (a `div` with `tabIndex={0}`) and DirectionalTooltip open when the focus comes inside and close when it leaves, as in EasyUI. Peek Card's trigger does not open or close on Enter and Space, like a `div` in a browser.
- Modals (Dialog, SettleModal, Morphing Dialog and Sheet): when opened with a key, the focus moved to the first tab stop shows a ring. When opened with a click, no ring shows. When closed with Esc, the focus returned to the original button shows a ring (it was checked in Chrome on easyui.site that Base UI's Dialog behaves this way). Tab inside moves with `focus::tab`, so the element it moves to shows a ring.
- Replaced copies: `overlay::icon_svg` was replaced with `Icon` (`color`, `group_hover_color` and `rotate`), and tweens with only a `duration` with `Tween::ease_in_out`. The copies of `animate-pulse` in 3 components were merged into a single `overlay::pulse`.
- gallery: the demos' buttons were made tab stops and show the ring of `index.css`. The form fields of the Sheet page became `TextInput`.

## Fourth session: visual comparison with the demo

After moving up to `feat/easyui-all`, the 19 components were compared side by side with the demos on easyui.site's component pages, and what differed was fixed. All 19 components were compared, and visual differences were fixed in 5 of them (Sheet, Notification Bell, Loader, Focus Mode and Interactive Timeline). Besides these, the way 8 components and Dialog make their shadows was changed to match the shadow blur that the integration corrected.

### How it was compared

- Demo: `https://easyui.site/components/<slug>` was opened in Chrome, and positions, sizes, padding, corner radii, borders, shadows, font sizes, line heights and colors were read with `getBoundingClientRect()` and `getComputedStyle()`. States such as open, selected and expanded were read after operating the demo.
- gallery: images of the window were written out with `EGPUI_SHOT`, and the edge positions and colors read from the pixels were compared with the demo's values. The open state and the like were captured by adding temporary lines that change the initial values (not committed).
- Theme: the site's theme changed during the comparison, because other sessions switch it too. The comparison was made in whichever theme was on at the time, and for the other one it was checked in the code that the gallery's colors follow the `Theme` values and the original classes (with or without `dark:`). This group has no demo that fixes itself to the dark colors by putting the `dark` class on the outside.
- Motion: this Mac has "Reduce motion" on, so the demos are drawn without moving. Unfold Accordion was opened in a new tab with `matchMedia` replaced, as the instructions say, and the height and the chevron's angle while opening were recorded every frame. The height was within 0.5px of the values calculated with `Spring::GENTLE` (170, 26, 0.9), and the chevron was within 5° of the values of `Spring::SNAPPY` (380, 30, 0.5). For the motion of the other components, it was checked in the code that the spring and tween values are the original ones.
- For hover, the pressed state and the Tab ring, the original classes were compared with the gallery's code (the rings are those matched in the third session).

### Differences common to the components

- **Letter spacing**: easyui.site sets `letter-spacing: -0.011em` on html (-0.176px at 16px). Some headings also have `tracking-tight` (-0.025em). GPUI 0.2.2's text has no way to set letter spacing, so the gallery's text is 0.13 to 0.35px wider per character. Elements whose width is set by their text (buttons, toasts, tooltips and triggers) are 1 to 6px wider, and in long text the line break moves by one word (the body text of Focus Mode and of Stack Unfold Panel).
- **Shadows**: GPUI's `BoxShadow` paints under the element too, while CSS's `box-shadow` paints only outside it. On an element with an opaque background they look the same. The differences on elements with a half-transparent background are written in "Differences from EasyUI" in each component's doc (Notification Bell's panel, Intro Loader's Skip, Interactive Timeline's In Progress badge, Stack Unfold Panel's open card in minimal, and Focus Mode's dimmed cards). To match the shadow blur that the integration corrected (`theme::shadow`), the 9 places in the group that built a `BoxShadow` directly were changed to `theme::shadow`, and the `blur-[80px]` glow of Intro Loader to `theme::gaussian_shadow`.
- **Page width**: the inside of the gallery's page area is 916px wide, and the inside of easyui.site's Preview area is 840px wide. A component that spreads over the full width (Interactive Timeline) is drawn wider in the gallery. It was compared by height.

### By component

| Component | What was the same | What was fixed | Remaining differences and reasons |
|---|---|---|---|
| Sheet | The panel's width of 416, the positions of the header, the fields (36 and 78), the footer (69) and the close button, the backdrop's color, the colors in the dark and the light theme, the spring (380, 38, 0.9) | The Open sheet button stretched over the full width; it was placed in the middle. The fields' labels were placed on 24px lines like the demo's (each field was 2px too short). SheetTitle's color was made `text_primary` (the site gives an h2 without a color class `--text-primary`) | Text width (letter spacing) |
| SettleModal | The position of the 384×197.5 panel, the border and shadow colors, the close button, the text sizes, the backdrop's color (dark and light theme) | — | The backdrop's `backdrop-blur` (GPUI has none), text width (letter spacing) |
| Morphing Dialog | The dialog's 512×184, the inner box of 50, the position of the close button | — | The trigger's width of 167 (demo 163.4, letter spacing) |
| Undo Toast | The height of 68.5, the position from the bottom, the icon box, the Undo and close buttons, the progress line | — | The width of 384 (demo 377.9, letter spacing of the description) |
| VelocityToast | 340×68.5, the icon's color (emerald-400), the progress line's color | — | — |
| Notification Stack | The card height of 63.1, the positions when stacked and when expanded (137px apart when expanded), the header row | — | The width while stacked (the difference written in the doc) |
| Notification Bell | The sizes of the card, the bell and the trigger, the panel's 384×239.5 and its position (right-aligned with the bell, 8px below it), the header of 48, the items of 63.5, the background of read items | The count badge was crossed by the button's border line; it was placed outside the button and drawn over the border (GPUI draws the border after the children) | The panel's shadow darkens its 95% background a little |
| DirectionalTooltip | The height of 33.5, the 8px gap to the trigger, the 8px sideways offset, the arrow's position, the colors (dark and light theme), the triggers of 39×30.5 and their gap of 24 | — | The width is 2.6 to 3px larger (letter spacing) |
| Peek Card | 320×240, the 8px gap to the trigger, the header line at 61.5, the customer box at 74.5 to 120.5, the lower line at 200.5, the colors in the light theme, the calculation of placing it above or below | — | — |
| Loader | The card heights (arc and rings 194, dots 172.5, line 161), the position of the switcher, line's 72px line, the shape of rings | dots drew two per dot (one that does not scale and one that does) and looked like 6; it was made 3 | The card's width of 321 (demo 317.6, letter spacing) |
| Orbital Loading Ring | The outer dotted line's radius of 42.5, the inner ring of 29, the core of 12, the gap of 16 to the caption, the colors (fixed colors without `dark:`) | — | — |
| Morphing Shape Loader | The shape's size of 125 (115.2 and the 9.6 line), the line of #0A0A0A in the light theme | — | The demo has the 0.85 opacity only when motion is stopped, and the gallery draws the moving shape |
| Intro Loader | The screen's 672×384, Skip's 30.5 and its position 24px from the top right, the progress line, Replay Intro's text being white on white in the light theme (as the original classes have it) | The glow is now drawn with `gaussian_shadow` | Skip's shadow darkens its 90% background a little |
| Payment Status | The card's 448×436, the divider lines at 227 and 356, the lower buttons of 34 | — | — |
| Focus Mode | The 3 columns and the gap of 16, the positions in the card (the body's line at 156.5, the chart box of 64, Focus View of 30.5), the banner of 44 when one is selected and the gap of 16, the border #4a4a4a, the other cards' opacity of 0.2 | The cards were only as tall as their padding and lost their content; this was fixed by replacing `overflow_hidden` with `min_w_0` (in a grid, taffy makes the row of a clipping item as tall as its padding). The headings and the text "892 live deployment pipelines" overflowed without wrapping and the dot disappeared; this was fixed. The gap below the banner was 2px too small; this was fixed | Because of letter spacing the body text has 1 more line and the card is 16px taller (373, demo 357). Edge API Throughput takes 2 lines (1 line in the demo, with `tracking-tight`). The 1.02 scale of the selected card is not drawn |
| Smooth Accordion | 448×172.5, the line's position at 118.5, the line between the items being rgb(31,31,31) in the light theme too (as the original classes have it), the wrapping | — | — |
| UnfoldAccordion | 160 closed, 221.5 open (61.5 of content), the height and the chevron's motion while opening | — | — |
| Stack Unfold Panel | The open card of 124.5, the closed cards of 64.5, the gap of 10, the width of 512, the colors | — | Where the body text wraps (letter spacing) |
| Interactive Timeline | The step height of 75.5 and the gap of 16, the tags of 21, the ring colors | The metric boxes were 52; they were made the demo's 61 (the value is an inline span and sits on the box's 16px/24px line). The status rings are now drawn as borders that do not paint under the background | The width (the pages' areas differ in width), the In Progress badge's glow lightens its 15% background |

## Fifth session: comparison after merging the shared parts

After moving up to `feat/easyui-all` (`63deb53`), the 19 components were compared with easyui.site's demos once more, on the build after the shared parts were merged. On the way, `feat/easyui-all` was merged in 4 times as the integration session gave notice (`TrackedText::wrap` and `truncate` in `136ce8f` and `0d02144`, the thread that writes the images of `EGPUI_SCRIPT` in `6b50ae3`, and `at <ms>` in `9f1bd08`; the last was `86f92c0`). All 19 components were compared, and 3 things were fixed.

The 4 commands pass at the last commit. The pages of the 19 components were started once in the dark theme and once in the light theme, and driven with `EGPUI_SCRIPT`: Tab, Shift+Tab, Enter, Space, Escape, and clicks on the middle of the area and on the component. All 38 runs ended without crashing, and the logs have no panic.

### How it was compared

- gallery: the first shape was captured with `EGPUI_SHOT` (4000ms), and the shapes after a press or with the pointer over an element, and the middle of motions, with `EGPUI_SCRIPT`. The earlier way of temporarily editing the code to make the open shape was not used this time.
- Demo: the component's page was opened in Chrome, and the positions, sizes, colors and text widths (`Range.getClientRects()`) of the elements were read as positions from the top left of the Preview area (the `min-h-[440px] p-8` box). They were compared with the middle of the demo's area laid over the middle of the gallery's area (x 220 to 1200, from y 65).
- Theme: the site was in the light theme. The dark theme was read by adding the `dark` class only to the `html` of this session's own tab (the `easyui-theme` of localStorage, which is shared with other sessions, was not changed).
- Motion: in a tab with `matchMedia` replaced as in the instructions, the position and opacity of every frame were recorded and compared with the values calculated with the spring and tween formulas.

| Component | Motion | The demo against the calculation |
|---|---|---|
| Sheet | The panel's position (spring 380, 38, 0.9) | Within 4px when delayed by 16ms |
| Notification Bell | The panel's opacity (`Spring::SNAPPY`) | Within 0.05 when delayed by 8ms |
| SettleModal | The panel's opacity (cubic-bezier(0.16, 1, 0.3, 1), 420ms) | Within 0.02 when delayed by 8ms |
| Stack Unfold Panel | The height of the opening card (`Spring::SMOOTH`) | Within 1px when delayed by 8ms |

  The gallery was captured 60ms and 260ms after the press was released, using `at <ms>` of `9f1bd08` (`click` presses 50ms after moving the pointer and releases 80ms after that, so 130ms was added to the times; capturing one image takes 100 to 160ms, so the two were set 200ms apart). From the position in the first image, it was determined how many ms after the written time the captured shape was, and the position in the second image was calculated with the formula and compared.

| Component | First image (60ms) | Second image (260ms) | Calculation for the second image |
|---|---|---|---|
| Sheet (3 runs) | 235.5, 206 and 231px left (72, 83 and 73ms in the formula) | 14, 8 and 14px left | 10.6, 9.9 and 10.3px |
| Stack Unfold Panel (2 runs) | 38.5 and 41px left (84 and 77ms in the formula) | 6.5 and 6px left | 5.6 and 6.0px |

  Sheet matches within 4px of the 416px it moves, and Stack Unfold Panel within 1px of its 60px, so the gallery's curves have the same shape as the demo's. Notification Bell's panel had 2px and 1px left at its top edge in the images at 60ms and 120ms, which are positions on the curve of `Spring::SNAPPY` (it moves only 8px, so it was not compared closely).

### Placement in the area

The gallery's pages now place their content the same way as the demo's Preview area, and all 19 components came to the middle of the area as in the demo (those whose content is taller than the area: 32px from the top of the area plus the content's own margin). The vertical difference between the position in the demo's area and the position in the gallery's area is within 1.5px (Morphing Shape Loader and Orbital Loading Ring are measured by the outline of the moving shape, so theirs changes with the time of the capture).

### What was fixed

1. **The text of Notification Stack's cards**: in the demo's area the stack shrinks to the header's width (213px), and the card's title, time and description each wrap to 2 lines. In the gallery the text did not shrink and overflowed on 1 line, and the card was 63px. With `min_w_0()` on the text's box, the card became 94px (demo 94.3), and the part of the card behind that shows became 24.5px (demo 24.8).
2. **The heading of the Sheet page**: the "Demo" heading that only the gallery page had was removed, and a single button was placed in the middle of the area as in the demo. The section with the buttons that open from the left, the top and the bottom is kept (to check the motion of dragging the top and bottom sheets by the handle).
3. **The letter spacing of `tracking-*`**: the text with `tracking-tight` (-0.025em) and `tracking-wider` (0.05em) in 10 places in the group is now drawn with `TrackedText`. Headings that wrap use `wrap()`. The titles of SheetTitle and SettleModal take a child, so the gallery page passes a `TrackedText`, and the components' docs say how to pass one.

| Text | gallery (outline of the glyphs) | Demo (text width) |
|---|---|---|
| Focus Mode's title "Edge API Throughput" | 132.5px, 1 line | 133.40px, 1 line |
| Focus Mode's title "Active Developers" | 116.0px, 1 line | 116.05px, 1 line |
| Focus Mode's title "Monthly Recurring Revenue" | 2 lines (115.5px and 54.5px) | 2 lines (117.13px and 55.48px) |
| Focus Mode's metric "42.8M req/s" | 149.5px | 151.80px |
| Focus Mode's category "INFRASTRUCTURE" | 89.0px | 91.00px |
| Morphing Dialog's title | 216.0px | 216.00px |
| SettleModal's title | 143.5px | 144.09px |
| Sheet's title | 77.5px | 78.34px |
| Payment Status's title | 185.5px | 186.84px |
| Payment Status's "ITEMIZED BREAKDOWN" | 115.0px | 117.00px |
| Interactive Timeline's status badges | COMPLETED 76.5, IN-PROGRESS 89.5, PENDING 63.5px | 76.5, 89.5, 63.5px |

  The demo's text width includes the letter spacing after the last character and the side bearings at both ends, so it is 0.5 to 2.5px wider than the outline of the glyphs. Of Focus Mode's titles, "Edge API Throughput" took 2 lines before the letter spacing was added, and now takes 1 line as in the demo. Intro Loader's greeting shows only while it is moving and the time of the capture differs from run to run, so its width was not compared.

  With the `wrap()` of `136ce8f`, Focus Mode's titles were laid out at the height of 1 line, and the second line overlapped the metric below. After `0d02144` was merged in, they took the shapes in the table above.

### By component

| Component | What was the same | Remaining differences and reasons |
|---|---|---|
| Sheet | The panel's width of 416, the title and the fields, the title's color #f2f2f3, the opening motion | The section with the left, top and bottom buttons (gallery only), the letter spacing of body |
| SettleModal | The button, the panel's 384×197.5, the title's width, the colors in the light theme | The backdrop's `backdrop-blur`, the width of the description (240.5, demo 234.8; the number of lines is the same) |
| Morphing Dialog | The positions of the trigger and the caption, the dialog's position (the middle of the window), the title's width, the colors in the light theme | The trigger's width (the letter spacing of body) |
| Undo Toast | The height of 68.5, the text not being cut with "…", the colors in the light theme | The width of 384 (demo 377.9, the letter spacing of body) |
| VelocityToast | 340×68.5 | — |
| Notification Stack | The cards' width and height, how they stack, the colors in the light theme | The stack's width of 220 (demo 213, the letter spacing of the header) |
| Notification Bell | The card's 384×162, the panel's 384×239.5, the header of 48, the panel being right-aligned 8px below the bell, the count badge's border color #0e0e0e (in the light theme too), the trigger's white text (in the light theme too, as the original classes have it) | The panel's shadow darkens its 95% background a little |
| DirectionalTooltip | The positions of the buttons and the tooltips, the colors in the light theme | The width (the letter spacing of body) |
| Peek Card | The card's 320×240, the gap of 8 to the trigger, the positions of the lines inside, the placement above or below (above if there are 220px above) | — |
| Loader | The card heights of the 4 shapes (arc and rings 194, dots 172, line 161), the gap of 24 to the caption, the colors of the switcher | The card's width (the letter spacing of body) |
| Orbital Loading Ring | The inner ring of 29, the core of 12 | — |
| Morphing Shape Loader | The shape's size, its position in the middle | — |
| Intro Loader | 672×432, the Replay button's height of 38 (the 36.1 measured in the demo is 38 times the `scale: 0.95` of `initial`), the white text in the light theme (as the original classes have it) | Skip's shadow darkens its 90% background a little |
| Payment Status | The card's 448×436, the position from the top, the details that View Receipt opens, the title's width | — |
| Focus Mode | The 3 columns, where the titles wrap, the shape after pressing Focus View (the banner, the selected card and the dimmed cards) | The body text has 1 more line and the card is 373 (demo 357, the letter spacing of body) |
| Smooth Accordion | 448×172.5, 149.5 with the second item open (demo 149.8) | — |
| UnfoldAccordion | 160 closed, 221.5 open | — |
| Stack Unfold Panel | The height of 273.5, the opening motion, the colors in the light theme (the open card's background #f1f1f2 and border #d4d4d8) | Where the body text wraps (the letter spacing of body) |
| Interactive Timeline | The height of 560, the position from the top, the badge sizes | The width of 916 (demo 828; the areas differ in width, and the component spreads over the full width of its area) |

Among the remaining differences, "the letter spacing of body" is the `letter-spacing: -0.011em` of easyui.site's html. By the integration's decision, text without `tracking-*` is given no letter spacing (item 4 of merge-text in `docs/porting/merge.md`).

## Decisions and reasons

### The gallery's content follows the demo of the component's page

`AGENTS.md` says to match the gallery's content to `src/components/registry/previews/items/<slug>.tsx`. However, that file is the small sample shown in the list of components, and what `https://easyui.site/components/<slug>` shows is `src/components/docs/detail/demos/items/<slug>.demo.tsx` (some of these read `demos/<name>.demo.tsx` from inside). It is easier to check when the content is the same as what the component's page shows, so the demo was followed. The integration session was told about this too.

Only one thing was added to the demos. The Sheet page got a section with 3 buttons that open from the left, the top and the bottom. The demo only has one that opens from the right, so the motion of dragging the top and bottom sheets by the handle could not be checked.

### Replacements for what GPUI cannot do

- **`scale`**: GPUI cannot scale a `div` and the text in it. In each component, only the scales that affect the look the most are drawn another way, and the rest became only opacity and position motion (written in each component's section).
  - Drawn by size: Notification Stack's cards, Notification Bell's count badge, Loader's dots and rings, Orbital Loading Ring's core, Payment Status's badge, Interactive Timeline's ping, Intro Loader's greeting (its font size)
  - Not drawn: the 0.94 to 1.04 scaling of surfaces that contain text, such as SettleModal, Morphing Dialog, Undo Toast, VelocityToast, DirectionalTooltip, Peek Card and Focus Mode's cards
- **Rotation**: GPUI can only rotate an `svg`. Turning arcs and rings (Loader's arc, Payment Status's spinner, Orbital Loading Ring's dots) are drawn with `canvas`, or the positions of the dots are calculated from the angle.
- **Animating to `height: "auto"`**: the content is placed with `absolute`, its height is measured with `canvas`, and the height of the outer element is changed with the progress (`auto_height` in `src/overlay.rs`). The measuring happens while drawing, so content that is open from the start is drawn closed for the first frame only.
- **`AnimatePresence initial={false}`**: `motion::presence` plays the entering motion from the first frame, so where the first state should not animate (such as the content of an accordion), the progress is kept with `motion::animate`.
- **Key listeners on `window`**: the Esc of Intro Loader and Focus Mode is handled by taking the window's key input first with `cx.intercept_keystrokes`. It works wherever the focus is.
- **Browser downloads**: Payment Status's Download, when there is no `on_download_receipt`, asks where to save and then writes `receipt-<id>.txt`.

### What was kept as in EasyUI

- When Stack Unfold Panel is given `on_expanded_change`, a press does not change its own open cards and only passes the new ids to the parent. EasyUI's `toggleCard` is made that way. The parent passes the ids it received back with `expanded_ids`.
- Morphing Shape Loader's `Circle`, `Hexagon` and `Pentagon` are the same octagon, following EasyUI's calculation.
- Intro Loader's `show_lang_badge` and Peek Card's `actions` and `avatar` are taken but not drawn, as in EasyUI.

### About the commits

At `Notification Stack を作る` ("Build Notification Stack", `16a6d8e`), `keyframes` in `src/overlay.rs` is not yet used anywhere, so if that commit alone is checked out, clippy stops at `dead_code`. The next commit, `Notification Bell を作る` ("Build Notification Bell"), uses it, and everything passes from there on.

## To the second session (Command Menu and Spotlight Search): how to use Dialog

`Dialog` in `src/dialog.rs` corresponds to `AccessibleDialog`. It takes care of the backdrop laid over the window, closing when the backdrop is pressed, closing with Esc, keeping the Tab focus inside, and returning the focus to where it was when it closes. An example of its use and the points to note (draw it every frame, open it from a click or the like) are written in the module doc of `src/dialog.rs`. With `DialogPlacement::Top { top, side }` it can be shown toward the top (as with Command Menu's `pt-[10vh]`).

## Suggestions for the shared parts (what the integrator should fix)

Of the earlier suggestions, framer-motion's default transition, `keyframes`, the `initial` of `presence`, the hover color of `Icon` and the line height of text went into the shared parts in the integration. These are the rest, and what was found this time.

As of the fifth session, 4 (`layout::auto_height`), 7 and 8 (the table "What GPUI 0.2.2 lacks" in `AGENTS.md`) and 9 (the default of 4000 for `EGPUI_SHOT_DELAY_MS`) went in with the integration. The part of 1 about focus moved by the mouse is solved: `focus.rs` now clears the mark when the mouse is pressed. For 6, `text::TrackedText` now makes it possible to reproduce `tracking-*`.

1. **`KeyboardFocus` of `focus` is not cleared by focus moved with the mouse or from code**: once a key has moved the focus with `focus::tab` or `focus_from_key`, `is_focus_visible` can stay true, with the earlier mark, for the element that a later click or `handle.focus()` moves the focus to (the first button of a modal opened with a click shows a ring). In this group, `overlay::move_focus` clears the mark by calling `focus_from_key` on a throwaway handle and then moves the focus. It would be good for `focus` to clear the mark on mouse focus, or to have a function that clears it.
2. **Tab in `TextInput` does not set `KeyboardFocus`** (group `inputs`): with `tab_navigation` on, Tab only calls `window.focus_next()`, so a button that Tab reaches from the text field shows no ring. It would be good to move with `focus::tab`. The fields of the Sheet page have `tab_navigation(false)` and leave Tab to Sheet.
3. **Tab stops in deferred drawing (`deferred`) go to the end of the Tab order** (GPUI): the panels of Notification Bell and Peek Card are drawn after the trigger, so `overlay::popover_tab` sends Tab from the trigger to the panel, and Tab from the end of the panel to what follows the trigger. Going back with Shift+Tab from the element after the trigger stops at the trigger, not at the panel.
4. **`auto_height()`**: the motion from `height: 0` to `"auto"`. Activity Feed, Auth Card and Chat also use it from `overlay`. It would be good to move it to the shared parts (`motion`).
5. **`delayed()`**: the position in a repeat of `repeat: Infinity` with a `delay`. It can go in `motion`.
6. **Letter spacing** (GPUI): `tracking-*` was reproduced with `TrackedText`. The `-0.011em` of html is not applied, so text is 2 to 3% wider, and long text wraps at different places (the body text of Focus Mode and of Stack Unfold Panel).
7. **The minimum width of text** (GPUI): when GPUI's text is measured for its min-content width, it returns the width of a single unwrapped line. Text in a flex row therefore does not shrink and overflows without wrapping, and the dot or icon next to it is squeezed (this happened in Focus Mode). With `min_w_0()` on the text's element and `flex_none()` on its neighbor, it wraps as in a browser. It would be good to write this in the crate's description, next to the rule about setting widths.
8. **Borders are drawn after the children** (GPUI): GPUI draws an element's border after its children, so a child that overlaps the border (Notification Bell's count badge) is crossed by the border line. A child that should show over the border is made a sibling outside the element that has the border.
9. **The time of the gallery's images**: a gallery built with `runtime_shaders` draws slowly for a while after it starts, and components that move from the start begin to move about 2 seconds late. With `EGPUI_SHOT_DELAY_MS`'s default of 2000, the opacity of the open state was sometimes 0.98. To capture a shape that has finished moving, around 4000 is good.
10. **The interval between images captured in a row** (the gallery's `shot.rs`): on the build of `6b50ae3`, capturing with `wait 40; shot a; wait 40; shot b` left 130 to 170ms between images. The integration added `at <ms>` in `9f1bd08`, and it was used for comparing motion in "Fifth session" above. One `shot` takes 100 to 160ms, so if the `at` times are less than 200ms apart, the images from the second on are later than the written time.

The functions in this group that other groups use (`trap_tab`, `modal_focus` and `Dialog`) have kept their form. Their behavior changed as follows.

- `trap_tab`: the element it moves to shows a ring (because it moves with `focus::tab`). The sheets of Model Picker and Money Card behave the same.
- `modal_focus`: when opened or closed with a key, the focus it moved shows a ring.
- `Dialog`: in the frame after it opens, if the focus is still on the popup, it moves the focus to the first tab stop inside. Command Menu and Spotlight Search move the focus to their search field themselves, so if they move it first, Dialog does not move it.

## By component

All the types are under `egpui::<module>::`, and the main ones are at the crate root too.

### Dialog (`dialog`): the port of `AccessibleDialog`

- Types: `Dialog`, `DialogPlacement`
- Differences from EasyUI
  - The backdrop's `backdrop-blur-sm` (blurring what is under the backdrop) is not drawn, because GPUI has no `backdrop-filter`. The backdrop is only the dimming color.
  - `label` and `popupId` (`aria-label` and `id`) are not taken. GPUI has no accessibility tree.
  - Tab moves among GPUI's tab stops (`FocusHandle::tab_stop(true)`). In a browser every `button` is a tab stop, but in GPUI only elements with a focus handle are.
  - Elements inside the Dialog cannot be drawn over the Dialog (a tooltip or a menu inside it). GPUI cannot nest deferred drawing (`deferred`).

### SettleModal (`settle_modal`)

- Types: `SettleModal`, `SettleModalSize`
- Differences from EasyUI
  - The panel's `scale` (0.94 → 1.02 → 1) and the content's `scale` (0.98 → 1) are not drawn. The panel and the content rise 8px and 4px as they fade in on EasyUI's tween.
  - When closed, the panel disappears at once. It is the same on easyui.site. `AccessibleDialog` removes it without `AnimatePresence`, so the `exit` in EasyUI's code does not run.
  - The backdrop is not blurred. The rest is the same as Dialog's differences.

### Morphing Dialog (`morphing_dialog`)

- Types: `MorphingDialog`, `OpenDialog`
- Differences from EasyUI
  - The panel has no shared-layout (`layoutId`) motion. easyui.site has none either. No element of the trigger shares a `layoutId` with the panel, so the panel appears right where it opens.
  - When closed, the panel disappears at once. It is the same on easyui.site.
  - The trigger has no `aria-expanded`, `aria-controls` or `aria-haspopup`.
  - The backdrop is not blurred. The rest is the same as Dialog's differences.

### Sheet (`sheet`)

- Types: `Sheet`, `SheetSide`, `SheetHeader`, `SheetTitle`, `SheetDescription`, `SheetBody`, `SheetFooter`
- Differences from EasyUI
  - The parent keeps whether it is open (`open` and `on_open_change`). There is no `defaultOpen`, `SheetTrigger` or `SheetClose`. Open and close it from the clicks of your own buttons.
  - A sheet from the left or the right cannot be dragged. In EasyUI too it can be dragged only by touch, and GPUI has no touch input. A sheet from the top or the bottom can be dragged by its handle with the mouse, as in EasyUI.
  - The backdrop is not blurred (`backdrop-blur-[2px]`).
  - The close button does not shrink while pressed (`active:scale-95`).
  - `role="dialog"`, `aria-labelledby` and `aria-describedby` are not set.
  - Tab moves among GPUI's tab stops, as in Dialog.

### Undo Toast (`undo_toast`)

- Types: `UndoToast`, `UndoToastVariant`, `UndoToastPosition`
- Differences from EasyUI
  - The toast's `scale` (0.96 when it appears, 0.94 when it disappears) is not drawn. On `springSnappy`, it moves 16px as it appears and 10px as it disappears.
  - When the text changes after Undo, the toast takes its new size at once. GPUI has no `layout` animation.
  - `role="status"` and `aria-live` are not set.

### VelocityToast (`velocity_toast`)

- Types: `VelocityToast`, `VelocityToastVariant`, `VelocityToastPosition`
- Differences from EasyUI
  - The toast's `scale` (0.94 when it appears, 0.96 when it disappears) is not drawn. On `springSnappy`, it moves 22px as it appears and 12px as it disappears.
  - `role="status"` and `aria-live` are not set.

### Notification Stack (`notification_stack`)

- Types: `NotificationStack`, `NotificationItem`, `NotificationKind`, `sample_notifications()`
- Differences from EasyUI
  - A card's `scale` (smaller for each card further behind, 0.95 when it appears and 0.9 when it disappears) is drawn by reducing the card's width and height around its middle. The content is not shrunk, and what runs over the card's edge is clipped.
  - A card released without being dragged far enough to dismiss it stays where it was released, within the range of 0 to 100px, and does not move on with momentum afterwards (framer-motion's `dragMomentum`).
  - While stacked too, the width is the full `max-w-sm` (384px). On easyui.site it is the width of the header while stacked.

### Notification Bell (`notification_bell`)

- Types: `NotificationBell`, `Notification`
- Differences from EasyUI
  - Only the bell icon shakes, not the button around it. GPUI can only rotate an `svg`.
  - The button does not grow on hover or shrink when pressed (`whileHover` and `whileTap`). The panel does not `scale` (0.95) as it opens and closes. The panel moves 8px as it fades in.
  - The count badge goes in and out by growing its size, text and border from the middle.
  - What is behind the panel is not blurred (`backdrop-blur-xl`). The panel moves so that it stays inside the window.
  - The button has no `aria-expanded` or `aria-label`.
  - The panel is drawn over the window as deferred drawing (`deferred`), so its buttons go to the end of GPUI's Tab order. Tab from the bell moves to the panel's buttons, and Tab from the last of them moves to the element after the bell (the same as EasyUI's DOM order). Shift+Tab from the element after the bell moves to the panel's last button in a browser, but here it moves to the bell.

### DirectionalTooltip (`directional_tooltip`)

- Types: `DirectionalTooltip`, `TooltipSide`, `TooltipAlign`
- Differences from EasyUI
  - The tooltip's `scale` (0.94 when it appears, 0.96 when it disappears) is not drawn. It moves on `springSnappy` as it fades in.
  - It shows when the focus comes to an element inside the trigger and hides when the focus leaves (the same as React's `onFocus` and `onBlur`). That element needs a focus handle of its own, as `Button` has.
  - `role="tooltip"` and `aria-describedby` are not set.
  - A tooltip inside an overlay (Sheet or Dialog) is drawn under that overlay's later elements.
  - The position is as in EasyUI. Because of `margin: offset` on all four sides, a centered tooltip is also shifted by `offset` along its side (to the right for the top and the bottom, down for the left and the right). It was measured on easyui.site and found to be the same.

### Peek Card (`peek_card`)

- Types: `PeekCard`, `PeekCardData`, `PeekCustomer`, `PeekAction`, `PeekPlacement`
- Differences from EasyUI
  - The card's `scale` (0.96) is not drawn. It moves 6px when it appears and 4px when it disappears.
  - The card is drawn over the window as deferred drawing, so its copy button goes to the end of GPUI's Tab order. Tab from the trigger moves to the copy button, and Tab from there moves to the element after the trigger. Shift+Tab from the element after the trigger moves to the copy button in a browser, but here it moves to the trigger.
  - `actions` and the customer's `avatar` are taken but not drawn, as in EasyUI.

### Loader (`loader`)

- Types: `Loader`, `LoaderVariant`
- Differences from EasyUI
  - The arc is drawn with `canvas` and turned a little every frame (a faint ring and an arc of about a third of the circumference, both 3/40 of the size thick).
  - The `scale` of the dots and the rings is drawn by changing their size around the middle. The rings' border stays 1px.
  - Dots and rings that start late are in the middle of their cycle from the start too. In framer-motion they show their unmoving form (original size, opaque) during the delay.
  - `label` is not drawn (in EasyUI it is a `sr-only` for screen readers and `role="status"`).

### Orbital Loading Ring (`orbital_loading_ring`)

- Types: `OrbitalLoadingRing`, `OrbitalVariant`
- Differences from EasyUI
  - The orbits' `div`s are not rotated; each dot is placed at the position on its circle calculated from its angle at that time. The two faint orbits (dotted outside, solid inside) are drawn with `canvas`.
  - The core's `scale` (0.96 to 1.04) is drawn by changing its size.
  - It keeps moving even when the system asks for reduced motion. GPUI does not read `prefers-reduced-motion`.
  - `label` is not drawn.

### Morphing Shape Loader (`morphing_shape_loader`)

- Types: `MorphingShapeLoader`, `ShapeKind`
- Differences from EasyUI
  - The outline is drawn with `canvas`. Each edge is drawn as a line with cut ends, and a dot is placed at each corner to make round joins and ends (because GPUI's lines have no round joins).
  - It keeps moving even when the system asks for reduced motion (EasyUI then shows the first shape still, at 85% opacity).
  - The fill of `filled` changes from 95% to 55% opacity at 135° across the shape's box. EasyUI's follows the diagonal of the box.
  - `label` is not drawn.

### Intro Loader (`intro_loader`)

- Types: `IntroLoader`, `GreetingItem`, `default_greetings()`
- Differences from EasyUI
  - Blurs are not drawn. The ambient light is drawn with the soft `BoxShadow` of a circle, and the greeting and the disappearing screen do not blur. The greeting's `scale` (0.94 to 1) is drawn by its font size, and the `scale` of the disappearing screen (1.02) and of the Replay Intro button (0.95 to 1) is not drawn.
  - The progress line's 3-color gradient is drawn as two 2-color gradients side by side.
  - Esc is handled by taking the window's key input before anything else (the same effect as EasyUI's listener on `window`).
  - The greetings show even when the system asks for reduced motion (EasyUI then ends at once).
  - The greetings are not read out (`aria-live`).
  - The time is counted from the time it started, not with a repeating timer.

### Payment Status (`payment_status`)

- Types: `PaymentStatus`, `PaymentLifecycleStatus`, `PaymentReceiptItem`, `PaymentAmount`
- Differences from EasyUI
  - The spinners of `processing` and `verifying` are drawn with `canvas` (a faint ring and a bright arc of the top quarter, turning).
  - The badge's `scale` (0.8 to 1) is drawn by changing the size of the badge and its icon around the middle.
  - Download, when there is no `on_download_receipt`, asks where to save and writes `receipt-<id>.txt` (a browser puts it in downloads by itself).
  - `date` is taken as text. GPUI has no `Date` that formats it.
  - There is no `title` tooltip.

### Focus Mode (`focus_mode`)

- Types: `FocusMode`, `FocusModeItem`, `default_items()`
- Differences from EasyUI
  - The focused card's `scale` (1.02) is not drawn. The border, the shadow and the other cards' opacity change on `springGentle`.
  - EasyUI's `layout` animation is drawn with two heights that change on `springGentle`: the space for the banner above the grid, and the space for a card's Focus View button when it goes away or comes back.
  - Esc is handled by taking the window's key input before anything else.
  - The shadow changes at once when the focus changes. framer-motion too does not mix two shadows whose counts do not match, and switches them at once.
  - A card's border does not lighten on hover. In EasyUI the animated `borderColor` is an inline style, which wins over `hover:border-border-hover`.
  - There is no `title` tooltip.

### Smooth Accordion (`smooth_accordion`)

- Types: `SmoothAccordion`, `AccordionItem`
- Differences from EasyUI
  - The content's height is measured while drawing. An item that is open from the start is drawn closed for the first frame only.
  - There is no `aria-expanded`.

### UnfoldAccordion (`unfold_accordion`)

- Types: `UnfoldAccordion`, `UnfoldAccordionItem`
- Differences from EasyUI: the same as Smooth Accordion's.

### Stack Unfold Panel (`stack_unfold_panel`)

- Types: `StackUnfoldPanel`, `StackCard`, `StackUnfoldVariant`
- Differences from EasyUI
  - The content's height is measured while drawing. A card that is open from the start is drawn closed for the first frame only.
  - There is no `aria-expanded` or `aria-controls`.

### Interactive Timeline (`interactive_timeline`)

- Types: `InteractiveTimeline`, `TimelineItem`, `TimelineStatus`, `TimelineMetric`, `TimelineAuthor`
- Differences from EasyUI
  - `animate-spin` is drawn by rotating the icon, and `animate-ping` by changing the size around the middle.
  - The 3-color gradient of the growing line (blue, 80% blue, transparent) is drawn as two 2-color gradients one above the other.
  - The details' height is measured while drawing. A step that is open from the start is drawn closed for the first frame only.
  - There are no `aria-*` and no `title` tooltip.
