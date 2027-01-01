<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group inputs-2

The 8 components of group inputs-2 (Command Menu, Spotlight Search, Prompt Input, Chat, Model Picker, Code Snippet Deck, FAQ and Smart Comparison) were built by copying EasyUI's values (props and defaults, variants, states, colors, padding, corner radii, shadows and animations). The gallery pages have the same content as the demos that run on easyui.site's component pages.

The only changes are to this group's files and the lines added to `src/lib.rs` and `examples/gallery/pages/mod.rs`. The shared parts (`motion`, `icon`, `icon_names`, `theme`, `tailwind`, `assets`, `button` and the gallery's `main.rs`) and the files of other groups were not changed. What should be fixed there is written in the section "Suggestions for the shared parts".

## What was built

| Component | Module | gallery (`-- <slug>`) | Types |
|---|---|---|---|
| Command Menu | `src/command_menu.rs` | `command_menu.rs` (`command-menu`) | `CommandMenu` |
| Spotlight Search | `src/spotlight_search.rs` | `spotlight_search.rs` (`spotlight-search`) | `SpotlightSearch`, `SpotlightSearchItem` |
| Prompt Input | `src/prompt_input.rs` | `prompt_input.rs` (`prompt-input`) | `PromptInput`, `PromptModel`, `PromptSubmit` |
| Chat | `src/chat.rs` | `chat.rs` (`chat`) | `Chat`, `ChatMessageItem`, `ChatAttachment`, `ChatAttachmentKind`, `ChatConversationThread`, `MessageRole`, `MessageStatus` |
| Model Picker | `src/model_picker.rs` | `model_picker.rs` (`model-picker`) | `ModelPicker`, `AIModel`, `ModelBrand`, `ModelPickerVariant`, `demo_models` |
| Code Snippet Deck | `src/code_snippet_deck.rs` | `code_snippet_deck.rs` (`code-snippet-deck`) | `CodeSnippetDeck`, `SnippetItem`, `SnippetParameter`, `SnippetParameterType`, `SnippetParams`, `SnippetValue` |
| FAQ | `src/faq.rs` | `faq.rs` (`faq`) | `FAQ`, `FAQItem`, `FAQIconStyle`, `FAQVariant` |
| Smart Comparison | `src/smart_comparison.rs` | `smart_comparison.rs` (`smart-comparison`) | `SmartComparison`, `ComparisonPlan`, `ComparisonFeature`, `ComparisonCategory`, `ComparisonValue` |

The gallery files are under `examples/gallery/pages/`. All 8 components need text input or focus, so they are `Entity`s (`Render`).

In the second round, the keyboard operation and the focus rings of the 8 components were made the same as EasyUI's (using `focus::tab`, `is_focus_visible` and `focus_from_key` of `feat/easyui-all`). Along with this, the copies left in the group were replaced with the shared parts' own (`BREAKPOINT_SM` and `BREAKPOINT_MD`, `Tween::tailwind`, `mix_css` for the colors of CSS transitions, and the removal of `.line_height()` calls with the same value as `tw_text_*`).

Two parts used only inside the group were added (they are added to `lib.rs` with `mod` and not exposed outside the crate).

- `src/catalog.rs`: the list of EasyUI's components (`CATALOG_INDEX` of `catalog-index.ts`). These are the items that Command Menu and Spotlight Search show and search.
- `src/path_icon.rs`: an icon that draws SVG path data in a `canvas` (`PathIcon`). It draws the `<svg>`s of Prompt Input, Model Picker and Command Menu that are not files, because GPUI's `svg` can only draw asset files. It reads arcs (`A`) too. `round_dot`, which rounds the ends of lines, is also used for the ring of Prompt Input's send button.

Things that other groups keep inside the crate are used without changing them. If their names or values change, this group's components change too.

- Groups of the first round: `TextInput`, `dialog::Dialog`, `overlay` (`overlay`, `auto_height`, `trap_tab`, `track_pointer`, `arc_points` and `SpringValue`)

## Decisions and reasons

What `AGENTS.md` did not settle was decided as follows.

