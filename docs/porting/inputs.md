<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group inputs

The 7 components of group inputs and the text input component `TextInput` were made. In a second round of work, the keyboard operation and the focus rings were made the same as EasyUI's. In a third round, the look and the motion were compared in numbers with the demos on easyui.site, and 5 components were fixed ("Visual comparison with the demo"). In a fourth round, they were compared once more in the build after the shared parts were merged, and 4 components and TextInput were fixed ("Comparison after merging the shared parts"). The shared parts that the integrator is asked to change are in "Suggestions for the shared parts".

- Branch: `feat/inputs` (not pushed)
- What was checked: that the 4 commands under "Checking" in `AGENTS.md` pass, and that the gallery, opened at each component's page, does not crash in 5 seconds. The screen cannot be captured, so operations in the gallery such as pressing, typing and moving with Tab were not tried.
- The original behavior was checked by opening easyui.site in Chrome and actually pressing the keys (Enter in Form, clicks on the label and the box of DrawCheckbox, and the ring of iOS-style Search Bar).

## What was made

| EasyUI's name | slug | Module | Types |
|---|---|---|---|
| (added by the group) text input | — | `src/text_input/` | `TextInput`, `TextInputEvent` |
| DrawCheckbox | `draw-checkbox` | `src/draw_checkbox.rs` | `DrawCheckbox` |
| LockInput | `lock-input` | `src/lock_input.rs` | `LockInput` |
| Expandable Search | `expandable-search` | `src/expandable_search.rs` | `ExpandableSearch` |
| iOS-style Search Bar | `ios-search-bar` | `src/ios_search_bar.rs` | `IOSSearchBar` |
| OTP Input | `otp-input` | `src/otp_input.rs` | `OTPInput` |
| Form | `form` | `src/form/` | At the crate root: `Form`, `FormItem`, `FormLabel`, `FormControl`, `FormDescription`, `FormMessage`. Under `egpui::form`: `Input`, `Textarea`, `Select`, `SelectOption`, `Checkbox`, `RadioGroup`, `RadioGroupItem`, `RadioOption`, `Switch` |
| Combobox | `combobox` | `src/combobox.rs` | `Combobox`, `ComboboxOption`, `ComboboxAlign` |

Focus rings and Tab use the shared `src/focus.rs`. `form::submit` and `form::keep_from_submitting`, used to submit a Form (functions available only inside the crate), are in `src/form/mod.rs`.

## How to use TextInput (for the second session)

The details are in the doc of `src/text_input/mod.rs`. The main points are as follows.

