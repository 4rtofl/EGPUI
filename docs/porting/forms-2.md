<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group forms-2

The 5 components of group forms-2 (Login, Sign Up, Activity Feed, Animated File Upload and Money Card) were built by copying EasyUI's values (props and defaults, variants, states, colors, spacing, corner radii, shadows and animations). Each component has a gallery page with the same content as the demo in EasyUI's docs (`docs/detail/demos/items/<slug>.demo.tsx`). The Money Card page also has, below the demo, the wiring example at the end of `MoneyCard.tsx` (`MoneyCardDemo`).

In the second pass, the keyboard operation and the focus rings of the 5 components were matched to EasyUI. The elements the browser's Tab stops at (a `<button>` that is not `disabled`, an `<a>` with `href`, an `<input>`, an element with `tabIndex={0}`) are Tab stops in their original order, and when one is focused by key, the ring is drawn as its original classes (`focus-visible:ring-*`, `focus-ring`, `outline-none`) and the `:focus-visible` rule of `index.css` say. At the same time, the code was moved to `Button`'s `font_weight`, `Tween::ease_in_out` and `motion::mix_css`, which had been added to the shared parts, and the `.line_height()` calls that set the same value were removed.

In the third pass, the 5 components were captured side by side with easyui.site's demos, their positions, sizes, colors and text were compared as numbers, and the differences were fixed (the section "Visual comparison with the demo").

In the fourth pass, they were compared with the demos once more in the build made after the shared parts were merged (the section "Comparison after merging the shared parts"). With `scrollbar::Scrollbar` and `text::TrackedText`, which had been added to the shared parts, the scrollbars and `tracking-*` that the third pass had left as "not in GPUI" are now drawn.