- **When the parent's callbacks are called**: if the parent's callback is called from a click inside the component, GPUI panics when the parent changes the component's Entity right there (because it updates the same Entity inside its update). So for closing (Command Menu and Spotlight Search) the component closes itself first and then calls the callback, and the other callbacks are called with `window.defer` after the component's update. In every component, the parent can call `set_*` inside a callback.
- **⌘K**: Spotlight Search's `enableGlobalShortcut` became GPUI's `intercept_keystrokes`, and ⌘K (Ctrl+K) opens and closes it wherever the focus is. Command Menu's ⌘K only closes it while it is open, as in EasyUI. What opens it is the ⌘K of easyui.site's whole page (the demo's "Press ⌘K anywhere on the page to open"), so in the gallery ⌘K opens it only while that page is drawn.
- **What cannot be seen in a browser**: easyui.site was opened in Chrome, and what cannot be seen there is not drawn. The `layoutId` backgrounds with `-z-10` (Code Snippet Deck's tabs and Smart Comparison's switcher at narrow widths) are under the parent's background and cannot be seen. On boxes with an inline `boxShadow` (Model Picker's list and Prompt Input's card), Tailwind's `ring-*` and `shadow-*` are gone.
- **The focus ring**: the ring of `:where(a, button, input, textarea, select, [tabindex]):focus-visible` in EasyUI's `index.css` (2px, 2px outside) is not removed by a component's `outline-none`, and is removed by `focus-visible:outline-none`. An element with `.focus-ring` has only the 1px ring. These cases are drawn differently, following `src/focus.rs`. Buttons and elements with `tabindex` show it only when `is_focus_visible` (reached with a key), and text fields and `<select>` always show it while they have the focus (it was checked in Chrome that a `<select>` pressed with the mouse is `:focus-visible` too).
- **Focus moved by a key**: where EasyUI moves the focus with `.focus()` (when a list opens, and when it goes back to the trigger after a choice), `focus::focus_from_key` is used when a key moved it and `FocusHandle::focus` when the mouse did. This is because a browser also gives `:focus-visible` to focus that a script moves after a key operation.
- **The click when a key is pressed**: GPUI calls the `on_click` of the focused element when Enter or Space is released. Where a component handled Space and Enter itself, that was removed and left to GPUI's click (with both, it would count as pressed twice). When Enter picks an item in a list, the focus returns to the trigger, and the release of Enter would become a click there and open the list again, so the click of every button that takes the focus goes through `focus::accepts_click`, which accepts only a click on the element that was focused when Enter or Space was pressed down. A div with `role="button"` (Smart Comparison's cards) is not clicked by keys in a browser, so it is selected on key down as in the original, and a click from a key is not accepted.
- **The keys of `<select>`**: Code Snippet Deck's select follows Chrome on macOS: while closed, ↑, ↓, Space and Enter open the list; in the open list, ↑, ↓, Home and End move, Enter and Space pick, and Escape and Tab close it. Chrome's real list does not take keys that are sent to it, so this could not be checked. It was decided from the request's "arrows and Enter of `select`" and the behavior of macOS.
- **Line height**: Tailwind v4's `text-xs` and the like have line heights of their own, and values like `text-[10px]` use the parent's ratio as it is. `text-xs` and the like are `tw_text_*`, and only line heights that differ from it (such as `leading-relaxed`) are laid over it with `.line_height()`.
- **How Chat's parts are divided**: EasyUI's `ChatHeader`, `ChatSidebar`, `ChatComposer` and so on were not made separate types; their props became builders of `Chat` (`title`, `subtitle`, `model_badge`, `placeholder`, `allow_attachments`, `empty_placeholder` and `on_retry`). This is because in GPUI a component placed as a child cannot read the parent's state (`useChat`).
- **A failed send in Prompt Input**: the behavior where the text comes back when `onSend` throws or rejects became: it comes back when `on_send` returns `false`.
- **How it was checked**: states that need an operation, such as open, replying and with attachments, were temporarily made the initial state, run for 5 seconds, and put back before committing.
- **The gallery's open button**: the open button of the Spotlight Search page is a `<button>` in the demo, so Tab stops at it, and it shows the 2px ring when reached with a key. When Enter in Spotlight closes it, `Dialog` returns the focus to this button and the release of Enter would open it again, so this button is limited with `focus::accepts_click` too.

## Differences from EasyUI by component