- Make it with `cx.new(|cx| TextInput::new(window, cx).placeholder("…"))`, keep it in the view, and receive `TextInputEvent` with `cx.subscribe_in`.
- `TextInputEvent` has `Change`, `Enter`, `Focus` and `Blur`, and also `Up`, `Down`, `Left`, `Right`, `Escape`, `Tab { shift }`, `BackspaceAtStart` and `Paste`, which pass keys the field does not use to its owner. ↑↓ in Command Menu and Combobox are received as `Up` and `Down`.
- It draws no border, background or padding. The component around it draws them. The text size and line height are inherited from the values set on the parent element (such as `.tw_text_sm()`).
- The component around it calls `input.read(cx).focus(window)` in the `on_mouse_down` of its frame. Pressing outside the field takes the focus away, as in a browser (`keep_focus` can keep it from going away).
- Tab moves to the next tab stop with `focus::tab`. With `tab_navigation(false)`, Tab propagates to the parent, so a component that uses Tab itself stops the propagation (otherwise the outermost element of the window moves the focus).
- Pressing Enter in a one-line field submits the `Form` around the field (the same as a browser's implicit submission).
- Entering a one-line field with Tab selects all its text, as in a browser. The selection color is 25% of `Theme::accent` (`selection:bg-accent/25` on easyui.site).
- Main builders: `multiline`, `password`, `max_length`, `disabled`, `default_value`, `submit_on_enter`, `tab_navigation`, `arrow_keys_to_owner`, `paste_to_owner`, `text_align`, `max_height`, and the settings for text and colors. There are also `set_…` methods to change them later.
- Cursor: `move_to_start`, `move_to_end` and `select_all` move it, and `is_cursor_at_start` and `is_cursor_at_end` read its position. `insert` replaces the selection and puts text at the cursor, the same as typing (it does not send `Change`). These were added for Prompt Input's history (↑↓).
- When the border is needed too, passing it to `egpui::form::Input` or `Textarea` of Form, or to `LockInput`, gives it EasyUI's border and focus ring.

## Differences from EasyUI, by component

### DrawCheckbox

- The keyframes of the box's `scale` are reproduced by changing the width and height while keeping the center. The mark's `scale` is the size it is drawn at (GPUI has no `transform`).
- The mark is drawn in a `canvas`, with each of its two lines drawn as far as `pathLength`. The ends and the corner of the lines are rounded with round quads (GPUI's path lines have square ends).
- The `scaleX` of the bar in the indeterminate state is reproduced by growing its width from the left edge inside a box 10px wide (`transformOrigin: left center`).
- The invisible `<input type="checkbox">` (`sr-only`) is reproduced by an element of size 0 that holds the focus handle. Tab stops at it, Space toggles it, and Enter submits the Form around it. The ring (`peer-focus-visible:ring-2`) shows only when it was reached with Tab. Pressing the box toggles it, and the focus leaves the field that had it (the same as pressing a `<div>` in a browser). Pressing the label focuses the checkbox without showing the ring.

### LockInput

- The ring's `scale` (0.94 to 1) is reproduced by changing how far the four sides are drawn in toward the center, the corner radius, and the shadow's spread.
- The inner 1px `box-shadow` is a 1px border on a layer over the field (GPUI's shadows are only on the outside).
- `leftIcon` and `rightIcon` are taken as `Icon`, and LockInput colors them (GPUI's svg does not use the parent's text color).
- The label's `tracking-tight` (letter spacing) is drawn with `text::TrackedText`, wrapping at the width of the box (GPUI's text has no letter spacing).
- `disabled` is the `disabled` of `TextInput` (it is an attribute passed to the `<input>`).

### Expandable Search

- Pressing the box focuses the field 100ms later (following the original `setTimeout(…, 100)`). Tailwind's `sm:` applies to windows 640px wide or more.

### iOS-style Search Bar

- React's `value` and `onChange` pair became a form where the bar holds the text in a `TextInput` and reports to `on_change` every time it changes. `set_value` sets it from outside.
- The clear button's `scale` (0.8 to 1) changes its size while keeping the center.
- `collapsedWidth` and `expandedWidth` are GPUI lengths (px, rem or a fraction of the parent's width). A change between values of the same kind is animated; a change between px and a fraction happens at once.

### OTP Input

- `value` is the initial code, and `set_value` changes it from outside. Unlike React's controlled `value`, the boxes do not stay unchanged until the parent passes a new value.
- The pop when a digit is entered (`scale: [1, 1.25, 1]` with a spring) is not reproduced. framer-motion's spring uses only the first and last keyframes (1 and 1), so the box does not move on easyui.site either. This was confirmed by reading the framer-motion code that the site loads.
- There is no `className` or `boxClassName` (GPUI has no class names).

### Form

- The field components are under `egpui::form`, and only the six `Form…` types are exported at the crate root. If `Input` or `Switch` were at the root, it would read as if there were no other component of that kind.
- `Form` submits when Enter is pressed in a one-line field, a checkbox, a radio or a closed select (the same as a browser). The submit button calls the same handler from its own `on_click` (GPUI has no `type="submit"`). `noValidate` has nothing to turn off.
- `FormItem` has no `error` (EasyUI also only receives it and does not use it).
- `FormMessage` takes its text as `error`, and keeps showing that text while it disappears.
- The `htmlFor` of `FormLabel` is `html_for` (the `FocusHandle` to focus when it is pressed). Its content is taken as text, and `tracking-tight` is drawn with `text::TrackedText`, wrapping at the width of the box. In a label of several lines, the `*` sits to the right of the longest line (in a browser, after the last word), because the `*` is laid out in a flex row.
- Focus ring: text fields and `Select` show the ring for as long as they have the focus (the same as a browser). `Switch` (a `<button>`) shows `focus-ring` only when it was reached with Tab, and pressing it focuses it without showing the ring. The `sr-only` `<input>` of `Checkbox` and `RadioGroupItem` is an element of size 0. Tab stops at it, and no ring shows. Pressing the box does not bring the focus; pressing the label does.
- The keys of `Select` follow the `<select>` of macOS. When it is closed, Space and ↑↓ open it, and Enter submits the Form. When it is open, ↑↓ move, Enter and Space pick, and Escape closes it. Jumping to an item by typing is not reproduced.
- `Textarea` has no `resize-y`. Its height is 90px (`min-h-[90px]`; the height of 2 lines is less than that), and its content scrolls.
- In a browser, the OS draws the list of a `Select`. Here a panel in the Theme's colors appears below the field, with a mark on the selected item. `children` (`<option>`) are taken as `SelectOption`.
- The dot of `RadioGroupItem` slides over from the item selected before (`layoutId`). It moves when items with the same `name` are in the same parent. `RadioGroup` also matches a browser's radio in changing the selection with the arrow keys and in having a single tab stop.
- Icons (such as `Input::left_icon`) are taken as `Icon`, and the field gives them the color of `text-subtle`.

### Combobox

- `value` is `set_value`, and `defaultValue` is `default_value`. `onValueChange` is passed the picked value and never `null` (EasyUI also calls it only with picked values).
- The panel's `scale` (0.96 to 1 when it comes in, to 0.97 when it goes out) is not reproduced, and only the opacity moves (there is no `transform` to shrink it together with its content).
- An option's `icon` is taken as an `IconName` and drawn at 16px in the row's text color (following `[&>svg]:size-4` and `currentColor`). The row decides both the size and the color, so only the name is taken.
- The underline of the part that matches the search is drawn right below the text (GPUI has no `underline-offset`).
- The `:focus-visible` outline of the global CSS (`indicator_active`, 2px, 2px outside) shows around the search field, and its top side is cut at the panel's edge (the same as `overflow-hidden` cutting it). The button shows the ring and the outline only when the list was closed with Enter or Escape, or when it was reached with Tab. They do not show when the list was closed by clicking an item (checked on easyui.site).
- The panel is drawn over the page with `deferred`, so the search field comes last in GPUI's Tab order. While it is open, Tab from the button moves to the search field, and Tab and Shift+Tab from the search field move to what comes after and before the button (following the DOM's order). Shift+Tab from the element after the Combobox moves to the button, not to the search field.
- There is no `className` (`w-64`). The width is 256px.
- When the options exceed `max-h-64`, the page's 6px scrollbar (`::-webkit-scrollbar` in `index.css`) is drawn with the shared `scrollbar::Scrollbar`. It is cut by the panel's rounded corners, and its thumb can be dragged and becomes `--border-hover` on hover.

## Visual comparison with the demo

The pixels of the gallery's images (2x) were compared in numbers with the `getBoundingClientRect()` and `getComputedStyle()` of the demos on easyui.site, in both the dark theme and the light theme. For motion, the values of every frame were recorded in a demo opened in a way that does not stop its motion, and compared with the values at the same times from `Spring::at` and the easing formulas. The demo's motion starts 1 frame (8 to 16ms) later than the gallery's formulas (because framer-motion starts moving on the next frame). The comparison was shifted by that amount.

For hover, the mouse cannot be moved in the gallery's images, so the code was read to check that the colors and times of the original classes are reproduced. The only demo that shows a disabled state is Vite in Combobox (opacity 0.4), and it was the same.

Two differences remain in all components.

- easyui.site puts `letter-spacing: -0.011em` on the body (−0.176px at 16px), and GPUI has no letter spacing. Text comes out slightly wider (the card of iOS-style Search Bar is 419px wide instead of 410.4px, and the distance between DrawCheckbox's items is 1 to 2px wider).
- The window does not come to the front when the gallery writes an image, so GPUI's `cx.on_focus` is not called. Expandable Search expands on the notice of focus, so it does not expand in the images. Its expanded form was captured and compared in a build temporarily expanded from the start (not committed).

### Expandable Search

- What was the same: the closed box (160×36, background `#0e0e0e`, border `#1f1f1f`, corner radius 14, `shadow-xs`), the kbd of ⌘K (31.8×21), and the position of the text below. The expanded box (280×36, background `#141414`, border `#4a4a4a`), the placeholder, the 2px ring of the input field, and the clear button (18×18, a 2px outline 2px outside). In the light theme too, the box stays `#0e0e0e` (as in the demo). The width's motion (`springSnappy`) is within 0.5px at the same time.
- What was fixed: the in-between values of the border and background colors. The demo (framer-motion 13) mixed the two colors linearly in sRGB as they are, and `motion::mix` gave brighter colors than that (at 34ms the border's R was 40 in the demo and 44 in the earlier gallery). They are now mixed with `motion::mix_css`.
- Remaining differences: only the two shared by all.

### iOS-style Search Bar

- What was the same: the card's height of 138, the pill (220×40, 340×40 when focused, input field 284×24), the background and border colors, the 2px ring of the input field, the clear button (20×20, a 1px white ring), and the colors in the light theme. The width's motion (`springSmooth`) and the clear button's opacity (easeOut over 0.15 seconds).
- What was fixed: the clear button's size (0.8 to 1) went from easeInOut to easeOut. Measured in the demo, it moved with easeOut, 1 frame later than the opacity (the progress at 54ms was 0.445 in the demo, 0.454 for easeOut and 0.196 for easeInOut).
- Remaining differences: the card's width (letter spacing). The `transition-all duration-200` of the pill's border and background colors cannot be measured, because CSS transitions are stopped in Chrome on this Mac, so the code was read to check that it is reproduced with Tailwind's 0.2 seconds.

### LockInput

- What was the same: the label (14px, line 20px, 500), the field (384×44, corner radius 14, background and border colors), the focus ring (2px, `#f2f2f3` at 0.2 in the dark theme, `#0a0a0a` at 0.15 in the light theme), the inner 1px border (`#343438` in the dark theme, `#d4d4d8` in the light theme), and the input field's outline (2px, 2px outside).
- What was fixed: (1) On the gallery's page, the field stretched to the right edge of the window, because taffy lays out the inside of a `max_w` box at the width before `max_w`. It was put in a box 384px wide. (2) The focus ring was drawn with GPUI's shadow, and the inside of the field was painted with the ring's color too (GPUI's shadows also paint the inside of the element). It is now drawn with the line of `focus::outline`.
- Remaining differences: the two shared by all, and the label's `tracking-tight`.

### OTP Input

- What was the same: the boxes (40×48, gap 8px, corner radius 11.2), the background `#1c1c1f` and border `#29292c` in the dark theme, the background `#e5e7eb`, border `#fff` and focus border `#7c3aed` in the light theme, the first box's outline, and the digits (18px, 500). After 3 digits are entered, the focus moves to the 4th box. The values of every frame also confirmed that the size of the demo's boxes stays at 1 and does not move when a digit is entered.
- What was fixed: nothing.
- Remaining differences: only the two shared by all.

### DrawCheckbox

- What was the same: the 16×16 box, the label 10px to the right, 20px between items, the colors of checked and unchecked boxes (the dark theme and the light theme), the indeterminate bar (10×2), and the Tab ring (2px of blue outside 2px of the background color). For motion, the box's size (`[0.9, 1.04, 1]`, 0.32 seconds), the mark's size (`[0.6, 1.18, 1]`, 0.36 seconds), the lines' length (0.28 seconds) and the mark's opacity (easeOut over 0.12 seconds) all overlapped to within 0.01.
- What was fixed: the in-between values of the box's background and border colors are now mixed linearly in sRGB (at 19ms the background's R was 169 in the demo and 198 by the earlier gallery's formula).
- Remaining differences: only the two shared by all.

### Form

- What was the same: the card (448×385, corner radius 25.2, background and border colors), the positions of the fields and the select and their height of 40, the divider, the 16×16 checkbox, the 36×20 Switch and the position of its circle, the submit button's height of 40 and its color, in the dark theme and the light theme. The focused forms (the field's border `#343438` with a 2px blue ring and a 1px outline, and the 1px outline 1px outside the Switch and the submit button). The motion is the same `springSnappy` and Tailwind times as the original.
- What was fixed: nothing.
- Remaining differences: the two shared by all, and the select's list (not compared, because the OS draws it in a browser).

### Combobox

- What was the same: the button (256×40, corner radius 14, colors in the dark theme and the light theme), the focus ring, the open panel (8px below the button, height 299, corner radius 19.6, border), the search row's height of 41, the background color and mark of the selected row (height 52), and the opacity of Vite. The opacity of the opening motion (spring 520/38/0.7) is within 0.005 at the same time, and the closing motion (easeOut over 0.1 seconds) is also the same.
- What was fixed: the demo's list showed a 6px scrollbar, and its rows were 240px wide. The gallery had no scrollbar, and its rows were 246px wide. The track (`--bg`) and the thumb (`--border`, round) are now drawn, and the rows are 240px wide. The thumb's height of 244.5 is also the same as the demo's.
- Remaining differences: the panel's `scale` (0.96 to 1), and that the thumb cannot be dragged ("Differences from EasyUI" above). While the panel is faint, a little of the shadow's color shows through inside the panel, because GPUI's shadows also paint the inside of the element.

## Comparison after merging the shared parts

After 4 sessions had merged each group's functions into the shared parts (`docs/porting/merge.md`), the 7 components were compared with the demos once more, in a build with 63deb53 of feat/easyui-all merged in. Along the way, 136ce8f (wrapping and "…" for `TrackedText`), 0d02144 (wrapping inside a flex row) and 6b50ae3 (writing images on another thread), which the integrating session had added, were merged in too.

It was compared as follows.

- The gallery was captured with `EGPUI_SHOT` (4000ms after launch) and `EGPUI_SCRIPT` (pressing, hovering, Tab and typing), the same operations were done on the demo in Chrome, and the images were compared with `getBoundingClientRect()`, `getComputedStyle()` and the screen. Both the dark theme and the light theme were compared.
- The gallery's area is 980px wide and the demo's area is 740px wide (window 1108px), so horizontal positions were compared by their distance from the center of the area.
- Partway through a motion: it took 100 to 160ms from press and release until it appeared in the image (the opacity of Combobox's panel was converted to a time with the spring formula). Anything earlier does not get captured. Partway images were captured 2 to 3 times, to check that the captured values lie on the formula.
- On the 7 pages, the component was pressed, then Tab, Enter, Space and Escape were sent, then it was pressed again and Space, Enter and Escape were sent. Every page ran to the end, with no panic.
- hover: captured by putting the mouse over the element with `move` in `EGPUI_SCRIPT`. The 4 places whose original class has a hover (Combobox's button, the pill of iOS-style Search Bar, and Form's fields and Select) all became the same color as the demo (see each component's section below).

What had changed since the previous comparison (`TrackedText`, `Scrollbar`, `TruncatedText`, `ShadowSize`, `layout::on_bounds`, `keyed_focus`, `with_motion`, and the layout of the gallery's area) had not added differences from the demo in any component. What was fixed are differences that remained from before, and differences that became visible with this way of capturing.

Three differences remain in all components.

- The `letter-spacing: -0.011em` of easyui.site's body is not applied, following the shared rule (the crate doc). Text comes out slightly wider (the card of iOS-style Search Bar is about 8px wider; the 3 items of DrawCheckbox are 349px wide, 342.3px in the demo).
- The demo's area puts only the demo at its vertical center. The gallery's pages stack demos with changed props below the demo, so pages taller than the area are laid out from the top of the area (the 32px of p-8). The layout inside the demo is the same. The vertical position was the same in OTP Input, Combobox and Form, whose demo alone is taller than the area. It differed in the 4 whose demo's top edge on easyui.site is at 137px (LockInput), 138px (Expandable Search), 103px (iOS-style Search Bar) and 163px (DrawCheckbox) (all 32px in the gallery).
- The window does not come to the front when capturing, so GPUI does not call `on_focus` (GPUI sends focus notices only while the window is in front). Expandable Search, which expands on the notice of focus, does not expand in the images when focused with Tab. It expands when pressed (the press handler also expands it).

### Combobox

- What was the same: the button (256×40, 40px from the top of the area, with the same left edge of the text), the open panel (8px below the button, height 299), the search row of 41, the selected row of 52, the 6px scrollbar (track `#111113` in the dark theme and `#fafafa` in the light theme, thumb `#29292c` and `#e4e4e7`, thumb height 244.5), the colors in the dark theme and the light theme, the hover border (`#404040` in the dark theme, `oklch(0.371 0 0)` = neutral-700 in the demo; `#d4d4d4` in the light theme), and the Tab ring. Partway through opening, an opacity of 0.79 to 0.93 was captured all 3 times. By the formula of the spring (520/38/0.7), these are the values 107 to 158ms after release. Partway through closing was captured in only 1 of 3 times (opacity 0.21, the value at 61ms of a 0.1-second easeOut).
- What was fixed: nothing. After the change to the shared `Scrollbar`, `TruncatedText` and `ShadowSize::Lg`, the values were the same as in the previous comparison.
- Remaining differences: the panel's `scale` ("Differences from EasyUI" above).

### Expandable Search

- What was the same: the closed box (160×36) and its colors, the light theme, and the box expanded by pressing (280×36, background `#141414`, border `#4a4a4a`, the placeholder, the 2px outline of the input field, and the kbd of ⌘K). In the previous comparison it did not expand when captured; this time it expanded when pressed, and was the same side by side with the demo's screen. Partway through expanding, 2 of 3 times had the same form (width 248px, border `#3f3f3f`), with both the width and the border color 0.73 of the way (as the original moves both with one spring).
- What was fixed: nothing.
- Remaining differences: the three shared by all.

### iOS-style Search Bar

- What was the same: the card's height, the pill (220×40, 340×40 when pressed), the colors, the input field's ring, the clear button and the "Active query" row when text is entered, the light theme, and the hover border (`#343438` and `#d4d4d8`; the background does not change, and `hover:bg-surface-hover` is set on the clear button). It also expanded with Tab (this is decided by `is_focused` at draw time, so it expands even when the window is not in front).
- What was fixed: nothing.
- Remaining differences: the three shared by all.

### LockInput

- What was the same: the field (384×44, x 518 to 902), the colors in the dark theme and the light theme, the ring and outline when focused with Tab, and the cursor landing where it was pressed.
- What was fixed: (1) The label's `tracking-tight` was applied with `TrackedText`. The glyphs of "Email" are 33.5px wide (the demo's text is 34.24px wide, including the blank space outside the glyphs). A long label wrapped after the same word as the demo (line widths 342 and 125px, 342.83 and 126.2px in the demo, 20px between lines). (2) When entered with Tab, the demo selects all of the field's text. The gallery put the cursor at the end (fixed in TextInput, below).
- Remaining differences: the three shared by all.

### OTP Input

- What was the same: the positions of the boxes (every 48px from −140px off the center of the area, 208px from the top), 40×48, the background `#1c1c1f` and border `#29292c` in the dark theme, the first box's outline (2px, 2px outside, `#3b82f6`), the focus moving to the 4th box after 3 digits are entered, and the purple border in the light theme.
- What was fixed: nothing.
- Remaining differences: only the letter spacing shared by all.

### DrawCheckbox

- What was the same: the layout and colors of the 3 items (the dark theme and the light theme), the Tab ring, and the forms partway through a press (the same form both times, background `#c8c8c9`, the box slightly smaller) and at the end.
- What was fixed: the bar of the indeterminate state grew from the center of the box to both sides. The demo's `scaleX` has `transformOrigin: left center`, so it grows from the left edge. The bar was put in a box 10px wide, and images right after launch confirmed that it grows from 9px to 10px with its left edge staying at 785pt.
- Remaining differences: the three shared by all.

### Form

- What was the same: the card (48px from the top of the area), the fields, Select, divider, checkbox, Switch and submit button, the light theme, the hover border (`#343438` for the fields and Select, `rgb(52, 52, 56)` in the demo too), the Tab ring, and the position of Select's list (right below the field; the same after the change to `layout::on_bounds`).
- What was fixed: (1) The `tracking-tight` of FormLabel was applied. The width of the label text is now within 0.5px of the demo's. The `*` after "Project Name" is at x=588.5 (587.55 in the demo). At first, putting `TrackedText::wrap` in a flex row split it into 2 lines, and the second line overlapped the field, so the integrating session was told. 0d02144, where this was fixed, was merged in, and the label now wraps. (2) Entering a field with Tab selects all its text (TextInput).
- Remaining differences: the position of the `*` in labels of several lines ("Differences from EasyUI" above). Login and Sign Up of other groups use the same FormLabel, so their labels now have the letter spacing. Sign Up was captured to check that it is not broken.

### TextInput (LockInput, Form, iOS-style Search Bar, Expandable Search and Combobox's search field)

- What was fixed: Chrome selects all the text when a one-line `<input>` is entered with Tab. It does not when the field is pressed, when its label is pressed, or on `focus()`. TextInput now selects everything only when the focus came by key (`focus::tab` and `focus::focus_from_key`). The selection color was also changed to 25% of `Theme::accent`, the same as `selection:bg-accent/25` on easyui.site's body (the earlier default was blue, 35% of `indicator_active`). It is `#4f4f50` in the dark theme and `#b7b7b8` in the light theme, the same as the formula for the demo's color.
- How it works: GPUI does not call `on_focus` unless the window is in front, so whether the focus has arrived is checked before drawing. Whether it came by key is told by which came last: the window's mouse down (`window.on_mouse_event`) or a key (`cx.intercept_keystrokes`). `focus::tab` stops the key's propagation, so Tab does not reach `observe_keystrokes`.

## Decisions and reasons

- **Components made as an Entity and components made as RenderOnce**: components that hold text themselves (`ExpandableSearch`, `IOSSearchBar`, `OTPInput` and `Combobox`) are Entities. Components that only take the attributes of an `<input>` and draw a border (`LockInput`, `form::Input` and `form::Textarea`) are RenderOnce and take an `Entity<TextInput>` held by the parent. This lets the `TextInput` hold the `value`, `placeholder` and `disabled` that were passed to the `<input>` in React, as they are.
- **Submitting a Form is a GPUI action**: checked in Chrome, Enter on a checkbox and on a closed select submitted (that Enter in a one-line field submits is the browser's rule), Enter on a Switch (`type="button"`) only toggled it, and Enter on the submit button submitted only once. The earlier Form submitted whenever the Enter key reached it, so pressing Enter on a focused Button submitted twice, through the Form's submission and the Button's click. Now only the fields that submit send an action with `form::submit`, and Form receives it. Components that use Enter themselves (Combobox's search field, and iOS-style Search Bar with `on_submit`) stop the submission with `form::keep_from_submitting`, following the original `preventDefault()`.
- **The `<input>` of Checkbox and Radio is an element of size 0**: on easyui.site, pressing DrawCheckbox's box moved the focus to the body, and pressing the label brought the focus to the checkbox (`:focus-visible` was false). A focus handle on the box would take the focus when it is pressed, so, as with the invisible `<input>`, it was put on an element of size 0 that cannot be pressed.
- **Buttons take the focus when pressed, and show the ring only when reached with Tab**: these were changed to the form of the shared `focus::is_focus_visible` (the clear buttons of Expandable Search and iOS-style Search Bar, Switch, and Combobox's button). Before, they were made not to take the focus when pressed. The show-password button in Form's Input has `tabIndex={-1}`, so Tab does not stop at it, and pressing it takes the focus.
- **Tab and Escape in Combobox**: following the original behavior, Tab does not close the list. While the list is open, Escape closes it and goes back to the button wherever the focus is. This is received with `observe_keystrokes`, to match the original `usePopover`, which listens to the document's keydown.
- **The easing of framer-motion transitions that give only a duration**: the code of framer-motion 13.1.0, which easyui.site loads, was read as easeOut for opacity and the like, and easeInOut for `scale`, `x` and the like. When the demo's values were recorded every frame in the third round of work, `scale` moved with easeOut both in the clear button of iOS-style Search Bar and in Combobox's panel. The opacity of DrawCheckbox's mark, and the opacity and `scale` of the clear button of iOS-style Search Bar, were made easeOut.
- **In-between colors use `motion::mix_css`**: in addition to colors moved by CSS transitions, colors moved by framer-motion's `animate` (DrawCheckbox's box and Expandable Search's box) were also measured in the demo to be mixed linearly in sRGB as they are, so they use `motion::mix_css`.
- **The focus outline of the global CSS is reproduced**: EasyUI's `index.css` draws a 2px `--indicator-active` outline, 2px outside, on a focused `a`, `button`, `input`, `textarea`, `select` or `[tabindex]`. A component's `outline-none` comes before this rule, so it cannot remove it (`focus-visible:outline-none` can). The input field of iOS-style Search Bar removes the outline with `focus-visible:outline-none` and shows the 2px ring of `focus-visible:ring-2` (it comes after `focus:ring-0`, so it wins; checked on easyui.site).
- **FormLabel takes text**: `TrackedText`, which applies the letter spacing, takes text. AGENTS.md says to take children (ReactNode) as `impl IntoElement`, but a label's content is text, so it is `impl Into<SharedString>`. Login and Sign Up of other groups, which use FormLabel, also pass text, so they build as they are.
- **The selection color matches easyui.site's body**: every component's demo is seen under the body's `selection:bg-accent/25 selection:text-text-primary`. This color was made TextInput's default. `selection_color` changes it for one component.
- **The odd parts of easyui.site are reproduced as they are**: in DrawCheckbox the mark is white even in the dark theme, and can hardly be seen on the `#f2f2f3` box. In OTP Input the border does not turn purple on focus in the dark theme (`dark:border-border` wins over `focus:border-[#7C3AED]`). Both were checked to look the same on easyui.site.

## Suggestions for the shared parts

These are points the integrator is asked to change. They were not changed within the group.

1. **The record of focus by key stays after a click**: the handle recorded by `focus::tab` and `focus::focus_from_key` stays until the focus is next moved by key. If a button is reached with Tab, something else is pressed, and then the same button is pressed again, the ring shows even though the focus came from a click. The record should be cleared on mouse down on the outermost element of the window.
2. **When the focused element disappears, return the focus to the outermost element of the window**: Expandable Search's clear button disappears when pressed, and iOS-style Search Bar calls `window.blur()` on Escape (following the original `blur()`). In both cases no element has the focus any more, and as the crate's documentation says, Tab no longer reaches the outermost element of the window. In a browser the body has the focus and Tab can continue. The gallery's outermost element should receive `cx.on_focus_lost` and focus its own handle.
3. **Correct the description of `Tween::ease_in_out`**: "a framer-motion transition with only a duration is easeInOut" did not hold on easyui.site. In the measured values, both `opacity` and `scale` move with easeOut ("Decisions and reasons" above). `x` and `y` were not measured. The other groups should also be checked for places that use `Tween::ease_in_out` for a transition with only a duration.
4. **`deferred` elements come last in the Tab order**: GPUI's Tab order is the draw order, so a field inside a panel drawn on top with `deferred` becomes the last tab stop of the page. Combobox corrected the order itself, but the same happens in the popovers and menus of other groups.
5. **Replace `expandable_search::SM` with `tailwind::BREAKPOINT_SM`**: replaced in merge-layout (done).
6. **Chrome on this Mac has "Reduce motion" enabled**: easyui.site has `<MotionConfig reducedMotion="user">`, so in this Chrome framer-motion's `scale`, `x` and `y` do not move, and CSS transitions take 0.01ms. When other groups check motion in Chrome, they should also check in the code whether not moving is the original motion. It is also necessary to wait a little before reading, so as not to read values partway through a transition. Even in a demo opened with JS's `matchMedia` replaced, CSS's `@media (prefers-reduced-motion: reduce)` still applies, so the in-between values of CSS transitions cannot be measured.
7. **Two points when drawing a ring in GPUI**: GPUI's `box-shadow` also paints the inside of the element, so a ring around an element without a background has to be drawn with a div's border. Also, the position of an absolute child is measured from inside the parent's border, so the ring goes in an outer div without a border. (`focus::outline` and `focus::outline_with_border` were added, and group inputs used them.)
8. **Change `motion::mix` to the way framer-motion 13 mixes**: framer-motion 13 on easyui.site mixed colors moved with `animate` linearly in sRGB as they are (both the hex colors of Expandable Search and the CSS variable colors of DrawCheckbox). `motion::mix` is described as "how framer-motion mixes" and mixes by light intensity, so in-between colors come out brighter than the demo's. Other groups (`animated_file_upload`, `focus_mode`, `wallet_balance`, `text_scramble_decoder` and others) use it too. This was sent to the integrating session. (`motion::mix` became linear in sRGB. Done)
9. **The gallery has no focus at all when it starts**: Tab right after launch does not move the focus anywhere (after pressing an empty part of the area, it moves from the next Tab). In a browser, the first Tab after loading moves to the first element. The outermost element of the window in `examples/gallery/main.rs` should be focused at launch. The gallery's first tab stop is the "Light" button at the top, so reaching the component takes 2 presses of Tab.
10. **`on_focus` is not called when capturing**: the window does not come to the front when capturing, so GPUI does not send focus notices. Components that move on `on_focus` (Tab in Expandable Search) cannot be compared in images. It would help to be able to capture with the window in front. TextInput's select-all does not use `on_focus`; it looks at the focus before drawing.
11. **Keys whose propagation was stopped do not reach `observe_keystrokes`**: `focus::tab` stops the propagation of Tab, so observers of `cx.observe_keystrokes` are not called on Tab. Components that need to know whether the focus came by key use `cx.intercept_keystrokes` (called before the key is dispatched). This should be written in the doc of the shared parts.

## commit

Besides the commits for each component, the first round of work fixed the following.

- Add text alignment (`text_align`) and handing over of pastes (`paste_to_owner`) to `TextInput` (for OTP Input)
- Add the focus outline to the input components
- Make the opacity of DrawCheckbox's mark easeOut
- Make pressing DrawCheckbox's box not take the focus
- Make Tab in DrawCheckbox move the focus to the next element

The second round of work (keyboard operation and focus rings) is the following commits.

- Make Form's submission and the keys of its fields the same as a browser's (also Tab and Enter in `TextInput`)
- Add to TextInput an API to read the cursor's position, an API to move it to the start, and an API to insert text
- Make DrawCheckbox's focus and keys the same as a browser's checkbox
- Make pressing LockInput's label focus the field
- Make Combobox's keys and focus rings the same as EasyUI's
- Make Expandable Search's clear button reachable with Tab
- Show the ring on the input field of iOS-style Search Bar, and make its clear button reachable with Tab

The third round of work (comparison with the demos) is the following commits.

- Keep LockInput's focus ring from painting the inside of the field
- Make the field on LockInput's page 384px wide, the same as the demo
- Draw the same scrollbar as the page's in Combobox's list
- Move the size of iOS-style Search Bar's clear button with easeOut
- Make the color changes of Expandable Search and DrawCheckbox linear in sRGB

The fourth round of work (comparison after merging the shared parts) is the following commits.

- Grow the bar of DrawCheckbox's indeterminate state from the left edge
- Apply the letter spacing of tracking-tight to the labels of LockInput and Form
- Wrap LockInput's label at the width of its box
- Wrap FormLabel's label at the width of its box
- Select all the text when TextInput is entered with Tab
- Write the comparison after merging the shared parts in the report of group inputs