There are 10 requests for the integrator (the next section). As of the fourth pass, 1, 2, 3, 5, 9 and 10 are done in the shared parts, and of 4 only `ease-out` is done (it was replaced with `Easing::TAILWIND_EASE_OUT`; the easing of `animate-pulse` remains inside the group). The shared parts (`focus`, `motion`, `icon`, `icon_names`, `theme`, `tailwind`, `assets`, `button`, `lib.rs`, and the gallery's `main.rs` and `pages/mod.rs`) and the other groups' modules (`overlay.rs`, `vector.rs` and so on) were not changed.

## Requests for the integrator

### 1. Show the ring on focus moved by `overlay::trap_tab` too (done: `trap_tab` moves it with `focus::tab`; the sheet's handling after Tab was removed)

`overlay::trap_tab` moves the focus with `window.focus_next` and `focus_prev`, so `focus::is_focus_visible` does not become true. In the browser, focus moved by Tab shows the `:focus-visible` ring. For now, Money Card's sheet (`src/money_card/sheet.rs`) calls `focus::focus_from_key` on the focused handle after calling `trap_tab`. Once `trap_tab` calls `focus_from_key` itself, those 3 lines of `sheet.rs` can be removed.

### 2. Show the ring on focus moved by Tab in `TextInput` too (done: `TextInput` moves it with `focus::tab`)

When Tab is pressed, `TextInput` calls `window.focus_next` or `focus_prev` itself and does not pass the key to its parent. So when Tab moves to the element after an input field (Login's "Forgot password?", Activity Feed's live button and so on), `focus::is_focus_visible` does not become true and no ring shows (checked by sending Tab to the gallery). This group sets `tab_navigation(false)` on its 5 input fields and leaves Tab to the outermost `focus::tab` (for Money Card's note field, to the sheet's `trap_tab`). Once `TextInput` calls `focus_from_key` itself or leaves Tab to `focus::tab`, `tab_navigation(false)` can be removed. The same goes for the other groups' input fields.

### 3. Put a function that makes a Tab handle for each element in `focus` (done: `focus::keyed_focus`)

When a `<button>` or an `<a href>` is drawn with a `div`, a key is made from the component's id and `window.use_keyed_state` keeps a `cx.focus_handle().tab_stop(true)` under it. In this group that is gathered in one function, `auth_card::tab_stop`, which the 5 components call (adding a new module needs a change to `lib.rs`, so it was put in `auth_card.rs`). `Button` and other groups' files such as `package_box.rs` write the same thing themselves. Once `focus` has the same function, `auth_card::tab_stop` can be removed and that one called instead.

### 4. Add the easings of Tailwind's `ease-out` and `animate-pulse` to `motion` (`ease-out` is done: replaced with `Easing::TAILWIND_EASE_OUT`)

`motion` has Tailwind's `ease-in-out` (`Easing::TAILWIND`, `cubic-bezier(0.4, 0, 0.2, 1)`) but not the following 2, so this group writes their values itself.

- `ease-out` (`cubic-bezier(0, 0, 0.2, 1)`): `CSS_EASE_OUT` in `src/money_card/mod.rs`
- `animate-pulse` (`cubic-bezier(0.4, 0, 0.6, 1)`): `src/activity_feed.rs` and `src/animated_file_upload.rs`

### 5. Merge the other groups' functions that do the same calculation (done)

This group stopped using the following functions and replaced them with those of the shared parts. The functions remain because other groups still use them.

- `overlay::tween(d)` is the same as `Tween::ease_in_out(d)`
- `vector::mix_srgb`, `chart::mix_srgb` and `card_canvas::mix_srgb` mix colors as CSS does, which is the same calculation as `motion::mix_css`

### 6. Add a closing animation and a bottom placement to `Dialog` (if wanted)

In a narrow window (under 640px), Money Card's sheet comes up from the bottom of the screen and closes when the handle at its top is dragged down. In a wide window it appears in the center. Both animate as they close. The `Dialog` of group overlays has neither a closing animation nor a bottom placement, so the sheet was put together from the functions of `overlay.rs` (`overlay`, `modal_focus` and `trap_tab`) in `src/money_card/sheet.rs`. If `Dialog` gains these, `sheet.rs` can be rebuilt on top of `Dialog`.

### 7. Decide whether to share the formatting of numbers, currencies and dates (`Intl`) and the local time

Money Card writes its amounts and dates with `Intl.NumberFormat` and `Intl.DateTimeFormat`. Neither the crate nor GPUI has a replacement, so `src/money_card/format.rs` does it by hand.

- Digit grouping, decimal point and currency symbols: English, Japanese, Chinese, Korean, German, French, Spanish and the languages that group digits the same way (including India's grouping by 3 and 2 digits) are in a table; the others are written as in American English
- Local time: read by calling C's `localtime_r` on 64-bit Unix (`unsafe extern "C"`, the first `unsafe` in this crate). Other environments write it in UTC

If other components will write dates or amounts too, the integrator should decide whether to add a crate such as `chrono` or `icu`, or to move this table to the shared parts.

### 8. Let `Assets` load SVGs of our own (if wanted)

`Assets` only serves Lucide's icons, so the SVGs that EasyUI writes inline (the GitHub and Google logos of Login and Sign Up; Money Card's arrows, close, delete, copy, hexagon, Dribbble ball and check) are drawn on a `canvas` from paths parsed by `vector.rs`. If `Assets` could serve SVG files of our own, they could be drawn with `svg().path(…)` and the drawing code could go.

### 9. Put a function that draws letter spacing (`tracking-*`) in the shared parts (done: `text::TrackedText`)

GPUI has no letter spacing, so Money Card's balance, "YOUR BALANCE" and amounts are drawn by `tracked` in `src/money_card/mod.rs`. It shapes the string into one line with `window.text_system().shape_line`, reads each character's width from the characters' positions, and lays out one element per character, each as wide as "the character's width + the spacing" (only adding a margin to one-character elements accumulates, once per character, the amount GPUI rounds up when it measures a text's width, and made "YOUR BALANCE" 5.4px wider than in the demo). It cannot be used for text that wraps. If other groups have large numbers or headings with `tracking-*`, they can use it once it is moved to `tailwind` or `theme`.

### 10. Add to the "known GPUI behavior" that an absolute child with no position is placed inside the padding (done: the table in `AGENTS.md`)

Unlike in CSS, a child with `.absolute()` and none of `top`, `left` and `inset` is placed inside its parent's padding (where the content starts). The background of Money Card's balance panel (a `canvas` placed with `.absolute().size_full()`) was off by the padding (24px to the right and 22px down) and stuck out of the card, so it was changed to `inset_0()`. If `AGENTS.md` says to add `inset_0()` when a background or a border is laid over with `absolute`, the other groups can avoid this too.

## What the group shares

Both were added to `lib.rs` as `mod` (not exposed outside the crate).

- `src/auth_card.rs`: what Login and Sign Up share. What EasyUI's `Login.tsx` and `SignUp.tsx` each write out again is in one place here: the card and the light at its top, the heading, the error banner, the social buttons and the divider below them, the submit button, the link at the bottom, and the validation of the input (the form of the email address, whether a field is empty, the number of characters). `SocialProvider` is defined here and made public from `login`. `tab_stop`, which the 5 components use (the function that makes a Tab handle for each element), is here too
- `src/layout_motion.rs`: the replacement for framer-motion's `layout`. When a list changes and a row's place changes, it moves the row from its old place to the new one with a spring. Activity Feed's rows and Animated File Upload's files use it. So that rows move only when the list has changed, the caller passes a number that it increases at every change (`generation`)

## Decisions

What `AGENTS.md` did not settle was decided as follows.

- **Money Card is a folder**: in one file it would be over 3,000 lines, so, as `AGENTS.md` says, it was split into `src/money_card/mod.rs` and the files under it (`art.rs` for the drawings, `format.rs` for numbers and dates, `sheet.rs` for the sheet's frame, `transfer.rs` for the sheet's content)
- **Money Card's sheet is not built on the `Sheet` of group overlays**: that `Sheet` is a copy of EasyUI's Sheet component, and it differs in both look and motion from Money Card's `Sheet` (the handle for the one from the bottom, the 420px box in the center, the fixed spring)
- **`accept` of the file picker**: the system's file picker (`prompt_for_paths`) has no setting that limits the kinds of file, so files that do not match `accept` are taken out after the choice. Dropped files are not checked, as in the browser
- **The `:focus-visible` ring is drawn on `outline-none` buttons too**: `:where(a, button, input, textarea, select, [tabindex]):focus-visible` in `index.css` (2px of `--indicator-active`, offset 2px outward) is inside `@layer utilities` and is written after `outline-none` in the same layer, so the ring shows on `outline-none` buttons too (on easyui.site's Money Card, it was checked that a 2px blue ring shows on every `outline-none` button). Elements with `focus-visible:outline-none` (Activity Feed's search field) and with `.focus-ring` (the rule outside the layers wins: 1px of `--accent-ring`, offset 1px outward) are drawn as those classes say
- **Money Card's `focus-visible:ring-*` is not drawn on buttons with an inline `boxShadow`**: on the contacts, Settings, Activity, Receive and Send, the `boxShadow` of `style` overrides the shadow of Tailwind's ring, so on easyui.site too the ring does not show and only the `:focus-visible` outline does. EGPUI also draws only the outline
- **The ring of Money Card's sheet**: Tab does not stop at the sheet's box (`tabIndex={-1}`), but the box takes the focus when the sheet opens. On easyui.site, the box shows the `:focus-visible` ring only when the sheet was opened by key, so if the focus at the time `show` is called came from a key, the focus is moved to the box with `focus::focus_from_key` after opening, and the ring is drawn outside the box (the box clips its content, so the ring is drawn on the element outside it)
- **The keys that type Money Card's amount**: EasyUI's `onKeyDown` is on the `div` of the transfer screen, so digits, `.`, `,` and Backspace type the amount only while the focus is on a button in that screen or on the note field. They do not while the focus is on the sheet's box or on the close button. In EGPUI too, the key handling was moved from the sheet's box to the element of the transfer screen. Enter presses the button when on a button (GPUI presses it when the key is released), and submits when on the note field
- **The replacement for `scale`**: animations that change size were applied to the layer that draws the background, the border and the shadow (`pressable::scaled`). In Money Card's buttons and contacts, the text and the icon visibly shrink too, so there it is also applied to the text size and the icons. The `scale` of Money Card's sheet and of its info popover is left out, and only their opacity and position move
- **How it was checked (second pass)**: the screen cannot be captured on this Mac, so the Tab order and the rings were decided by checking the order and the classes of the original source's elements one by one, and by reading in Chrome, on easyui.site's Money Card, the ring that shows when an element is focused by Tab. Then code that sends Tab, Shift+Tab, digits and Escape in turn, and a log that writes out the focused element and whether its ring shows, were added temporarily to the gallery pages of the 5 components and run; the order and the rings were checked, and the code was put back. Money Card's sheet was opened by temporarily adding a function that opens it from the same state as when it is opened by key (GPUI's key up cannot be sent from outside the crate, so pressing with Enter was not sent)
- **How it was checked**: for behavior that needs a click or a key (opening a sheet and sending or requesting, a transaction being added, adding and removing files, the live stream), the code was temporarily changed to do that operation from the start, run for 5 to 10 seconds, and put back before the commit. When Activity Feed's copy was checked, `x` was written to this Mac's clipboard once