In all 8 components, the `role`, `aria-*` and `id` attributes, `className` and `prefers-reduced-motion` were not copied (because GPUI has no accessibility tree). The letter spacing of `tracking-*` is on single-line text, so it is drawn with `text::TrackedText` ("Comparison after merging the shared parts"). The letter spacing of easyui.site's `body` (`letter-spacing: -0.011em`) is not applied anywhere in the crate. The other differences are written below.

### Command Menu

- `isOpen` is `CommandMenu::set_open`. When it closes, the component closes itself and then calls `on_close`.
- The window's `keydown` (⌘K, Escape, ↑, ↓ and Enter) became the search field's `TextInputEvent` and key handling on the panel. Escape is taken by `Dialog`. While it is open the focus is inside the panel, so they work there.
- The search field takes the focus in the frame after it opens (so that `autoFocus` happens after `Dialog` has moved the focus to the panel). Tab in the search field is passed to `Dialog`, which keeps the focus inside the panel (if it were left to `TextInput`, it would move to the next element of the whole window).
- Picking with Enter closes it on the press, as in EasyUI, and `Dialog` returns the focus to the element that had it before opening. If that is a `Button`, or an element that limits its clicks with `focus::accepts_click`, the release of Enter does not press it. An element without that limit is pressed by GPUI on the release of Enter (this does not happen in a browser, which clicks on the press).
- `GithubIcon` is drawn with `PathIcon`. The dialog's differences are those of `Dialog` (no backdrop blur).
- As in EasyUI, the query and the selection stay when it is closed and opened again, and the list does not scroll to the row selected with ↑ and ↓.

### Spotlight Search

- `open` is `SpotlightSearch::set_open`. When it closes, it closes itself and then calls `onOpenChange(false)` and `onClose` once each (EasyUI calls them twice when one of its own items is picked).
- `enableGlobalShortcut` became `intercept_keystrokes`. ⌘K (Ctrl+K) opens and closes it, and Escape closes it.
- Tab in the search field is passed to `Dialog`, which keeps the focus inside the panel. When Enter picks an item and closes it, then as in Command Menu, the element that `Dialog` returns the focus to is pressed by the release of Enter if it is not limited with `focus::accepts_click`.
- An item's `icon` is taken as an `IconName`, like the crate's other items (`SidebarItem` and `ComboboxOption`). As in EasyUI, `icon` and `shortcut` are not drawn, and `recentSearches` is only taken and not used.
- As in EasyUI, the background of the selected row shows at once (because it has no value to animate), and the list does not scroll with ↑ and ↓.

### Prompt Input

