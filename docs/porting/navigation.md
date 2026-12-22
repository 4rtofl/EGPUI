<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group navigation

All 16 components of group navigation have been built (branch `feat/navigation`). Each component has its own module and gallery page, and its own commit.

Afterwards, the keyboard operation and the focus rings of the 16 components were made the same as EasyUI's ([Keyboard and focus](#keyboard-and-focus)).

After that, the look and motion of the 16 components were compared side by side with easyui.site's demos, and the 12 components that differed were fixed (for 3 of them, only the shadow blur) ([Visual comparison with the demo](#visual-comparison-with-the-demo)).

With the build made after the shared parts were merged, the components were compared with the demos once more, and 8 components were fixed. The motion curves were the same as the demo's for all 5 components compared ([Comparison after merging the shared parts](#comparison-after-merging-the-shared-parts)).

There are 3 requests for the integrator ([Changes wanted in the shared parts](#changes-wanted-in-the-shared-parts)).

1. `motion::animate` loses the state of a motion if there is a single frame that does not call it, and the next call starts from the target value. Either the doc should say so, or there should be a way to keep the state. In Dynamic Island, this made the size jump for a form opened for the first time (fixed within the group).
2. The gallery's images can only be captured at a time measured from launch, so the middle of a motion that follows a press cannot be captured. With a way to change the state at a set time, or to write out values, the middle of a motion could be compared.
3. What `src/nav_layout.rs` does is used only within the group, but other groups could use it too. Please decide whether to move it to a shared place ([The group's shared module](#the-groups-shared-module-srcnav_layoutrs)).

The focus record requested earlier (cleared when the mouse is pressed) and the 7 icons were fixed by the integrator. The gallery now has the same icons as EasyUI, too.

## Keyboard and focus

Of the 16 components, 15 were fixed: all but Sticky Pages, which has no element that takes focus.

- Tab stops: the elements Tab stops at in EasyUI (a `<button>` that is not disabled, an `<a>` with an `href`, `tabIndex={0}`) are now stops too, through a `FocusHandle` with `tab_stop(true)`. Elements that are `tabIndex={-1}`, disabled or `inert` are not included. In Animated Tabs and Pill Navigation, only the current tab or the current item is a stop, as in EasyUI (roving tabindex).
- Rings: they are drawn as the original classes and `index.css` say. `focus-visible:ring-2 ring-*` draws a 2px line of that color along the box, and an element with only `outline-none` also gets the outline of `index.css` (2px of `--indicator-active`, 2px outside). `focus-ring` is `focus::focus_ring`, and an element with `focus-visible:outline-none` draws no outline.
- Keys: buttons can be pressed with Enter and Space (GPUI calls the `on_click` of the focused element). Links (`<a href>`) act on Enter only, and not on Space. The original `onKeyDown` handlers were ported: the arrows, Home and End of Animated Tabs, the arrows and Escape of Pill Navigation, the opening, closing and arrows of Gooey Menu, ArrowDown and Escape of Morphing Mega Menu, and the Tab trap of Product Tour. Focus moved by a key shows its ring through `focus::focus_from_key`.
- `onFocus`: Breadcrumb (the hover background), Small Floating Dock (the tooltip), Sidebar (the hover background, and the tooltip while collapsed) and Morphing Mega Menu (opening the panel) do the same on receiving focus as on hover. A change of focus is found by comparing with the previous frame at every draw.
- Moving focus: in Breadcrumb, pressing "…" moves focus to the first of the items that appear. Gooey Menu moves it to the list when it opens, and to the trigger when an item is chosen. Morphing Mega Menu moves it to the first link of the panel on ArrowDown, and to the trigger on Escape. Product Tour moves it to Next when it opens, and to the element focused before opening when it closes. As in a browser, the ring shows only when a key moved the focus (and when it is moved from an element that was reached with a key).

What cannot be done is written under each component's "Differences from EasyUI". The main ones are these 2.

- **Tab order**: in GPUI, Tab stops in the order of drawing. Elements drawn at the end of the window so that they are above later elements (the stuck Glass Navbar and Scroll Progress Navigation, the panel of Morphing Mega Menu, the drawer of Sidebar, the card of Product Tour) also come last on the page in the Tab order. On the gallery's pages no Tab stop comes after them, so the order is the same as EasyUI's. EasyUI also puts Product Tour at the end of the body, so its order is the same.
- **`inert`**: GPUI has no way to take a drawn element out of the Tab order, so the contents of Morphing Mega Menu that are not selected remain Tab stops until they have faded out and are no longer drawn (0.18 seconds).

Along with this, the copies of framer-motion's and Tailwind's values that remained in the group were replaced with the values of `motion` (`Spring::FRAMER_SCALE`, `Spring::from_duration`, `Tween::FRAMER_DEFAULT`, `Tween::tailwind` and `Tween::ease_in_out`). Colors that move with Tailwind's `transition-colors` are mixed with `motion::mix_css`.

## Visual comparison with the demo

This section is the comparison made before the shared parts were merged. The results of comparing with the current build are in [Comparison after merging the shared parts](#comparison-after-merging-the-shared-parts).

The 16 components were compared side by side with the demos on easyui.site's component pages. For the demo, the values of `getBoundingClientRect` and `getComputedStyle` were read in the Preview area (840 wide); for the gallery, the pixels of images captured with `EGPUI_SHOT` were measured. Both the dark and the light colors were compared, and the open and selected forms were captured by temporarily changing the gallery's initial values (those changes are not committed).

For motion, the transition values of the 16 components (stiffness, damping, mass, duration, delay and ease) were set beside the original code, and all were the same. Values in the middle of a motion were compared only for the opening motion of Dynamic Island, by setting the curves of the demo and the gallery side by side ([Capturing the middle of a motion](#capturing-the-middle-of-a-motion)). For the other components, only the final form was compared.

### Remaining differences overall

- **Letter spacing**: the body of easyui.site has `letter-spacing: -0.011em` (-0.13px at 12px), and text with `tracking-tight` is tighter still. GPUI has no setting for letter spacing, so text runs 0.15 to 0.35px wider per character. Boxes whose size comes from the width of their text (the bordered box of Hamburger Menu, the bars of Pill Navigation and Animated Tabs, the open form of Dynamic Island) are 6 to 8px wider, and in Sidebar and Scroll Progress Navigation the word at which a line wraps is off by one.
- **Shadows under a half-transparent background**: GPUI's `BoxShadow` is also drawn under the element, so when a half-transparent background has a blurred shadow, the shadow shows through the background. In the light colors, the 90% white bars of Glass Navbar and Floating Action Dock became #fbfbfb (the demo's are close to white). The same combination is also in the child list of Pill Navigation (90%) and the bar of Scroll Progress Navigation (95%) (the colors of these 2 were not measured).
- **Width of the area**: the area on the gallery's pages is 916, and the demo's is 840. Demos that spread to the width of the area are laid out differently (the width of Glass Navbar's bar, the third menu of Gooey Menu).

### Breadcrumb

- Same: the bordered box 544x62 with corner radius 19.6, the items (65.6x24 and so on), the gap of 2 between items, the 14px separators, the dark and the light colors
- Fixed: Home in the gallery had no House icon, so it was added
- Remaining differences: none

### Sidebar

- Same: the positions of the rows, the items 231x36 with corner radius 14, the count badge 18x16, the rows of the open children (199x32, gap 2, line on the left), the collapsed form (56 wide), the light colors (selected row #ededed), the shadow
- Fixed: in the text of the right-hand area, the kbd was not inside the sentence: the line broke after "Press ⌘B" and overflowed. The text is now split into words that wrap with gaps of 3px, and the kbd is JetBrains Mono 10px. The shadow blur was fixed too
- Remaining differences: because of the letter spacing, the first line is about 6px wider, and the final "the" goes to the next line

### Glass Navbar

- Same: the bordered box with top 24, height 116 and corner radius 19.6, the bar 50 high with corner radius 25.2 and 24 of space on the left and right, the logo 28, the Platform pill 71x28, the New badge 30x15, Deploy Now 94x28, the colors, the shadow
- Fixed: the section "Sticky in a scrolled element", which the demo does not have, was removed from the gallery. The focus rings of the open/close button and of the link selected on a small screen are now drawn outside the button's border. The shadow blur was fixed too
- Remaining differences: the width of the bar (758 in the demo, 834 in the gallery) comes from the difference in the width of the area. The bar's background in the light colors becomes #fbfbfb because the shadow shows through

### Hamburger Menu

- Same: the bordered box with top 48, height 142, corner radius 25.2 and its shadow, the button 44, the positions of the 3 lines, the ✕ of the open form, the position of the monospace text
- Fixed: none
- Remaining differences: the bordered box is 264 wide (256 in the demo), because the letter spacing also applies to the monospace text

### Pill Navigation

- Same: the bar with top 48 and height 42, the pills 32, the inner shadow, the selected pill #fafafa with text #050505, the child list shown when Motion is pressed (8px below, height 38; with the first item, Spring Physics, selected: 28 high, #2e2e2e, border #404040)
- Fixed: the shadow blur (drawn with a standard deviation of half the CSS blur)
- Remaining differences: the widths of the bar, 339 (333 in the demo), and of the child list, 314 (307 in the demo), come from the letter spacing

### Animated Tabs

- Same: the bar with top 32, height 42 and corner radius 14, the selected pill 88x32 with corner radius 11.2 and its shadow, the box below with top 90, height 50 and corner radius 19.6, the dark and the light colors
- Fixed: none
- Remaining differences: the width of the bar, 291 (284.5 in the demo), comes from the letter spacing

### Scroll Progress Navigation

- Same: the 2 texts at the top, the bordered box with top 32, height 365 and corner radius 25.2, the header band 63, the bar 38 (buttons 28), the cards 133 high with a gap of 24 and corner radius 19.6, the sizes and colors of the text
- Fixed: the shadow blur. In the floating form, `ring-1 ring-white/5` was changed from a spread shadow to a line outside the border. The focus ring of the back-to-top button is now drawn outside the button's border
- Remaining differences: the demo's scrolling area shows a scrollbar (about 6px), which makes the cards 528. GPUI draws no scrollbar, so they are 534. The paragraphs wrap one word differently because of the letter spacing

### Slide Pagination

- Same: width 320 and top 48, the buttons 32 with corner radius 11.2 and a gap of 4, the selected pill #f2f2f3 with text #111113, the border of the previous and next buttons #29292c
- Fixed: the focus rings of the previous and next buttons are now drawn outside the buttons' borders
- Remaining differences: none

### Floating Action Dock

- Same: the bar with top 40, 216x62, corner radius 25.2 and its shadow, the buttons 40 with a gap of 10 and corner radius 19.6, the color of the selected button, the icons 20, the position of the text below, the dark and the light colors
- Fixed: the dot that marks the selection was 1px too low, and the tooltip 1px too high. CSS measures absolute positions from inside the button's 1px border, so -4 and -32 were changed to -3 and -31. The shadow blur was fixed too. The focus ring is now drawn outside the button's border
- Remaining differences: the bar's background in the light colors is slightly darker because the shadow shows through

### Small Floating Dock

- Same: the dock 192x55 (scale 0.95), the buttons 38, the position of the count badge (-3), the shadow, the colors
- Fixed: the dock was placed as an absolute element in its parent and overlapped the text in the bordered box. The demo's is `fixed`, 24px from the bottom of the window and centered, so a layer as large as the window is now drawn with `anchored` and `deferred`, and the dock is placed from its bottom. The gallery's bordered box now shrinks to the width of its text, as in the demo. The focus rings of the buttons that are not selected are now drawn outside the buttons' borders. The shadow blur was fixed too
- Remaining differences: the Tab order comes after the other elements of the page (because it is drawn last, with `deferred`)

### Gooey Menu

- Same: the closed form (306x56 with corner radius 28, the circle of 44, 156x44 with corner radius 12), the open form (the panel with top 108, 306x284 and corner radius 22, the items 286x44 at 10 from the left, the selected item #232323 with corner radius 14, the blue dot 6px at 12 from the right, the text 15.5px #dcdcdc and #fff for the selected item), the light colors (the panel stays black)
- Fixed: none
- Remaining differences: in the demo's area (840) the third menu goes to a second row, and in the gallery's area (916) they are in one row

### Morphing Mega Menu

- Same: the closed form (the items 32 high with top 48, the text below with top 200), the open form (the panel 542x230 with top 100 and corner radius 25.2, the icon boxes 32 at 21 from the left, the arrow a square of 12 turned by 45° with its center on the panel's top line), the background of the open item #171717 (#f5f5f5 in the light colors), the panel's border #262626 (#e5e5e5 in the light colors)
- Fixed: the shadow blur
- Remaining differences: the items are wider because of the letter spacing

### Dynamic Island

- Same: the closed form 82x46 with top 147, the avatar 28, Profile 382x222.5 with corner radius 26, Share 227, the island's background #141416, the light colors
- Fixed: for a form opened for the first time, the size jumped instead of moving with the spring ([Frames that do not call `motion::animate`](#frames-that-do-not-call-motionanimate)). The avatar went out of the island (71px to the left) in the middle of the motion and came back, so it now moves straight to its place in the content. The shadow `0 0 0 1px` was changed from a spread shadow to a line outside the island. The shadow blur was fixed too
- Motion: with the progress of the width in the opening motion set side by side, it was 39% in the demo and 40% in the gallery at 65ms, 70% and 72% at 105ms, and the overshoot at around 270ms was 0.76% and 0.77%, so the curve was the same
- Remaining differences: the open form is 328 wide (320 in the demo), because the greeting has no `tracking-tight`. In the middle of the motion, the demo stretches and shrinks with its content through `scale`, while the gallery moves the size itself and keeps the content in the middle. GPUI clips to the rectangle of the outer shape, so content that overflows is also drawn over the border line and the round corners

### Stepper

- Same: the horizontal form (the bordered box with top 66 and height 306, the step circles 28, the inner box with top 151 and height 140, the buttons 32), the vertical form (the bordered box 498 high, the inner box with top 343), the light colors
- Fixed: none
- Remaining differences: none

### Product Tour

- Same: the closed form (top 16, the boxes with numbers with top 68 and height 80.5, Recent Activity with top 164.5 and height 96, the text below with top 276.5), the tour card 340x163 with corner radius 25.2, the light colors, the color of Live #00bc7d
- Fixed: the tour card appeared 1px below the center of the window. The card height passed to the placement calculation did not include the 2px of the card's border. The shadow blur was fixed too
- Remaining differences: none

### Sticky Pages

- Same: the top band 42, the box with top 58 and height 460, the card with top 75 and height 192, the next card with top 283 and height 300, the light colors (in the demo too, the cards stay dark and their headings become dark text)
- Fixed: the shadow blur
- Remaining differences: none

## Comparison after merging the shared parts

With the build made after the shared parts were merged (including `feat/easyui-all` up to f46b701), the 16 components were compared with easyui.site's demos once more. 8 components were fixed, and most of the remaining differences come from the letter spacing on the body of easyui.site ([Differences from the body's letter spacing](#differences-from-the-bodys-letter-spacing)).

- Look: the demo's Preview area was widened with JS to the same width as the gallery's area (980), and the two were set side by side in the dark theme and the light theme. For the gallery, the pixels of the `EGPUI_SHOT` images were measured; for the demo, the values of `getBoundingClientRect` and `getComputedStyle`
- Motion: for the demo, the position and size were read at every frame with requestAnimationFrame; for the gallery, values and times were temporarily written to the log from inside the component (not committed); then the times at which both reach the same progress were compared. Chrome on this Mac returns `prefers-reduced-motion: reduce`, so the demo was opened in a window whose `matchMedia` does not return reduce
- In images from `EGPUI_SCRIPT`, the time from the press to the capture shifts by tens of ms from launch to launch, and there are frames during the capture where nothing is drawn for 36 to 40ms. The motion curves were therefore compared with the values in the log, and the images were used to look at the forms in the middle of a motion

### Differences from the body's letter spacing

The body of easyui.site has `letter-spacing: -0.011em` (-0.176px at 16px), and `h2` and `h3` have -0.02em. EGPUI copies only the `tracking-*` of the original code and leaves the body's letter spacing to the app, so boxes whose size comes from the width of their text are wider.

| Component | gallery | demo |
|---|---|---|
| Row of tabs in Animated Tabs | 290.5 | 286.5 |
| Bar of Pill Navigation | 339 | 333 |
| Bordered box of Hamburger Menu | 264 | 256 |
| Text width of the 4 items of Morphing Mega Menu | 336 | 330.9 |
| Start tour and + New project of Product Tour | 85 and 106 | 82.8 and 103.3 |
| "Scroll Down to Stack Pages" of Sticky Pages (`h2`) | 269.5 | 260.4 |
| Row of links and Deploy Now of Glass Navbar | about 10 wider and 2 wider | |
| Next Step of Stepper | 2 wider (as the labels are wider, the lines between the steps are shorter) | |

In the paragraphs of Sidebar and Scroll Progress Navigation, fewer words fit on a line because of the letter spacing of `p`, and the last word goes to the next line. With the differences in the table taken away, there were no other differences in position or size.

### Breadcrumb

- Same: the positions and shapes in the dark theme and the light theme
- Fixed: none
- Remaining differences: none

### Sidebar

- Same: the positions and shapes in the dark theme and the light theme. The width in the collapsing motion (248 to 56) is the same as the demo's curve moved 10 to 13ms earlier (26.8% at 44ms in the gallery and at 54ms in the demo, 92.1% at 178ms in the gallery and at 191ms in the demo). The demo's delay is the time from the JS click to the next frame
- Fixed: the gallery's page had `py-6` outside the demo, which put it 6px too low, so it was removed (7f996ad)
- Remaining differences: the final "the" of the text in the right-hand area goes to the next line (the body's letter spacing)

### Glass Navbar

- Same: the position and height of the bar, the dark theme and the light theme
- Fixed: the `tracking-tight` of the logo's "EasyUI" was copied with `TrackedText` (19fc5a9). The text is 42 wide (43.5 in the demo; the demo's image was measured at 0.8 times its size, so ±1)
- Remaining differences: the row of links and Deploy Now are wider (the body's letter spacing)

### Hamburger Menu

- Same: the position and height of the bordered box, the 3 lines, the position of the monospace text, the light theme
- Fixed: none
- Remaining differences: the width of the bordered box (the body's letter spacing)

### Pill Navigation

- Same: the position and height of the bar, the selected pill, the light theme. The motion of the selection mark is the same as the demo's curve moved about 16ms earlier (41.8% at 100ms in the gallery and at 116ms in the demo, 91% at 300ms in the gallery and at 316ms in the demo). In the demo, the selected text becomes bold and the item's width changes, so the position where Access stops was taken as 176.2 rather than 177.6 for the comparison
- Fixed: none
- Remaining differences: the width of the bar (the body's letter spacing). In a window with reduced motion, the demo's selected pill has no shadow (the form for `reducedMotion`). The gallery draws the form with motion (with the shadow)

### Animated Tabs

- Same: the positions of the row of tabs and the selected pill, the light theme. The motion of the selection mark is the same as the demo's curve moved 12 to 17ms earlier (41.4% at 99ms in the gallery and 42.8% at 113ms in the demo, 94.5% at 349ms in the gallery and at 366ms in the demo)
- Fixed: the content box spread to the width of the area. In the demo, the row of tabs shrinks with `self-start` and the content box is as wide as the row, so only the row was shrunk, with `align_self` (8730d7a)
- Remaining differences: the widths of the row of tabs and the selected pill (the body's letter spacing)

### Scroll Progress Navigation

- Same: the 2 texts at the top, the bordered box, the bar, the height of the cards and the gap between them, the light theme
- Fixed: the 6px scrollbar shown in the demo's scrolling area is now drawn with `scrollbar::Scrollbar`, which makes the cards 528. The cards' labels (JetBrains Mono 10px) are placed on the line's baseline with `text::baseline_margins`, which brings the vertical positions of the text of the labels, headings and paragraphs within 0.5px of the demo (f5ce526)
- Remaining differences: the paragraphs wrap one word differently (the body's letter spacing)

### Slide Pagination

- Same: the positions and shapes in the dark theme and the light theme
- Fixed: none
- Remaining differences: none

### Floating Action Dock

- Same: the positions and shapes in the dark theme and the light theme
- Fixed: none
- Remaining differences: none

### Small Floating Dock

- Same: the size of the dock, 192x54 (191.9x55.1 in the demo), 26 from the bottom of the window (25.4 in the demo), the center of the window, the light theme
- Fixed: none
- Remaining differences: none

### Gooey Menu

- Same: the closed forms of the 3 menus, the light theme
- Fixed: the trigger passed in (the profile circle) was at the center of a box that spread to the width of the area. In the demo, the box that holds the trigger shrinks through `inline-flex`, so the box was wrapped in `div().flex()` and placed on the left. The `tracking-[0.1px]` of the selected item's text was copied (663940a)
- Remaining differences: none

### Morphing Mega Menu

- Same: the closed form, the light theme. The values of the opening motion (opacity over 0.18 seconds, cubic-bezier(0.23, 1, 0.32, 1))
- Fixed: none
- Remaining differences: the width of the items' text (the body's letter spacing)

### Dynamic Island

- Same: the closed form 82x46, the light theme. The width in the opening motion (82 to 320) is the same as the demo's curve moved about 12ms earlier (155.1 at 47ms in the gallery and 154.9 at 59ms in the demo), and it overshoots to 321.9 (321.7 in the demo)
- Fixed: the `tracking-tight` of the greeting and the name was copied with `TrackedText::truncate()`, and the width of the open form went from 328 to 320 (320 in the demo) (19fc5a9)
- Remaining differences: none

### Stepper

- Same: the positions and sizes of the horizontal form, the light theme. When the content is swapped, the leaving side has opacity 0.17 at 51ms after it starts (0.2 in the demo) and 0.07 at 76ms (0.08 in the demo); the entering side has 0.64 at 36ms after it starts (0.66 in the demo) and 0.88 at 61ms (0.88 in the demo); and the entering side starts about 180ms after the leaving side (about 180ms in the demo too)
- Fixed: none
- Remaining differences: the widths of the labels and Next Step (the body's letter spacing)

### Product Tour

- Same: the closed form, the tour card (the center of the window, 340x163), the light theme
- Fixed: the `tracking-tight` of the tour card's heading was copied with `TrackedText::wrap()` (19fc5a9). The letters of "Welcome aboard" are 114.5 wide, the same as the demo's text box of 115.4 (which includes the -0.375px after the last letter). It does not change with the `wrap()` of eca0984 either
- Remaining differences: the widths of the buttons (the body's letter spacing)

### Sticky Pages

- Same: the top band, the box, the positions and heights of the cards, the light theme
- Fixed: the `tracking-wider` of "SCROLL CONTAINER" on the gallery's page was copied. The `tracking-tight` and `tracking-widest` of the component's headings and subheadings were copied too (they do not appear on the demo's page) (19fc5a9)
- Remaining differences: the widths of the headings (the letter spacing of `h2` and `h3`)

### Operating with keys and clicks

On the 16 pages in the dark theme and the light theme, `EGPUI_SCRIPT` sent Tab, Enter, Space, Escape and Shift-Tab, and clicks at the center of the component and in a corner of the area, and it was confirmed that nothing crashed and that the log had no panic and no error (with the build that includes f46b701, exit 0 all 32 times).

## What was checked

After the fixes from the comparison after merging the shared parts (on top of f46b701 of `feat/easyui-all`), the following passed for the whole crate.

- `cargo fmt --all` (no files changed)
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings` (no warnings)
- `cargo test --locked --features gpui/runtime_shaders` (235 lib tests and 145 doc tests passed)
- `cargo build --example gallery --features gpui/runtime_shaders`

After the fixes from the comparison with the demos (on top of 6a2afd0 of `feat/easyui-all`), the following passed for the whole crate.

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings` (no warnings)
- `cargo test --locked --features gpui/runtime_shaders` (221 lib tests and 143 doc tests passed)
- `cargo build --example gallery --features gpui/runtime_shaders`
- The pages of the 16 components were opened one by one with `./target/debug/examples/gallery <slug>` and run for 5 seconds, and it was confirmed that they did not crash and that the log had no panic and no error

After the keyboard and focus were fixed (on top of b75e527 of `feat/easyui-all`), the following passed for the whole crate.

- `cargo fmt --all`
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings` (no warnings)
- `cargo test --locked --features gpui/runtime_shaders` (206 lib tests and 140 doc tests passed)
- `cargo build --example gallery --features gpui/runtime_shaders`
- The pages of the 15 changed components were opened one by one with `./target/debug/examples/gallery <slug>` and run for 5 seconds, and it was confirmed that they did not crash and that the log had no panic and no error

The screen could not be captured and keys could not be sent, so the look of the rings and the behavior with keys were not checked.

When the 16 components were first built, the following passed for the whole crate after the last commit (Product Tour).

- `cargo fmt --all` (no files changed)
- `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings` (no warnings)
- `cargo test --locked --features gpui/runtime_shaders` (14 lib tests and 21 doc tests passed)
- `cargo build --example gallery --features gpui/runtime_shaders`
- The pages of the 16 components were opened one by one with `./target/debug/examples/gallery <slug>` and run for 5 seconds, and it was confirmed that they did not crash and that the log had no panic and no error

The screen could not be captured, so the look was not checked. Product Tour was also confirmed not to crash when run for 5 seconds from its open state, and from its open state at a step with a target (the 4th) (checked by temporarily changing the gallery's page, which has been put back).

## Decisions

- **Contents of the gallery**: made the same as the demo on easyui.site's component page (`src/components/docs/detail/demos/items/<slug>.demo.tsx`; when that only returns `INLINE_DEMO_COMPONENTS`, `docs/detail/demos/<slug>.demo.tsx`). What easyui.site's component page shows was chosen over the `previews/items/<slug>.tsx` that AGENTS.md names. The integration session's instruction was the same, and the pages were already being built to match this demo before it came.
- **Components that move with scrolling** (Scroll Progress Navigation, Sticky Pages and Glass Navbar): they take the `ScrollHandle` of the scrolling element and move with its scroll offset. GPUI has no `position: sticky`, so the position of their place is measured at every frame, and they are drawn shifted to the position where they stick. To be above later elements (CSS's `z-index`), they are drawn at the end of the window, clipped to the bounds of the scrolling element.
- **Rounded corners, shadow and border of Sticky Pages**: EasyUI's source only declares them, and easyui.site does not draw them. They were drawn as the component's description says (`rounded-t-3xl` on the top corners, an upward `shadow-2xl`, and a 1px line of `white/10` on the top edge).
- **Keys for the whole window** (⌘B and Esc of Sidebar, Esc and the arrow keys of Glass Navbar, Dynamic Island and Product Tour): GPUI's key events reach only the path of the focused element, so they are received with `App::observe_keystrokes`.
- **Targets of Product Tour**: an element cannot be found by a CSS selector, so a `TourTarget::new(name)` is placed as a child of the target element, and that name is passed to `TourStep::target`.

## Changes wanted in the shared parts

### Frames that do not call `motion::animate`

`motion::animate` keeps the state of a motion in `window.use_keyed_state`. This state lasts only as long as it is called at every draw. In a motion whose target is a measured size, not calling it in a frame where the size has not been measured yet loses the state, and the next frame starts from the target value (it jumps instead of moving with the spring). In Dynamic Island, the content of a form is not measured yet in the frame that first shows it, so the size jumped only when a form was opened for the first time. Within the group, this was fixed by remembering the last size that could be measured and using it as the target in frames that cannot measure. If the doc of `motion` stated this rule, or if there were a way to keep the state across frames that do not call it, other groups could avoid the same bug.

### Capturing the middle of a motion

`EGPUI_SHOT_DELAY_MS` is a time from launch, so the middle of a motion that follows a press cannot be captured. This time, temporary code that "changes the state 1.5 seconds after launch" was put in the gallery's page, the value of every frame was written out with its time from inside the component, and these were compared with the values read from the demo with requestAnimationFrame (not committed). If the gallery had a way to change the state at a set time, or a way to write out values, the motion of other components could be compared too.

### The group's shared module `src/nav_layout.rs`

This is a private module that only the components in the group use. Other groups could use it too, so please decide whether to put it in a shared place.

- `use_measured`, `measure` and `measure_in`: record the position and size of an element at every frame. `measure_in` records the position within the scrolling element
- `animate_bounds`: moves a background or the like to the measured position and size with a spring (in place of framer-motion's `layoutId`)
- `glide`: moves a `layoutId` whose owner changes (the background of Sidebar's current item) from the place of its previous owner
- `Hover`: keeps the hover in keyed state and moves the color with `Tween::TAILWIND` and `motion::mix_css` (Tailwind's `transition-colors`)
- `Press`: keeps the time from the mouse press to its release in keyed state (in place of `whileTap`)
- `use_focus`: keeps a `FocusHandle` under a key made from the component's id, only while it is drawn
- `use_tab_stop`: `use_focus` with a `FocusHandle` that Tab stops at
- `focus_after_click`: moves the focus after a press. It shows the ring only when the press was made with a key
- `is_link_click`: whether it is a press that a link accepts (a link does not act when pressed with Space)
- `ring`: draws `focus-visible:ring-*` (a line along the box)
- `on_window_key`: receives the window's keys wherever the focus is
- `sticky_offset`, `on_top` and `fixed`: in place of CSS's `sticky`, `z-index` and `fixed`
- `presence_wait` and `presence_wait_from`: `AnimatePresence mode="wait"` (the next element enters after the previous one has gone)
- `capsule`: draws a rotated bar with round corners on a canvas
- The code that moves the scroll offset with an ease-in-out of 0.45 seconds (in place of `behavior: "smooth"`)

### What was learned about GPUI

- `overflow_hidden` clips to the rectangle of the element's outer shape. It clips neither to the rounded corners nor to the inside of the border. In Sidebar's gallery page, the corner radius of the border was also given to `Sidebar` itself to match.
- An element can have only one `on_hover`.
- Tab stops in the order of drawing (unless `FocusHandle::tab_index` is set). Elements drawn last with `deferred` are also last in the Tab order.
- An element with `invisible()` (`visibility: hidden`) is measured, is not drawn, and is not a Tab stop either. There is no way to take an element out of the Tab order while it is still drawn (`inert`).
- An element with `track_focus` takes the focus when the mouse is pressed on it.

## Types by component, and differences from EasyUI

The contents are the same as "Differences from EasyUI" in the doc of each module.

### Breadcrumb (`breadcrumb`)

Types: `Breadcrumb`, `BreadcrumbItem` and `BreadcrumbSeparator`

- In place of links (`<a>` and `as`), the `href` of the pressed link is passed to `Breadcrumb::on_navigate`.
- An item's `icon` (ReactNode) is taken as an `IconName`, so that it can be painted in the text color (GPUI's svg does not use its parent's text color).
- For the `layoutId` that moves the hover background between items, the positions of the items are measured at every frame, and the background's position and size are moved with a spring.
- `layout="position"`, which moves the later items to their new positions when the hidden items are opened, is not there (they appear at the new positions at once).
- `aria-*` is not set.

### Animated Tabs (`animated-tabs`)

Types: `AnimatedTabs`, `AnimatedTabsVariant` and `TabItem`

- For the `layoutId` that moves the background of the selected tab, the positions of the tabs are measured at every frame, and the background's position and size are moved with a spring. The `layoutId` prop, which shares the background with another Animated Tabs, is not offered.
- A tab's `icon` (ReactNode) is taken as an `IconName` and painted in the tab's text color.
- `backdrop-blur-xl` is not drawn.
- `aria-*` and `role` are not set.
- `className` and `tabsContainerClassName` are not offered.

### Hamburger Menu (`hamburger-menu`)

Types: `HamburgerMenu`

- The 3 lines are drawn on a `canvas`. A div cannot be rotated (`rotate`), so each line is drawn as a bar with round corners in its rotated shape. The `scaleX` of the middle line is drawn by shortening the bar.
- `label` (`aria-label`) is not offered.

### Pill Navigation (`pill-navigation`)

Types: `PillNavigation`, `PillNavigationChange`, `PillNavigationItem` and `PillSubItem`

- For the `layoutId` that moves the background of the selected item, the positions of the items are measured at every frame, and the background's position and size are moved with a spring.
- `whileTap`, which shrinks on press (`scale: 0.96` and `0.95`), and the `scale: 0.96` of the lower row as it enters and leaves are not there (a div cannot be scaled). For the lower row, only the opacity and the vertical position move.
- The `layout` motion when the overall size changes is not there (it takes the new size at once).
- The `shadow-inner` (inner shadow) of the upper row and the `backdrop-blur-md` of the lower row are not drawn. `prefers-reduced-motion` is not read.
- `aria-*` and `role` are not set.
- A child item's `badge` is not drawn in EasyUI either, so it is not offered.

### SlidePagination (`slide-pagination`)

Types: `SlidePagination`

- For the `layoutId` that moves the background of the current page, the positions of the buttons are measured at every frame, and the background's position and size are moved with a spring.
- `aria-*` is not set and `className` is not offered.

### Floating Action Dock (`floating-action-dock`)

Types: `FloatingActionDock` and `DockItem`

- For `whileTap`, which shrinks on press (`scale: 0.88`), the button inside and its icon are drawn smaller while the button's place keeps its size. The tooltip and the dot in the button do not shrink.
- An item's `icon` (ReactNode) is taken as an `IconName` and repainted on hover to match the text color.
- `backdrop-blur-md` is not drawn and `aria-label` is not set. An item's `badge` is not drawn in EasyUI either, so it is not offered.

### Small Floating Dock (`small-floating-dock`)

Types: `SmallFloatingDock`, `SmallFloatingDockItem`, `SmallFloatingDockPosition`, `SmallFloatingDockSize` and `SmallFloatingDockVariant`

- In place of `fixed`, it is placed as `absolute` in its parent. If the parent (which must be `relative`) fills the screen, the result is the same as `fixed`.
- A div cannot be scaled (`scale`), so the overall `scale` (0.92, 0.95 and 1) is drawn by multiplying the padding, buttons, icons and text size, and shifting the position so that the center does not move. For the buttons' `whileHover` (`scale: 1.12`) and `whileTap` (`scale: 0.95`), the button inside is drawn at a different size while the button's place keeps its size. The `scale` of the tooltip and the `scale` of the count badge work the same way.
- `hideOnScroll` watches the scroll offset of the scrolling element passed to `SmallFloatingDock::hide_on_scroll`, in place of the page's scroll.
- An item's `icon` (ReactNode) is taken as an `IconName` and painted in the button's text color.
- `backdrop-blur-xl` is not drawn and `aria-*` is not set.

### Stepper (`stepper`)

Types: `Stepper`, `Step`, `StepPanels` and `StepperOrientation`

- For the `layoutId` that moves the current step's ring between steps, the positions of the circles are measured at every frame, and the ring's position and size are moved with a spring.
- For the `scaleX` and `scaleY` that extend the line between steps, the fraction of the line's width or height is moved.
- The ✓ of a completed step (the svg's `pathLength`) is drawn on a `canvas` as 2 bars with round corners, extending as it goes.
- `hidden sm:flex`, which hides the names of all but the current step in the horizontal orientation, hides them when the window is less than 640px wide.
- `aria-*` and the `sr-only` text are not set, and `className` is not offered.

### Scroll Progress Navigation (`scroll-progress-nav`)

Types: `ScrollProgressNav`, `NavSectionItem`, `ScrollProgressNavMode` and `ScrollProgressNavPosition`

- There is no page (`window`) scroll, so the `ScrollHandle` of the scrolling element is always required (`containerRef`). Instead of finding a section by `#id`, the children of that element are taken as the sections in order (entry i of `sections` is child i).
- For `behavior: "smooth"` when scrolling to a section or to the top, the offset is moved with an ease-in-out of 0.45 seconds (the browser's speed is not defined). It stops if the user scrolls on the way.
- The `fixed` of `mode` is placed as `absolute` in the parent (the same as `fixed` if the parent fills the screen). `sticky` shifts the position at every frame so that it sticks 12px below the top of the scrolling element (it does not stop at the parent's bottom edge). To be above later elements (`z-20`), it is drawn at the end of the window, clipped to the bounds of the scrolling element. Its place in the Tab order is therefore also after the other elements of the page.
- The progress line on the top edge is drawn without the parts on the left and right that fall on the rounded corners, instead of being clipped by the round corners.
- The `layout` motion when the size changes and `transition-all` are not there. `backdrop-blur-md` is not drawn and `aria-*` is not set.
- `md:`, which changes to the small display below 768px, is decided by the width of the window.

### Sticky Pages (`sticky-pages`)

Types: `StickyPages`, `StickyPage` and `StickyPageItem`

- GPUI has no `position: sticky`, so the position of each page's place is measured at every frame, and the page is drawn shifted down so that it sticks at `top_offset + index × stack_offset` from the top of the scrolling element. It does not move past the bottom of the column of pages (as with sticky). The scrolling element is taken as a `ScrollHandle`. The position where it sticks is measured from the outside of that element's border.
- `rounded`, `shadow` and `border` are only declared in EasyUI and not drawn. Here they are drawn as described: the top corners are rounded with `rounded-t-3xl`, Tailwind's `shadow-2xl` is added turned upward, and a 1px line of `white/10` is drawn on the top edge.
- `pageHeight` is taken in px instead of a CSS string, and its default is the height of the window (`100vh`).
- `tracking-widest` and `tracking-tight` (letter spacing) are not there. `className` is not offered.

### Glass Navbar (`glass-navbar`)

Types: `GlassNavbar`, `GlassNavbarVariant` and `NavItem`

- In place of links (`<a href>`, `brandHref` and `target="_blank"`), the `href` of the pressed link is passed to `GlassNavbar::on_navigate`.
- `sticky` shifts the position at every frame so that it sticks at the top of the scrolling element passed to `GlassNavbar::scroll` (it does not stop at the parent's bottom edge). To be above later elements (`z-50`), the stuck header is drawn at the end of the window, clipped to the bounds of the scrolling element. Its place in the Tab order is therefore also after the other elements of the page. It does not move when no scrolling element is passed.
- For the `layoutId` that moves the hover background and the current item's background, the positions of the items are measured at every frame, and the background's position and size are moved with a spring.
- An item's `icon` (ReactNode) is taken as an `IconName` and painted in the item's text color.
- For the motion to `height: auto` of the menu on a narrow screen, the height of the content is measured and the height is moved. Stopping the background from scrolling while it is open (`overflow: hidden` on the `body`) is not there.
- `md:` (768px) and `sm:` (640px) are decided by the width of the window. When the menu is opened at 640px or more and less than 768px, `cta` is not shown in the menu (GPUI cannot draw one element in 2 places).
- `backdrop-blur-md` and `tracking-tight` are not drawn, `aria-*` is not set, and `className` is not offered.

### Sidebar (`sidebar`)

Types: `Sidebar`, `SidebarSection`, `SidebarItem`, `SidebarChild` and `SidebarTrigger`

- An item's `icon` (ReactNode) is taken as an `IconName` and drawn at 18px in the item's text color.
- `header` and `footer` are taken as functions that receive whether the sidebar is collapsed and return an element (in place of `useSidebar`). While collapsed, EasyUI hides the children of `header` from the second on with CSS; GPUI cannot pick out children to hide, so the function decides what to show.
- `className` is taken through `Styled` and added to the `aside` of the wide screen.
- `md:` (768px) is decided by the width of the window.
- The current item's background, the child's dot (`layoutId`) and the hover background are moved by measuring the positions of the items at every frame. The hover background moves to where the item is now, not to where it was when the hover began.
- The motion that closes the drawer of the narrow screen by dragging it to the left (framer-motion's `drag`) is ported by following the mouse position (it follows after 3px of movement, moves only half as far with a `dragElastic` of 0.5, closes if on release it is more than 80px to the left or moving left faster than 400px/s, and otherwise returns with a spring of 200/40). Stopping the background from scrolling while it is open (`overflow: hidden` on the `body`) and `backdrop-blur-[2px]` are not there. The drawer is drawn at the end of the window, so Tab also reaches its items after the other elements of the page (in EasyUI, right after the `aside`).
- ⌘B / Ctrl+B and Esc are received wherever the focus is (GPUI's `observe_keystrokes`).
- `tabular-nums` and `aria-*` are not set.

### Gooey Menu (`gooey-menu`)

Types: `GooeyMenu`, `GooeyMenuAlign` and `GooeyOptionColor`

- Instead of drawing the trigger's pill and the panel that drops from it with an SVG filter (`feGaussianBlur` and `feColorMatrix`, which join 2 nearby shapes like a liquid), 2 rectangles with round corners are drawn on a canvas, and while the gap between them is narrower than 0.95σ (σ is the filter's `stdDeviation`), they are joined by a shape with a narrow waist. The waist gets thinner as the gap widens. The filter's effect of pulling the edges of the shapes slightly inward and rounding their corners is not there.
- The panel's `scaleX` and `scaleY` are drawn as a rectangle with its size multiplied (the corner radius is multiplied too, as in CSS).
- For the `triggerClassName` and `triggerStyle` used when a `trigger` (ReactNode) is passed, the size and padding are set on the element passed in. The corner radius of the pill (EasyUI measures the trigger's `border-radius`) is passed with `GooeyMenu::trigger_radius`. The pill and the panel are not drawn in the first frames, until the trigger's size has been measured.
- `optionClassName` is taken as `GooeyMenu::option_color`, which returns the text color and the hover color of each item.
- Closing on a press outside is received through the window's mouse-down event.
- `tracking-[0.1px]`, `useReducedMotion` and `aria-*`, and `className`, `style` and `triggerLabel` are not there.

### Morphing Mega Menu (`morphing-mega-menu`)

Types: `MorphingMegaMenu`, `MegaMenuItem`, `MenuLink` and `MenuIcon`

- The `scale` of 0.97 as the panel closes (from 0.97 to 1 as it opens) is not there, and the panel enters and leaves with opacity alone. The `active:scale-[0.97]` when the trigger is pressed is not there either.
- The `filter: blur(2px)` when the content is swapped is not there (only opacity and x).
- The arrow, a square rotated by 45°, is drawn on a canvas as a diamond (lines on its upper 2 sides, with the top corner rounded).
- The panel and the arrow are drawn at the end of the window, to be above later elements (`z-50` and `z-20`).
- Content that is not selected is drawn behind the selected content and receives no mouse events. A fully closed panel is given a size of 0 and receives no mouse events (it does receive them during the 0.12 seconds of closing).
- In place of links (`href`), pressing an item that has no content passes its `href` to `MorphingMegaMenu::on_navigate`. A `MenuLink` is received with `MenuLink::on_click`.
- The icons of `MenuLink` (SVG paths inside EasyUI's component) are drawn as images from SVGs with the same paths.
- The panel is drawn at the end of the window, so Tab also reaches its links after the other elements of the page (in EasyUI, right after the row of triggers).
- Content that is not selected and the content of a closed panel (`inert`) remain Tab stops for the 0.18 seconds until they have faded out (0.12 seconds when closing). After that they are not drawn and are not Tab stops.
- Pressing a place in the menu that does not take focus does not close it (in EasyUI, the focus moves to the body and it closes).
- `sm:` (640px) is decided by the width of the window. `className`, `useReducedMotion` and `aria-*` are not there.

### Dynamic Island (`dynamic-island`)

Types: `DynamicIsland`, `DynamicIslandState`, `DynamicIslandSocialItem`, `DynamicIslandSocialPlatform` and `DynamicIslandMetadataItem`

- For the island's `layout` motion (framer-motion moves the size with `scale`, so the content stretches and shrinks too), the island's width and height themselves are moved with a spring (the content does not stretch or shrink). The content is placed at the center of the island, and what is outside the island is clipped.
- The `scale` of the content as it enters and leaves (0.95 and 0.98) is not there, and it enters and leaves with opacity alone. The leaving content (`mode="popLayout"`) is placed over the center of the island. The buttons' `active:scale-95` is not there either.
- For the avatar's `layoutId`, the avatar's place in the content is measured at every frame, and an avatar drawn over the island is moved there with a spring. The person icon inside is drawn at half the avatar's size (in framer-motion it stretches and shrinks with the avatar).
- The `avatar` image is taken as GPUI's `ImageSource`. `children`, `profileContent` and `shareContent` (ReactNode) are taken as elements.
- In place of links (`<a href>`), the `href` of the pressed link is passed to `DynamicIsland::on_navigate`. The object form of `socials` is not offered, and it is taken as a list of `DynamicIslandSocialItem`.
- The GitHub, X, LinkedIn and Instagram icons (SVGs inside the component) are drawn as images from the same SVGs, and the hover color is moved by laying images of the 2 colors over each other.
- The tooltip of `title`, `backdrop-blur-md`, `tracking-tight`, `aria-*`, `useReducedMotion`, `className` and `idPrefix` are not there. `sm:` (640px) is decided by the width of the window.

### Product Tour (`product-tour`)

Types: `ProductTour`, `TourStep`, `TourTarget`, `TourPlacement` and `TourCloseReason`

- In place of a step's `target` (a CSS selector or a function that returns an element), a `TourTarget` is placed as a child of the target element, and its name is passed to `TourStep::target`. `TourTarget` records the position of the element it is placed in at every frame. The target's corner radius (EasyUI reads `border-top-left-radius`) is passed with `TourTarget::radius`.
- Scrolling a target that is not visible into view (`scrollIntoView`, the step's `scroll`) and waiting for a target to appear are not there. A step whose target has not been drawn yet is shown at the center of the screen, like a step without a target.
- The dark overlay and its hole (an SVG `mask`) are painted on a canvas as one shape (even-odd) made of the screen's rectangle and the hole's rounded rectangle.
- The overlay covers the page and keeps it from receiving the mouse and scrolling (EasyUI stops `wheel` and `touchmove`).
- The card's `scale` of 0.96 and the `filter: blur(3px)` when the content is swapped are not there. The buttons' `active:scale-[0.97]` is not there either.
- `env(safe-area-inset-bottom)`, `useReducedMotion`, `tabular-nums` and `aria-*` are not there.
- `sm:` and `max-sm:` (640px) are decided by the width of the window.