## Visual comparison with the demo

### How it was compared

- The gallery's window was written out as an image with `EGPUI_SHOT`, and the positions of the elements' edges were measured in steps of 0.5px by reading where the color of the image's pixels changes. easyui.site was opened with Claude in Chrome, and `getBoundingClientRect()` and `getComputedStyle()` of the demo's elements were read. The two are compared by position from the card's top left
- Both the dark and the light colors were captured. None of the 5 components' demos has a `dark` class on its outermost element, so they follow the site's colors. Other sessions switch the site's colors too, so for every comparison the class of `html` in the session's own tab was set again before reading
- To compare states, the demo was put in them by pressing buttons, dropping files with a `DragEvent`, typing in input fields and so on, and the gallery was captured with a temporary change that starts it in that state, put back before the commit (Login's input errors, Sign Up's password strength, Activity Feed's opened row and Live Stream, Animated File Upload's list of files and the drag over it, Money Card's Send, Receive, Activity and Settings sheets and the "i" popover)
- For the motion, the final shapes were captured and compared, and for the times and curves, the source's `transition` (`springSnappy`, `springGentle`, `duration`, `bounce`, `ease`, `delay`) and the values in the code were checked against each other one by one. All were the same. The shapes partway through were not compared, because there is no way to capture the demo and the gallery with their start times aligned

### Login (`login`)

- What was the same: the card's size (448px wide), the positions of the heading, the social buttons, the divider, the input fields and the checkbox (within 0.5px), the colors of the background, the borders and the text in dark and light, and, with the input errors showing, the color of the fields' borders (`rose-500/50`), the position of the messages and the card's height (630.5px; 630.25px in the demo)
- What was fixed:
  - `mt-2` was added to the Sign In button. It was missing, so everything from the button down was 8px higher than in the demo
  - The line "Don't have an account? Sign up" at the bottom was given a line height of 24px as in the demo, and the button was placed 5.5px from the top of the line (in the demo, the button is inline in a line of 16px text). The card's height became 581.5px, the same as in the demo
  - The blur of the light at the top (`blur-2xl`) was made a standard deviation of 40px with `theme::gaussian_shadow`
- Remaining differences: letter spacing (`tracking-tight`, `tracking-widest` and the page's `letter-spacing: -0.011em`) is not in GPUI, so it is not applied (in the fourth pass, `tracking-*` came to be drawn)

### Sign Up (`sign-up`)

- What was the same: the positions of the 4 input fields, the terms line, the button and the divider below (within 0.5px), the card's height (731px; 730.8px in the demo), the light theme's background (`#ffffff`), border (`#e4e4e7`) and input field background (`#f1f1f2`), and the position (467px from the top), width (92.5px) and colors of the password strength bars
- What was fixed: `mt-3` was added to the Create Account button. The line at the bottom and the light at the top come from the same functions as in Login, so they were fixed likewise
- Remaining differences: letter spacing, as in Login

### Activity Feed (`activity-feed`)

- What was the same: the positions of the search field (224×30px), the filter buttons (26px tall), the rows (85.5px tall, 10px apart), the rows' icon boxes and the trace buttons on the right, the card's height (431.5px), the positions inside an opened row and its height (316.5px; 316.4px in the demo), and the colors when Live Stream is pressed. In the light theme, the rows' titles and "All" stay white from `text-white`, as in the demo (this is what EasyUI's classes say)
- What was fixed: the `:focus-visible` ring of the buttons with a border (Live Stream, the filters and trace) is now drawn 2px away from the outside of the border with `focus::outline_with_border` (until then it was drawn 1px, the border's width, further in)
- Remaining differences:
  - On easyui.site, when a row is opened and the list scrolls, a 6px scrollbar appears and the rows become 6px narrower. GPUI has no scrollbar, so the rows' width does not change (in the fourth pass, it came to be drawn)
  - The page's `letter-spacing: -0.011em` is missing, so the filter buttons are 1 to 2px wider

### Animated File Upload (`animated-file-upload`)

- What was the same: the drop area's size (512×180px), background (`#0e0e0e`) and dashed border (`#1f1f1f`), the position of the icon box (44px from the top), the height of the file rows (65px while uploading, 66.5px when finished), the 8px between them, the progress bar at their bottom (2px), and the rows' background in the light theme (`#e5eeec`, which is `emerald-500/5` over the Preview panel's background)
- What was fixed:
  - "Drop files here" and the text below it were to the right of the area's center. The width of the element that holds the text came from its content, and taffy centered it at the narrow width it had measured first, so the element was given `w_full`
  - `scale: 1.01` while a file is dragged over was applied to the background only. In the demo the whole area grows (the icon box and the text too), so it was applied to the sizes of the icon box and the text as well. The icon box's position became 39px, the same as in the demo
  - "Clear Completed" was shown in capitals as "CLEAR COMPLETED". The heading's `uppercase` does not reach the button because of Tailwind's preflight (`button { text-transform: none }`), so the original letters were kept
- Remaining differences: `tracking-wider` of the list's heading is not applied (in the fourth pass, it came to be drawn)

### Money Card (`money-card`)

- What was the same: the card's size (480×515px; 480×514.9px in the demo), the position of the balance panel (14.4px from the top left) and the bright spot of its background (36% from the left), the layout of the contacts, the last transaction and the buttons at the bottom, the sheets' sizes and positions (Send's 420×698px, Activity's height of 298px and the positions of its row lines, the positions of Receive's input field and rows of keys), the size and position of the "i" popover (210px wide, 80.5px from the top), and the values of the transitions. The colors inside the card do not change in the light theme (they are all set with `neutral-*`), and the gallery does the same
- What was fixed:
  - The background of the balance panel (a radial gradient) was off by 24px to the right and 22px down, and stuck out of the card. The background's `canvas` had been given no position; it was changed to `inset_0()` (request 10)
  - The letter spacing of the balance (`tracking-[-0.035em]`), of "YOUR BALANCE" (`tracking-[0.05em]`), of the last transaction's amount (`tracking-[-0.02em]`) and of the amount typed in the sheet (`tracking-[-0.03em]`) is now drawn by placing each character (request 9). The extent of the balance's characters came within 1 to 2px of the demo, and the "YOUR BALANCE" badge became 141px wide (140.6px in the demo)
  - The blur of the Send button's shine (`blur-[9px]`) was made a standard deviation of 9px with `theme::gaussian_shadow`
- Remaining differences:
  - The page's `letter-spacing: -0.011em` is missing, so the text of the "i" popover wraps one word earlier than in the demo ("…moment a payment" in the demo, "…moment a" in the gallery). The number of lines is the same, 3
  - The Receive sheet is cut at its height limit (88% of the window's height), and "pay.example/ana" at the bottom is reached by scrolling. In the demo's window (812px) the top of the letters shows; in the gallery's window (800px) it does not. In both, it comes into view when scrolled. easyui.site's scrollbar is not in GPUI, so it is not drawn (in the fourth pass, it came to be drawn)
  - The content of the demo's Receive sheet is 6px narrower because of the scrollbar (likewise matched in the fourth pass)

## Comparison after merging the shared parts

### How it was compared

- The gallery was captured in the dark theme and the light theme with a build that had taken in `feat/easyui-all` up to f46b701. The gallery's panel now has the same form as easyui.site's Preview panel (`min-h 440`, `p-8`, centered at the content's width), so the site's panel was also given the gallery's width of 980px with JS, and the two were compared by position from the panel's top left
- The demo's motion was read in a tab where the reduced-motion setting (Chrome on this Mac has `prefers-reduced-motion: reduce`) had been taken off through `matchMedia`: after a press, `getBoundingClientRect()` and `getComputedStyle()` were read at every frame drawn. The gallery was pressed and captured with `EGPUI_SCRIPT`
- What does not fit in the window, and long headings, were captured with builds whose pages were changed temporarily, and put back before the commit
- On the 5 pages, in the dark theme and the light theme, Tab, Enter, Space, Shift+Tab, Escape and clicks on the component were sent, and it was checked that nothing crashed and that the log had no panic

### Shapes partway through the motion

- They could not be compared with their times aligned. When one image per launch was captured with `at`, the time from the press to the capture differed by 100ms or more from launch to launch (with Money Card, one image captured at 3110ms was further open than one captured at 3150ms, and in one captured at 3260ms the sheet had not appeared yet). When images were captured every 40ms in one launch, each took 50ms or more, so by the second image the sheet was already 0.96 to 1.0 open. So the shapes partway through were compared where they had progressed by the same fraction, and for the times and curves the values of the original code (checked against the source in the third pass) were taken as correct
- Money Card's sheet (`{ type: "spring", duration: 0.45, bounce: 0.1 }`, rising from 12px below, opacity 0 to 1):
  - `Spring::from_duration(0.45, 0.1)` gives a stiffness of 355.2 and a damping of 33.9. The fractions of the demo's position (0.19 at 58ms after the press, 0.54 at 100ms, 0.72 at 142ms, 0.89 at 183ms, 0.95 at 225ms) were the same, within 0.04, as this spring's values delayed by 15ms
  - In the gallery, the opacity progresses by the same fraction as the position (0.26 at 9px below, 0.54 to 0.55 at 5.5px below, 0.91 at 1.5px below). In the demo, the opacity is ahead of the position (0.30 at 9.7px below, 0.59 at 5.5px below, 0.90 at 1.4px below). The original code gives both the same transition, so the gallery was left moving them by the same fraction. Why it is ahead in the demo could not be determined
- The opening of an Activity Feed row (with `springGentle`, the height of the JSON area from 0 to `auto`, opacity 0 to 1): the height of the demo's row (85.5px to 316.4px) had progressed by a fraction of 0.23 at 85ms, 0.60 at 168ms, 0.81 at 251ms, 0.92 at 334ms and 0.96 at 416ms. With 4 images captured in a row after a press in the gallery, both runs gave the same sequence (0.19, 0.57, 0.80 and 0.92; and 0.02, 0.50, 0.78 and 0.89)
- The error message below Login's input fields (`FormMessage` of `Form.tsx`, with `springSnappy`, height 0 to `auto`, from 4px above to 0): the height of the demo's card (581.25px to 630.25px) had progressed by a fraction of 0.57 at 73ms, 0.86 at 140ms, 0.96 at 206ms and 0.99 at 273ms. With 3 images captured in a row in the gallery, both runs gave 0.54 to 0.55, 0.93 to 0.94 and 0.98. Sign Up uses the same `FormMessage`
- For Animated File Upload, files can be neither dropped nor chosen from `EGPUI_SCRIPT`, so the shapes partway through a file being added were not compared

### Login (`login`)

- What was the same:
  - The card's position and size (448×581px at (266, 48) in the panel; 448×581.3px in the demo)
  - The card after the errors show (48 to 678px; 48 to 678.25px in the demo) and the positions of the error messages (within 0.5px of the demo)
  - The widths of the labels ("Email*" at x 300 to 337px, "Password*" at 300 to 360px; the text boxes in the demo are at 299 to 337.2px and 299 to 360.3px). This is because group inputs applied `tracking-tight` to `FormLabel`
  - The colors of the dark theme and the light theme
- What was fixed: the heading's `tracking-tight` is now drawn with `TrackedText::new(title, -0.025).wrap()`, and the divider's `tracking-widest` with `TrackedText`. "Welcome back" is at x 409.5 to 571px (the text box in the demo is at 408.7 to 571.3px), and the divider's text at 435 to 544px (434 to 546px in the demo). A long heading ("Welcome back to the EasyUI workspace of your team") wrapped into 2 lines at the same place as in the demo, with the first line at 335 to 645px (333.8 to 646.2px in the demo) and the second at 358.5 to 621.5px (357.8 to 622.2px in the demo)
- Remaining differences: the page's `letter-spacing: -0.011em` is not applied, so the other texts are a little wider than in the demo ("Remember this device" is at x 326 to 450px; 325 to 446.6px in the demo)

### Sign Up (`sign-up`)

- What was the same: the card's position (48px from the top of the panel), the right edges of the labels ("Full Name*" 361.5px, "Email Address*" 384px, "Password*" 360px, "Confirm Password*" 405.5px; 361.46px, 384.05px, 360.30px and 405.52px in the demo; before group inputs' change they were 3 to 5px wider), and the colors of the dark theme and the light theme
- What was fixed: the letter spacing of the heading and the divider, which are drawn by the same functions as in Login
- Remaining differences: the page's `letter-spacing: -0.011em`, as in Login

### Activity Feed (`activity-feed`)

- What was the same: the card's position and size (916×431.5px at (32, 32) in the panel), and that in the light theme the titles, "All" and the first row's icon show white on a white background (as EasyUI's `text-white` says)
- What was fixed:
  - When a row is opened and the content no longer fits in the list, a 6px scrollbar is now drawn with `scrollbar::Scrollbar` and the rows are 6px narrower. The rows are 864px wide (864px in the demo), with the 4px of `pr-1` and the scrollbar (x 921 to 927px) to their right; the thumb is 201.5px (202px when calculated from the list's height of 320px and the content's 507px), and the card is 474.5px (475px in the demo)
  - In the gallery's second demo (`enableFilters={false}`), the line below the search field ran past the card's right edge to the edge of the panel. `page()` had come to place its content in the center at the content's width, so the section shrank to the width of its title's text, and taffy laid out its full-width child at the wide width it had measured before. The section was put in a full-width box
- Remaining differences: the page's `letter-spacing: -0.011em` is missing, so the filter buttons are 1 to 2px wider

### Animated File Upload (`animated-file-upload`)

- What was the same: the drop area's position and size (512×180px at (234, 130) in the panel), and the colors of the dark theme and the light theme
- What was fixed:
  - `tracking-wider` of the list's heading is now drawn with `TrackedText`. In the demo, the "Clear Completed" button also took the heading's 0.55px through `letter-spacing: inherit`, so it was made the same. "FILES (4)" is at x 239 to 299.5px and "Clear Completed" at 636 to 740px, inside the text boxes in the demo ("Files (1)" at 238 to 302.4px, "Clear Completed" at 634.8 to 742px)
  - The progress bar stuck out of the row's rounded corners. Chrome cuts the bar to the shape of the corners with the row's `overflow-hidden` and corner radius, but GPUI's `overflow_hidden` cuts to a rectangle, so the bar is now drawn with `canvas_2d::fill_clipped`, cut to the shape of the row's inner corners (radius 18.6px)
  - The gallery's 3 lower demos (compact with `initialFiles`, a failing `uploadHandler`, disabled) were placed to the right of the panel's center. As in Activity Feed, taffy had laid out the full-width child in the section at the width it had measured before. The child was given a width of 512px (the same as `w-full max-w-lg`)
- Remaining differences: the shapes partway through a file being added were not compared ("Shapes partway through the motion" above)

### Money Card (`money-card`)

- What was the same:
  - The card's position and size (480×515px at (250, 56) in the panel; 480×514.85px in the demo)
  - The "YOUR BALANCE" badge (x 420 to 561px; 419.7 to 560.3px in the demo)
  - The Receive sheet's height (88% of the gallery's window of 800px, 48 to 751px in the panel) and the strength of the backdrop (`bg-black/35`; the background of #18181b becomes #101012)
- What was fixed:
  - When the content no longer fits in the sheet's body, a 6px scrollbar is now drawn with `scrollbar::Scrollbar`. As in the demo, a dark scrollbar shows at the right of the white sheet, and its bottom right is cut by the sheet's corner (28px)
  - The remaining `tracking-*` are now drawn with `TrackedText`: the sheet's heading (`-0.01em`), the heading after sending (`-0.02em`) and the last transaction's title (`-0.01em`, cut with "…" by `truncate()`). "Dribbble Pro" is at x 361.5 to 469px (the text box in the demo is at 359.8 to 470.2px; before, it reached 471.5px)
  - Tailwind's `ease-out`, which was written inside the group, was replaced with `Easing::TAILWIND_EASE_OUT` (the same value)
  - `overlay::trap_tab` now moves the focus with `focus::tab` and shows the ring where it lands, so the code that showed the ring after Tab in the sheet was removed. A capture confirmed that the ring shows where Tab moves to
- Remaining differences:
  - The page's `letter-spacing: -0.011em` is missing, so the text of the "i" popover wraps one word earlier than in the demo
  - `backdrop-blur-[2px]` of the sheet's backdrop and the `scale` as the sheet opens are not drawn (as before: GPUI has neither background blur nor scaling of elements)

## By component

### Login (`login`)

- Module: `src/login.rs` (the shared part is `src/auth_card.rs`), gallery: `examples/gallery/pages/login.rs` (`-- login`)
- Types: `Login`, `LoginFormData`, `SocialProvider`

Differences from EasyUI:

- `logo` is taken as a function that builds the element (`Login::logo`). `logo={null}` is `Login::without_logo`
- The light at the top of the card (a gradient with `blur-2xl`) is drawn as 3 blurred white boxes laid over each other. GPUI cannot blur an element
- The logos of the social buttons are drawn from SVG paths (because `Assets` only serves Lucide's icons)
- The heading's `tracking-tight` and the divider's `tracking-widest` are drawn with `text::TrackedText` (the heading wraps with `wrap()`). The page's `letter-spacing: -0.011em` is not applied, so the other texts are a little wider than in the demo
- Enter in an input field submits. While loading it does nothing (the same as in the browser when the submit button is `disabled`)
- There is no `className`

### Sign Up (`sign-up`)

- Module: `src/sign_up.rs` (the shared part is `src/auth_card.rs`), gallery: `examples/gallery/pages/sign_up.rs` (`-- sign-up`)
- Types: `SignUp`, `SignUpFormData`

Differences from EasyUI:

- `logo` and `termsText` are taken as functions that build the element (`SignUp::logo`, `SignUp::terms_text`). `logo={null}` is `SignUp::without_logo`
- The 2 links in the default terms text do nothing when clicked or when Enter is pressed (EasyUI goes to the page's `#terms` and `#privacy`; GPUI has no page to go to). Like a link inside a label, clicking them does not toggle the checkbox. Their underline is drawn right below the text (GPUI has no `underline-offset`)
- The light at the top of the card, the logos of the social buttons, letter spacing, Enter and `className` are the same as in Login

### Activity Feed (`activity-feed`)

- Module: `src/activity_feed.rs` (the rows' motion is `src/layout_motion.rs`), gallery: `examples/gallery/pages/activity_feed.rs` (`-- activity-feed`)
- Types: `ActivityFeed`, `ActivityEvent`, `ActivityEventType`, `ActivityEventStatus`, `ActivityActor`, `PayloadValue`

Differences from EasyUI:

- `payload` (`Record<string, any>`) is taken as a list of pairs of a key and a `PayloadValue`. Its content is written in the same form as `JSON.stringify(payload, null, 2)`
- `events` is passed with `ActivityFeed::events` at first and with `ActivityFeed::set_events` afterwards (in place of the effect that copies new `events` into the state in EasyUI)
- The `scale` as a row appears (0.98 to 1) and the `scale` as it disappears (0.95) are not applied. A row that appears moves its opacity and its position from 8px below; one that disappears moves only its opacity
- The motion of the other rows to their new places (framer-motion's `layout`, `springSnappy`) moves only their position
- When the content no longer fits in the list, the same 6px scrollbar as on easyui.site is drawn with `scrollbar::Scrollbar`, and the rows are that much narrower
- The page's `letter-spacing: -0.011em` is not applied, so the filter buttons are 1 to 2px wider
- There is no `className` and none of the `<div>`'s other attributes (`...props`, `role="region"`, `aria-label`)

### Animated File Upload (`animated-file-upload`)

- Module: `src/animated_file_upload.rs` (the file rows' motion is `src/layout_motion.rs`), gallery: `examples/gallery/pages/animated_file_upload.rs` (`-- animated-file-upload`)
- Types: `AnimatedFileUpload`, `UploadFileItem`, `FileUploadStatus`, `FileUploadVariant`, `UploadProgress`

Differences from EasyUI:

- `<input type="file">` is the system's file picker (`App::prompt_for_paths`). `accept` cannot be passed to it, so files that do not match are taken out after the choice. A file is held by its path (`UploadFileItem::path` in place of `rawFile`), its size is read from the disk, and its type (`File.type`) is decided from its extension (as in the browser, `.ts` is `video/mp2t`)
- `onFilesSelected` receives a list of paths. `uploadHandler` returns a `Task`, whose error becomes the message (`err.message`; `'Upload failed'` when empty). Progress is reported with `UploadProgress`
- The `scale` of the drop area (1.01 while a file is over it) is applied to its background and border and to the sizes of the icon box and the text; the `scale` of the icon box (1.08) is applied to its background, border and icon. The `scale` as a file row appears (0.98) and the `scale` as it disappears (0.95) are not applied; only opacity and position move
- The motion of file rows to their new places (framer-motion's `layout`, `springGentle`) moves only their position
- `tracking-wider` of the file list's heading is drawn with `text::TrackedText` ("Clear Completed" also takes the heading's letter spacing through `letter-spacing: inherit`)
- The progress bar is drawn cut to the shape that the row's `overflow-hidden` and corner radius cut (inner corners of radius 18.6px), because GPUI's `overflow_hidden` cuts to a rectangle
- Sizes of 1 TB or more are written in GB (in EasyUI the unit becomes `undefined`)
- There is no `className`

### Money Card (`money-card`)

- Module: `src/money_card/mod.rs` and, under it, `art.rs`, `format.rs`, `sheet.rs` and `transfer.rs`, gallery: `examples/gallery/pages/money_card.rs` (`-- money-card`)
- Types: `MoneyCard`, `MoneyCardUser`, `Contact`, `Transaction`, `TransferRequest`, `Avatar`, `BuildAvatar`. The default values are available from `default_user`, `default_contacts` and `default_transactions`

Differences from EasyUI:

- `avatar` and `icon` (`ReactNode`) are taken as an `Avatar`: text (an emoji or an image's URL), a Lucide icon, Dribbble's ball (`BallIcon`), or a function that builds an element. A transaction's `date` is a `SystemTime`
- `onSend` and `onRequest` return a `Task`, whose error becomes the message (`e.message`; `"Something went wrong. Please try again."` when empty). In them, the parent calls `set_balance` and `set_transactions` to change the balance and the transactions
- Numbers, currency symbols and dates are written in the same form as `Intl` for the languages in the table of `format.rs`, and in the American English form for the others. Times are in the system's time zone on 64-bit Unix (`localtime_r`), and in UTC elsewhere
- The sizes set by the card's `cqw` (hundredths of its width) are calculated from the width measured in the previous frame. At 480px wide, as on easyui.site, they have the same values as on easyui.site
- The `scale` on a press (the buttons, the contacts, the close button) is applied to the background, the text and the icon about their center. The `scale` as the sheet opens (0.96) and the `scale` of the info popover (0.95) are not applied; only opacity and position move. The `scale` of the circle on the completion screen (0.6 to 1) is applied to its background and check
- The radial gradient of the balance panel (`radial-gradient`) is drawn as rings laid over each other with `vector::fill_radial`
- Blurs (`backdrop-blur-[2px]` of the sheet's backdrop, `blur(3px)` as the last transaction is replaced) are not applied. The Send button's shine (`blur-[9px]`) is drawn with a blurred shadow. The `inset` shadows are drawn as inner borders
- Letter spacing (`tracking-*`) is drawn with `text::TrackedText` (the last transaction's title is cut with "…" by `truncate()`). The page's `letter-spacing: -0.011em` is not applied, so the text of the "i" popover wraps one word earlier than in the demo. Amounts are written in tabular figures (`tnum`)
- When the content no longer fits in the sheet's body, the same 6px scrollbar as on easyui.site is drawn with `scrollbar::Scrollbar`, and its bottom right is cut by the sheet's corner (28px)
- In a narrow window, the sheet is closed by dragging its top down with the mouse (GPUI has no touch). Scrolling of the page under the sheet is not stopped (GPUI has no page scroll)
- There is no `className` or `style`. `useReducedMotion` is not read; everything always moves