- `onSend` returns a boolean, and with `false` the text and the attachments come back. `onSend`, `onStop` and `onModelChange` are called after the component's update.
- Files are passed as paths (`PromptSubmit::files`). The type is decided from the extension. The system's file dialog cannot be filtered with `accept`, so a file that does not match is refused after it is chosen (the same as a dropped file). Pasting files is not supported (GPUI's clipboard gives only images, and the field pastes text itself).
- Alt+Enter also sends.
- The glow (a blurred conic gradient) became blurred shadows colored in 4 directions.
- The `scale` on press and the `scale` of the chips and the list are left out (only the opacity of the chips and the list animates). The stop square, the arrow and the ring were reproduced by changing their size. When a chip disappears, the remaining chips move to their new places without sliding (`layout`).
- The drop overlay's `backdrop-blur-sm` is left out (because its background is nearly opaque). `ring-dashed` is a class that Tailwind does not have, so the ring is solid, as in EasyUI.
- The card's `ring-1` and `focus-within` rings do not show, as in EasyUI (because the inline `boxShadow` overrides them).
- `safeArea` is only taken (GPUI's windows have no safe area).
- A button reached with a key shows the ring of `focusRing` and, outside it, the page's `:focus-visible` ring. The model list (`tabIndex={-1}`) opened with a key shows the page's ring too. The text field's ring is cut by the field's box, as in EasyUI.
- Enter presses a button when it is released (a browser does it on the press). The buttons accept, through `focus::accepts_click`, only a click on the element that was focused when Enter or Space was pressed down, so after a model is picked with Enter, the list does not open again from the model button that the focus returned to.

### Chat

- Parts such as `ChatHeader` and `children` are not separate; their props became builders of `Chat` ("Decisions and reasons"). Callbacks are called after the component's update.
- An attached file's `url` is given its path (EasyUI leaves it empty). The type is decided from the extension.
- Inline code has only its background color and text color, without the `px-1.5 py-0.5` padding, the corner radius and the 11px size (because GPUI's text runs have no box and only one size).
- Scrolling to a new message takes 0.3 seconds (ease-in-out), because the browser decides the speed of `scrollIntoView({ behavior: 'smooth' })`.
- The sidebar in a narrow window is shown over the whole window, as EasyUI's `fixed` does. The backdrop's `backdrop-blur-xs` is left out.
- The shrinking of `whileTap` is left out. Enter during IME conversion does not send (EasyUI sends).
- The 6.5px under the text field were kept. They come from the line (16px text on a 24px line) that a browser makes around an inline `<textarea>`, and the value was measured on easyui.site.
- A button reached with a key shows `focus-ring` (1px), or, if it has no `focus-ring`, the page's `:focus-visible` ring (2px). Enter presses a button when it is released (a browser does it on the press).

### Model Picker

- `ModelPicker::on_change` is called after the component's update, so `set_value` can be called inside it.
- `transform: scale` is left out. Only the opacity and the position of the list animate (`scale` 0.97 and 0.98), and the trigger does not shrink when pressed (`active:scale-[0.985]`).
- The `filter: blur(4px)` when the name changes and the sheet's `backdrop-blur-[2px]` are left out.
- The mark's gradient mixes the provider's color and white in sRGB (EasyUI's `color-mix` is oklch). The `inset` shadow became a 1px line at the top.
- The sheet moves by dragging its handle with the mouse (a browser's `pointerdown` takes touch too). The page's scrolling is not stopped while it is open (GPUI has no page to stop).
- A button reached with a key shows the ring of `focusRing` and, outside it, the page's `:focus-visible` ring. The search field shows the page's ring while it has the focus, and a list without a search field shows it when opened with a key (the list's ring is cut by the box of the popover or the sheet).
- Enter presses the trigger when it is released (a browser does it on the press), so Enter opens the list on the release. The trigger accepts, through `focus::accepts_click`, only a click on the element that was focused when Enter or Space was pressed down, so after an item is picked in the list with Enter, the list does not open again from the trigger that the focus returned to.
- The `announce` region for screen readers is left out.

### Code Snippet Deck

- `code` is taken as text (`SnippetItem::new`) or as a function that builds it from the parameters (`SnippetItem::code_with`). The function reads values through `SnippetParams`, which branch on the same truthiness as JavaScript's `p.stream ? … : …` and `p.env || …`.
- The background under the tab (`layoutId`) is not drawn. With `-z-10` it goes under the background of the tab bar, and it cannot be seen on easyui.site either (checked in Chrome). Only the color of the tab's text animates.
- The checkbox and the select have the look of the `<input type="checkbox">` and `<select>` that Chrome draws under EasyUI's `color-scheme`. Where a browser opens the system's list, the select opens a list of its own below it.
- The select's keys are those of Chrome on macOS ("Decisions and reasons"). The checkbox is toggled with Space and not with Enter.

### FAQ

- The `openIds` kept by the parent are `FAQ::open_ids` and `FAQ::set_open_ids`. A press only calls `FAQ::on_open_change`, so the new ids are passed from inside it with `window.defer`.
- `answer` is text (`FAQItem::new`) or an element built every frame (`FAQItem::answer_with`). The search looks only at text answers (EasyUI also looks only at string answers). `icon` is an `IconName` and is given the color of the `span`. `renderIcon` is `FAQ::render_icon`.
- The answer's height is measured when it is drawn, so an item that is open from the start is drawn closed for the first frame only.
- While it has the focus, the search field shows the page's `:focus-visible` ring and `focus-ring`. The `focus-ring` of the question buttons is cut by the card's `overflow-hidden`, as in EasyUI.
- As in EasyUI, `group-hover:text-white` turns a hovered question white in the light theme too.

### Smart Comparison

- A value passed as an element (`ComparisonFeature::value_with`) always counts as a difference in "Differences only". EasyUI compares values with `JSON.stringify`, which GPUI's elements do not have.
- In the switcher at narrow widths, the background under the selected plan (`layoutId`) is not drawn. It cannot be seen because of `-z-10`, and it is the same on easyui.site. Only the color of the buttons' text animates.
- A feature's description (tooltip) shows above the Info button inside the category, and is cut in the same way as by EasyUI's `overflow-hidden`. `backdrop-blur-md` is left out (the tooltip's background is opaque).
- The selected card is laid out as a block, and the other cards with `flex justify-between`. In EasyUI too, merging the Tailwind classes gives that result.
- `uppercase` was reproduced by making the text upper case.
- A card (a div with `role="button"` and `tabIndex={0}`) is selected on the key down of Enter or Space, as EasyUI's `onKeyDown` does. Buttons are pressed by GPUI's click (on the release).

## Visual comparison with the demo

The pixels of the gallery's images (2x, sRGB) and the `getBoundingClientRect()` and `getComputedStyle()` of easyui.site's demos were compared by their numbers, in both the dark and the light theme. The open, selected and hovered shapes were captured with temporary builds that start in that state (not committed). The demos were measured in a tab opened so that motion is not stopped.

Two differences remain in common to all the components.

- easyui.site sets `letter-spacing: -0.176px` on all text, and GPUI has no letter spacing. Text becomes slightly wider (Spotlight Search's open button is 7px wider).
- Lists that scroll have no scrollbar. On easyui.site, a 6px scrollbar shows while the list overflows (Spotlight Search, Command Menu, Model Picker and Chat). After the shared parts were merged, it is drawn with `scrollbar::Scrollbar` (the next section).

The shapes in the middle of motion were compared on the motion that opens an answer of FAQ. In the demo, it had grown 35% at 104ms after the press, 73% at 203ms and 89% at 303ms. By the formula of the gallery's `Spring::GENTLE` (170, 26, 0.9), it is 41%, 74.5% and 90% at the same times, and the demo is behind only by the one frame that it starts late. When the gallery's images were captured in the middle, the shape differed from run to run even at the same time (item 4 of "Suggestions for the shared parts"), so the shapes in the middle were compared by the formula's values. The settled shape (300ms after the press and later) was compared by images and was the same as the demo's.

### Command Menu

- What was the same: on easyui.site Command Menu does not open (⌘K opens Spotlight Search), and the demo is only the text that explains how to open it. That text is the same apart from the letter spacing.
- What was fixed: the background color of the footer painted the box's lower corners square. GPUI's `overflow_hidden` does not clip to the rounded corners, so the footer was given the corner radius.
- Remaining differences: the 2 common ones.

### Spotlight Search

- What was the same: the open box (width 512, 96 from the top, corner radius 25.2), the header's padding (12 and 16), the list's padding of 6, the rows (height 40, corner radius 19.6), the color of the selected row, and the shape when there are no results. In both the dark and the light theme.
- What was fixed: the focus rings of the ESC badge and of the gallery's open button are now drawn outside the box's border with `focus::outline_with_border` (before, they were drawn further inside by the border's width).
- Remaining differences: the 2 common ones. The box's shadow keeps `shadow-elevated` (easyui.site's CSS gives it no shadow; this follows the rule in AGENTS.md to use the Theme's values as originally intended). There is no `backdrop-blur`.

### Prompt Input

- What was the same: the input box (height 100, with the positions of the text and the toolbar row within 1px), the model list (320×176, 46 from the top of the box), the send button, the bubbles of the sent text and the reply, and the stop button (a square with corner radius 14 and a turning arc). In both the dark and the light theme.
- What was fixed: (1) The model list's `ring-1` was drawn as a border, which changed the list's size by 2px. It is now drawn as a line outside the border, with `focus::outline` on a parent that does not scroll. (2) The background of the selected row could hardly be seen (the pixel is 38 in the demo and was 23 in the earlier gallery). It was written as `c.opacity(c.a * t)`, and GPUI's `opacity` multiplies the opacity, so it was applied twice. It became `c.opacity(t)`. (3) The bounds of the button measured to place the list were off, because the `.absolute().size_full()` canvas was placed inside the parent's padding, and the list came out 12px to the right. The canvas was given `top_0()` and `left_0()`.
- Remaining differences: the 2 common ones.

### Chat

- What was the same: the card (896×600), the sidebar (width 256, background `neutral-900/70`, border `neutral-800`), the input box (height 90.5, with the toolbar row 46.5 from the top), the background of the disabled send button, and the 2px ring of the text field.
- What was fixed: (1) The text in code blocks was made monospaced (Tailwind's preflight makes `<code>` monospaced). (2) The backgrounds of the code block's header, the sidebar, the main column and the input area painted the corners square. Each was given the corner radius. (3) The opacity of the thread's hover background, the bubble's icon and the buttons' backgrounds was applied twice; this was fixed (the same as in Prompt Input). (4) The focus rings of buttons with a border are now drawn outside the border.
- Remaining differences: the 2 common ones. The background of inline code has no `px-1.5 py-0.5` padding, corner radius or 11px size (GPUI's text runs have no box).

### Model Picker

- What was the same: the closed button (height 40), the open list (width 380, corner radius 25.2), the rows (height 68, demo 67.8, corner radius 14, with a white 7% background on the selected row), and the lines of the description, speed and intelligence. In both the dark and the light theme.
- What was fixed: (1) The list came out 7.5px to the right of the button's left edge, and the rows were 16px inside the list's edge (0 and 6 in the demo). This was because the canvas that measures the size was placed inside the parent's padding. The canvas was given `top_0()` and `left_0()`. (2) The opacity of the search field's ring was applied twice; this was fixed.
- Remaining differences: the 2 common ones.

### Code Snippet Deck

- What was the same: the header (height 59), the tabs, the Params and Copy buttons, the row that Params opens, the select (width 104.5, demo 103.5), the cURL code, and the footer. In the light theme, TypeScript's text and the highlighted lines cannot be seen, as in the demo (the original code writes them in white).
- What was fixed: (1) The backgrounds of the header and the footer painted the card's corners square. They were given the corner radius. (2) The canvas that measures the select's position was given `top_0()` and `left_0()`. (3) The focus rings of the select, the checkbox, Params and Copy are now drawn outside the border.
- Remaining differences: the 2 common ones. The select's arrow is lucide's ChevronDown, which is thinner than the arrow of Chrome's select.

### FAQ

- What was the same: the search field (height 40), the category buttons, the question box (672×240.5), the background of a hovered heading (`#18181a`), and a hovered question turning white in the light theme (the original code's `group-hover:text-white`). Also the shape with an answer open (46.5px taller, demo 46.8px).
- What was fixed: (1) Each question was 5px too short. The badge is an inline-block that sits on a line with 16px text and a 24px line height, 7px below the top of the line. It was given that line's height and position. (2) The hover backgrounds of the first and last headings painted the box's corners square. They were given the corner radius. (3) The focus rings of the search field and the category buttons are now drawn outside the border.
- Remaining differences: only the common letter spacing.

### Smart Comparison

- What was the same: the header row (a line at 67 from the top of the card), the row of plan cards (its lower line at 282.5, demo 282.3), the first category (its lower line at 491.5, demo 491.3), the shape after pressing Differences only, and the text of the Pro Team card not being visible in the light theme (the same as in the demo).
- What was fixed: the focus rings of the search field, Differences only, the plans' buttons and the cards are now drawn outside the border.
- Remaining differences: only the common letter spacing (`tracking-*`).

## Comparison after merging the shared parts

On the build of 63deb53 of feat/easyui-all, the 8 components were captured in the dark and the light theme and compared with easyui.site's demos (136ce8f and 0d02144 were merged in along the way too; what 0d02144 changed is `wrap()` and `truncate()` of `TrackedText`, and this group uses only the single-line form, so the images do not change). The demo's Preview area was made 980px wide with JS, the same as the gallery's, and positions from the top left of the area were measured with `getBoundingClientRect()`. The gallery's area starts at x 220 and y 65 of the window. The shapes after a press were captured with `EGPUI_SCRIPT`.

In all the components, the following became the same as the demo.

- Placement in the area: on all 8 pages, the position from the top left of the area is the same as the demo's within 1px (FAQ at x 154 and y 48, Smart Comparison and Code Snippet Deck at x 32 and y 32, Chat at x 42 and y 32, Prompt Input at x 106 and y 32, Model Picker's button at y 200, Spotlight Search's button at y 174, and Command Menu's explaining text at y 203).
- Scrollbar: in Spotlight Search's list, the thumb is 136.5px long (demo 136px) and the rows are 492px wide (demo 492px). In Chat's message list, scrolled to the bottom, the thumb is 360px (demo 361px). The colors are track #111113 and thumb #29292C in the dark theme, and track #FAFAFA and thumb #E4E4E7 in the light theme, the same as `--bg` and `--border` of tokens.css.
- The middle of motion: when a second image is captured in one run, it is captured late by the time taken to write the first image's PNG (about 250ms), so only one image was captured per run. `shot` waits 50ms after drawing before it captures, so what is captured is about 50ms after the `wait`.
  - The motion that opens an answer of FAQ: with `wait 50` (about 100ms after the press) it had grown 41 to 45%, and with `wait 150` (about 200ms) 73 to 77%, and the images of two runs were the same within 2px. By the formula of `Spring::GENTLE` it is 41% at 104ms and 74.5% at 203ms. The demo is 34% at 99ms, 55% at 151ms, 71% at 200ms and 88% at 299ms, and starts to move one frame (about 8ms) late. The fully open shape is +46.5px (demo +46.75px).
  - The motion that opens Model Picker's list (`EASE_OUT` over 180ms): with `wait 0` (about 50ms after the press), the top edge was 0 to 0.5px up, and the opacity of the selected row's background was 0.73 to 0.91. The demo has an opacity of 0.79 and is 1.2px up at 51ms, and 0.93 and 0.4px up at 78ms. By the formula it is 0.82 at 51ms and 0.94 at 78ms.
- Keys and clicks: with `EGPUI_SCRIPT`, clicks on the component (opening, selecting, tabs and categories) and Tab, Shift+Tab, Enter, Space, Escape and ↓ (and ⌘K for Command Menu) were sent to the 8 pages. All 16 runs, in the dark and the light theme, ran to the end and finished with exit 0, with no panic.
- Remaining differences: the letter spacing of easyui.site's `body` (-0.176px). Text with 25 to 35 characters on a line becomes 5 to 6px longer (Spotlight Search's open button is 358px, demo 353px; Command Menu's explaining text is 235.5px, demo 229.3px).

### Command Menu

- What was the same: the position of the explaining text. On easyui.site Command Menu does not open (⌘K opens the site's search), so the open shape was compared with the original source. The search field's `focus-visible:ring-2` (#3B82F6 of `--indicator-active`) shows when it is opened with a key, as in the original source. The list overflows, and the 6px scrollbar shows.
- What was fixed: nothing.
- Remaining differences: the letter spacing of `body`.

### Spotlight Search

- What was the same: the position of the open button, the open box (96 from the top, width 512), the rows (width 492, height 40, gap 2), and the scrollbar. In both the dark and the light theme.
- What was fixed: nothing.
- Remaining differences: because of the letter spacing of `body`, the open button is 5px wider.

### Prompt Input

- What was the same: the card (768×520), the input box (x 131 and y 413 from the top left of the area), and the model list (width 320, 8px above the button). In both the dark and the light theme.
- What was fixed: the character count (`text-[11.5px] tabular-nums`) was given `tw_tabular_nums()`. It shows only when the number of characters is over 85% of the limit, so it was not checked in an image (the gallery's `EGPUI_SCRIPT` has no step that types text).
- Remaining differences: the letter spacing of `body`.

### Chat

- What was the same: the card (896×600), the scrollbar of the message list, and the threads' headings. In both the dark and the light theme.
- What was fixed: (1) The threads' headings (such as TODAY) and the name of a code block's language were given `tracking-wider` with `TrackedText`. The left edge of the glyphs of "TODAY" is at x 61.0 of the area (61 for the demo's text range), and the width is 34.0px (34.1px for the demo's range, which includes the last letter spacing of 0.5px). (2) The header of code without a language was made "CODE". Before, it was "code" in lower case. The original code puts `language || 'code'` in an `uppercase` span.
- Remaining differences: the letter spacing of `body`. Inline code's missing padding and corner radius (as before).

### Model Picker

- What was the same: the button (x 426.5 of the area, demo 427.3), the list (380×412, demo 380×412.5), the position of the names (50.5 from the left of the list, demo 50), and the shape in the middle of opening (the common section above). In both the dark and the light theme.
- What was fixed: letter spacing was added to the models' names (`tracking-[-0.01em]`), the groups' names (`tracking-[0.01em]`) and the sheet's title (`tracking-[-0.01em]`). The glyph widths of the names are 44.5px for Claude, 84.0px for Claude Haiku, 69.5px for Gemini Pro and 82.0px for Gemini Flash, 0.6 to 1.3px narrower than the demo's text ranges (45.2, 85.3, 70.1 and 83.0px). A range includes the side bearings outside the first and last characters and the last letter spacing. The demo has no group names, and the sheet shows only in a narrow window, so only the models' names were checked in images.
- Remaining differences: because of the letter spacing of `body`, the button is 1.6px wider (127px, demo 125.4px). `scale` is left out (as before).

### Code Snippet Deck

- What was the same: the card (916×403.5, and 456 with Params open). In both the dark and the light theme.
- What was fixed: "INTERACTIVE VARIABLES:" was given `tracking-wider` (0.55px). The glyphs are at x 66.0 to 219.5 of the area, which matches the demo's text range (x 65 to 222.3) once the left bearing of the first character, the last letter spacing and the right bearing of ":" are taken into account.
- Remaining differences: the letter spacing of `body`.

### FAQ

- What was the same: the placement (672×346.5), the question box (height 240.5), and the shapes when open and in the middle of opening (the common section above). In both the dark and the light theme.
- What was fixed: nothing.
- Remaining differences: the letter spacing of `body`.

### Smart Comparison

- What was the same: the card (916×669), and the shape after pressing Differences only. In both the dark and the light theme.
- What was fixed: letter spacing was added to "FEATURE MATRIX" (`tracking-widest`, 1.1px), the Popular badge (`tracking-wider`), the prices (`tracking-tight`, -0.5px) and the categories' titles (`tracking-wider`). The left edges of the glyphs are within 1px of the demo's text ranges, and the widths are the ranges minus the last letter spacing and the side bearings (FEATURE MATRIX is 105.5px, demo's range 107.8px; $249 is 43.0px, demo's range 46.0px; the prices are in JetBrains Mono, which has wide side bearings).
- Remaining differences: the letter spacing of `body`.

## Suggestions for the shared parts

These were not fixed and are written here for the integrator to decide. The following went into the shared parts and were removed from this list: from the first round, `Spring::from_duration`, Tailwind's Tween, the screen width breakpoints of `tailwind`, and `Clone` for `Icon`; from the second round, making Tab in `TextInput` use `focus::tab`, setting `KeyboardFocus` in `overlay::trap_tab`, limiting the click on a key's release to the element that was pressed, the corners of `focus::outline`, and the cursor API of `TextInput`; and from the fourth round, making the part that draws scrollbars shared, and the lines in AGENTS.md about the corners of `overflow_hidden` and how to multiply `opacity`.

1. **Make a single part that draws SVG paths**: the path data reader of `src/path_icon.rs` reads arcs (`A`), and that of `src/vector.rs` (group motion-effects) does not. Adding arcs to `vector` and putting `PathIcon` on top of it would make them one.
2. **How to capture a time in the middle with `EGPUI_SCRIPT`**: when a second image is captured in one run, it is captured late by the time taken to write the first image's PNG (about 250ms on this Mac). On a build after 5673638, capturing only one image per run gave images of the middle of opening an answer of FAQ that agreed within 2px in both runs. It would be good to write in "Checking" of AGENTS.md that shapes in the middle of motion should be captured one image per run, and that `shot` waits 50ms after drawing before it captures.

## Commits

The first round has one commit per component (`<EasyUI's name> を作る`, "Build" and the name) and one for this report. The second round has one per component or per group of related changes, and one for this report. The third round (using `focus::accepts_click` of the shared parts and the Tab and cursor APIs of `TextInput`) has one per component and one for this report. The fourth round (the visual comparison with the demo) has one per component and one for this report. The fifth round (the comparison after merging the shared parts) has one per component that was fixed and one for this report. Nothing was pushed and no PR was created.
