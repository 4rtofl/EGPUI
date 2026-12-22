<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group cards

The 12 components of group cards were made on the branch `feat/cards`. Each component is one commit. Nothing was pushed, and no PR was made.

After that the branch was moved forward to `feat/easyui-all`, and the tab stops, focus rings and keys of the 12 components were matched to EasyUI. The `motion` that went into the shared parts (`Spring::from_duration` and so on) and `TailwindText` are used, and the group's own copies of the same things (`TextSize`, `mix_srgb`, and the constants for Tailwind's curves and framer-motion's default spring) were removed.

## What was checked

- `cargo fmt --all`, `cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings`, `cargo test --locked --features gpui/runtime_shaders` and `cargo build --example gallery --features gpui/runtime_shaders` pass (run with `CARGO_BUILD_JOBS=4`; in the tests, 228 and 143 pass and 1 is ignored).
- The gallery pages of the 12 components were each run for 5 seconds with `./target/debug/examples/gallery <slug>`, to check that they keep running without crashing and that the log has no panic.
- For the look, the window was captured in the dark theme and the light theme with `EGPUI_SHOT` and `EGPUI_SCRIPT`, and compared with the demos on easyui.site ("Visual comparison with the demo").

## Changes wanted from the integrator

The shared parts were not changed; substitutes were made inside the group. `spring_for` and `TextSize`, which were listed here before, were removed from the group because the integrator made them `Spring::from_duration` and `TailwindText`.

1. `focus::is_focus_visible` keeps remembering the handle that Tab or `focus_from_key` last moved the focus to, and does not forget it when the focus moves with the mouse. If you move to X with Tab, click something else and then click X again, X shows a ring (the same goes for Button). In a browser, `:focus-visible` does not apply to a focus moved by a click. This would be fixed by clearing the remembered handle in the root's `on_mouse_down`, or by a function such as `focus::focus_from_mouse`. Within the group, Calendar, which takes the whole grid of days with one handle, and Bookshelf, which has a handle per book, remember for themselves that they were clicked and remove the ring. Date Picker decides the trigger's ring, when it closes after a day is chosen, by whether the focus at that time is `is_focus_visible`, so if you enter the grid of days with Tab and then choose a day with the mouse, the trigger shows a ring.
2. GPUI calls the `on_click` of the focused element on the key up of Enter and Space. A link in a browser (`<a href>`) opens only with Enter, so within the group, links open on clicks other than those from Space (`KeyboardButton::Space` of `ClickEvent::Keyboard`) (Profile Card, Stacked Cards and Story Cards). If other groups have links too, a function in `focus` that returns whether to take a click as a link would let them all be written in the same form.
3. When the focused element is no longer drawn, GPUI's Tab goes to the window's first tab stop. A browser goes to what comes after the position of the element that disappeared. Within the group, macOS Folder Cards gives the handle of the side that disappeared to an element without a size, so that Tab goes to the same place as in a browser.
4. `src/card_canvas.rs` (`Scene3`, which projects 3D faces and decides which is in front before drawing them; radial gradients; bands of gradients; and functions that draw text on a canvas) is used only within the group (`mod card_canvas;`, not `pub`). If other groups need it too, please move it to a shared place.
5. easyui.site's Preview area (`relative min-h-[360px]`) puts the demo inside `w-full flex items-center justify-center`, so the demo shrinks to the width of its content and is vertically centered in an area at least 360px high. The gallery's pages are laid out from the top and stretched to the full width. Reveal Card, whose shape changes with its width, was wrapped in the same form on its page. If `examples/gallery/main.rs` puts the pages inside the same form, the components do not have to be wrapped one by one.
6. Two things about `EGPUI_SCRIPT`. (a) Some images were captured with the opacity of the whole image lowered (where it should be #1c1c1f it was #070708, which looks whitish when laid over white). Running the same steps again fixed it (once each for Bookshelf, Date Picker, AI Agent Activity, and AI Agent Activity in the light theme). (b) On some pages `click` alone did not press (the books of Bookshelf, and Collapse all of AI Agent Activity). With a `move` first and a wait of at least 300ms, the books of Bookshelf opened, and Collapse all was pressed when the click was also split into `down` and `up`.
7. GPUI draws paths into an intermediate 8-bit texture, so when translucent paths are laid over each other the color is rounded each time, and the hue of faint colors shifts (the light of Spotlight Card leaned toward purple and green). Within the group, a radial gradient is drawn as rings with the inner circle left out, so that each pixel is painted only once (`card_canvas::Radial::paint`). The same shift appears in other groups' lights that are made by laying translucent rings over each other.
8. GPUI's svg (resvg) looks only at the system's fonts, so in text that is turned and drawn with resvg, Geist becomes Helvetica Neue and JetBrains Mono becomes Menlo (the spines of Bookshelf, the photo titles of Photo Box, the stamp of Package Box). A function that passes the fonts in assets to resvg would give the same typefaces.
9. `image` is only in dev-dependencies, so when the group makes a `RenderImage`, `canvas_2d::bmp` turns it into a BMP that GPUI then reads (the corners of the photos in Stacked Cards and Story Cards). If `image` were in dependencies, it could be made without going through BMP.

## Decisions

- The contents of the gallery pages follow `src/components/docs/detail/demos/items/<slug>.demo.tsx` (or `src/components/docs/detail/demos/<slug>.demo.tsx` for those that call another demo inside). This is because the session "EGPUI build policy" sent word to do so (the mention of `previews/items` in `AGENTS.md` is said to be fixed in b4562ac of `feat/easyui-all`).
- Stacked Cards and Story Cards show a dark two-color gradient when an image cannot be loaded (the gallery loads images from the web with `examples/gallery/http.rs`). As images cannot be turned, Photo Box and Bookshelf have no props that take an image, only the pictures and covers that EasyUI draws.
- The card titles of Stacked Cards (`h3`) have the color of the component's class (such as text-white). On easyui.site, the site's `h3` color (text-primary) applies, giving #f2f2f3 in the dark theme and #0a0a0a in the light theme, so on the dark cards in the light theme the title cannot be read.
- The books of Bookshelf were drawn without perspective. EasyUI puts `perspective` on the book's frame, but the book's containing block is a positioned element inside that frame, which has no perspective, so the browser draws the book without perspective (on easyui.site, it was checked that the width of the back of an open cover is 143 × cos 14° = 138.8).
- Dates are written only in en-US. Today's date is the local date taken with `localtime_r` on Unix (macOS and Linux), and the UTC date elsewhere.
- The title of Package Box's packing slip has the color of ink. On easyui.site, the site's `h3` color (almost white) applies, and the title cannot be seen on the white paper. As with the handling of `bg-surface` in `AGENTS.md`, the component's intention was followed.
- As the focus ring, elements with `outline-none` were also given the site-wide outline (2px of `indicator_active`, 2px outside). This is because the rule in `index.css` comes after Tailwind's classes inside `@layer utilities` and wins over `outline-none` (only `focus-visible:outline-none` removes it). In Photo Box on easyui.site, the prints and the cover were reached with Tab, and it was checked that they are drawn this way. On a print, the blue outline lies outside the white `ring-offset` and hides the orange ring; on the cover, the `boxShadow` in its style overrides the ring and only the outline appears.
- Where the element that shows the ring is a picture on a canvas (the books of Bookshelf, the prints of Photo Box), the ring was drawn under the picture and the outline over it, on the canvas. This is the same order as in CSS, which draws box-shadow under the content and outline over it.
- The focus of Photo Box's prints, cover and enlarged layer is held by elements without a size, and the mouse is handled as before by hit testing against the picture. This is because the prints are turned, and GPUI's elements cannot be turned.
- When Enter, Space or Escape is pressed on Photo Box's enlarged layer to put the print back, returning the focus to the print waits until the key up of that key. GPUI sends the click on key up, so if the focus returned at once on key down, the print would open again. EasyUI returns it on the next frame (`requestAnimationFrame`).
- framer-motion's `whileTap` also follows Enter on a focused element, so Profile Card's Follow and Story Cards' arrow buttons shrink while Enter is held too.

## Types by component, and differences from EasyUI

### AI Agent Activity (`ai-agent-activity`)

Types: `AIAgentActivity`, `ActivityStatus`, `ActivityType`, `ActivityValue`, `AgentActivityDetails`, `AgentActivityItemData` and `JsonValue`

- There is no way to compose `AgentActivityHeader`, `AgentActivityTimeline` and `AgentActivityItem` as `children`. The card draws the header and the timeline, as it does when no `children` are passed.
- The `Record<string, any>` input and output are `JsonValue`. They are shown on one line, with line breaks and indentation turned into a single space, as when a page puts `JSON.stringify(value, null, 2)` in a `<div>`.
- The `transition-all` of the mark when the status changes is not drawn; it changes at once.
- `useReducedMotion`, `tracking-tight` and `tabular-nums` are not followed. GPUI has neither that setting nor those text features.
- `accentColor` is only accepted and not drawn. In EasyUI too, it is only put in a CSS variable that nothing reads.
- The sizes are those of `sm:` and up (a window at least 640px wide).

### Bookshelf (`bookshelf`)

Types: `Bookshelf`, `BookItem`, `BookTypeface` and `CloseBook`

- The books are drawn on one canvas over the shelf. Their faces are projected with the same transforms as EasyUI and the slot's `perspective`, and are drawn starting from faces that lie behind the plane of the others. The hovered book and the open book are drawn last, just as `z-index` brings them to the top.
- GPUI cannot turn text. The title on the spine (`writing-mode: vertical-rl`) is stacked vertically with its letters upright, and what does not fit is cut off with 3 dots. The text on a turned cover follows only the position; it stays level and is drawn at a size that fits the narrowed side of the cover. `tracking` is not drawn. `ui-serif` is Georgia.
- There is no `coverImage`. GPUI cannot turn an image. The covers are the text covers that EasyUI makes.
- A dimmed book is drawn at 38% face by face, not at 38% as a single layer.
- The `blur(4px)` of the details area as it comes in and goes out is not drawn. The buttons' `active:scale-[0.97]` makes the text 0.97 times as large.
- When the open book is brought to the middle of the shelf, it is brought there at once, without smooth movement.
- There is no `ariaLabel`, `className` or `prefers-reduced-motion`.

### Calendar (`calendar`)

Types: `Calendar`, `CalendarDate`, `CalendarMode`, `CalendarOptions`, `DateRange` and `WeekStart`

- A date is a `CalendarDate` (year, month and day), not a JavaScript `Date`. Today's date is as described in "Decisions" above.
- There is no `locale`. The names of months and weekdays are in English (en-US), the same as on the gallery page.
- The `layoutId` pill of the selected day moves between the days of the same month. It does not follow a selection across months.
- The grid of days is one tab stop, as with EasyUI's roving `tabIndex`. However, the focus is held by one handle for the whole grid, not by the element of each day, and stays there while the keys move from day to day. The ring is drawn on the focused day.
- Enter and Space both choose the day on key down (on a browser's `<button>`, Space chooses on key up).
- `tabular-nums` is not followed.

### Date Picker (`date-picker`)

Types: `DatePicker`, `DateRangePicker`, `DatePickerAlign` and `DatePickerSide`

- The popover comes in and goes out by changing only its opacity, without `scale` (from 0.96 to 1 when appearing, to 0.97 when disappearing). GPUI cannot scale the elements of the Calendar as a whole. The popover is drawn above everything else in the window, as with `z-50`.
- Dates are shown in the en-US format (`Dec 13, 2026`) regardless of the locale.
- `className` is the component's `Styled` methods. They apply to the component's root, after the component's own style.

### macOS Folder Cards (`mac-os-folder-cards`)

Types: `MacOSFolderCards` and `MacOSFolderCardItem`

- The folder (its body, the tab, the 3 cards peeking out of the pocket and the front flap) is a picture on a canvas. The cards are turned by `rotate` and sized by `scale`. Text cannot be turned, so it is drawn level at the turned position. The flap's `rotateX` is projected with the body's `perspective` of 700px. The folder's `scale` (hover, `whileTap`, and coming in and going out) scales the picture from its center.
- The small shadows of the peeking cards (`shadow-sm` and `shadow-md`) are drawn without being turned.
- The open grid comes in and goes out by changing its opacity and position as in EasyUI, without `scale` (from 0.98).

### Package Box (`package-box`)

Types: `PackageBox`, `PackageBoxColors`, `PackageSlip` and `PackageSlipItem`

- The box is CSS 3D in EasyUI. It was made into polygons on a canvas, which are projected with the same transforms and `perspective` and drawn starting from faces that lie behind the plane of the others. Faces that cross each other's planes are not split as a browser does, but drawn from the farthest.
- The roughness of the cardboard (SVG's `feTurbulence`) is not drawn. The `inset` shadows are gradients along the edges of the faces.
- The packing slip is drawn on the canvas. GPUI cannot turn text, so while the paper is turned its lines of text are drawn as bars on the face of the paper, and the text itself appears as the paper comes to face the front. Each piece of text is one line, cut short with "…" if it does not fit. `tracking` and `tabular-nums` are not drawn, and the text of the stamp stays level inside its turned ring.
- `ui-serif` is Georgia (macOS's New York cannot be specified by name). The color of the title is as described in "Decisions" above.
- The stamp's `mix-blend-mode: multiply` became the stamp's color multiplied by the paper's color.
- `PackageBox::child` takes the place of the packing slip, as `children` does. However, it is shown when the paper faces the front, in a box of the size the paper is drawn at, without being shrunk. While the paper is turned, it is blank. `label` and `symbols` can only be hidden, not replaced with something else. There is no `className`, `paperClassName` or `prefers-reduced-motion`.
- The `active:scale-[0.97]` of the button below makes the text 0.97 times as large.

### Photo Box (`photo-box`)

Types: `PhotoBox`, `PhotoPrint` and `PhotoArt`

- The prints are drawn on a canvas, and turned and scaled as EasyUI's transform does. The titles of the prints cannot be turned, so they are drawn level at the turned position. The shadow of a print is made close to a blur by laying faint copies of the print's shape over each other.
- The picture on a print is one of EasyUI's 3 pictures (`PhotoArt`). There are no `src` images and no other `art`. GPUI cannot turn an image.
- The `filter: blur(2px)` behind an open print and the cover's `backdrop-filter` are not drawn. The band of frosted glass on the cover is drawn without the blur, in the shape of its gradient and mask.
- The `inset` shadow is a 1px light line along the top edge. The inner shadow of the latch is not drawn.
- Text in `"Hiragino Sans","Noto Sans JP",…` is in Hiragino Sans. `tracking` is not drawn.
- The cursor is a pointing hand over the prints and over the open print (in place of `zoom-in` and `zoom-out`).
- Touch is not handled. GPUI has no touch events.

### Profile Card (`profile-card`)

Type: `ProfileCard`

- The cover picture (radial gradients layered in the shapes of rounded bands and ellipses, 2 of which are turned) is a picture of the same shapes on a canvas. The gradients are drawn as rings of color. The "lower darkness" layer is drawn opaque, not at 90% (its colors are within a few levels of black).
- The Follow button's `whileTap` and `hover:scale-[1.025]` make the drawn background and text larger and smaller from the center. `hover:brightness-[1.02]` makes the color 2% lighter.
- The X logo, the verified badge, the link's mark and the avatar's mark are drawn on a canvas from their SVG paths. The round ends of the lines are drawn as circles.
- `letter-spacing` (`tracking-*`) is not drawn.
- The sizes are those of `sm:` and up.

### Reveal Card (`reveal-card`)

Type: `RevealCard`

- GPUI cannot turn elements in 3D, so the card's background, border and light are a canvas picture of the card turned by `rotateX` and `rotateY` and projected with a `perspective` of 1000px. The content stays flat.
- The `radial-gradient` of the light is drawn as rings of color on the turned card.
- `className` is the component's `Styled` methods. The background and border colors passed there become the colors of the turned card.

### Spotlight Card (`spotlight-card`)

Type: `SpotlightCard`

- The 2 `radial-gradient` layers that follow the pointer are drawn on a canvas as rings of color and clipped to the card's rounded corners. GPUI has no radial gradients.
- `className` is the component's `Styled` methods. They apply to the card's root, after the component's own style.

### Stacked Cards (`stacked-cards`)

Types: `StackedCards` and `StackedCard`

- `position: sticky` is done by the column itself. When drawing, it moves each card down so that it stays at `4.5rem + 16px × index` from the top edge of the scrolling area (or of the window if there is none), and never below the end of the column. This is the same as a sticky box staying inside its containing block.
- The cards' `scale` (`useScroll` and `useTransform`, from the center of the top edge) draws the card at that size. The width, text, spacing and corners are shrunk, and the card is placed in the middle of the position of the full-size card. The scroll progress it follows is that of the previous frame.
- An image that cannot be loaded becomes a dark two-color gradient (as described in "Decisions" above). The image's `hover:scale-105` is not drawn. GPUI can only clip to rectangles, so the enlarged image would show outside the card's rounded corners.
- `tracking-tight` is not drawn. The breakpoints (`sm`, `md` and `lg`) follow the width of the window. This is the same as CSS following the width of the viewport.

### Story Cards (`story-card`)

Types: `StoryCards` and `StoryCard`

- An image that cannot be loaded becomes a dark two-color gradient.
- The preview images' `group-hover:scale-105` is not drawn. The `scale` of the cards' `whileHover` enlarges the drawn box from its center and does not change the size of the text.
- The link's `backdrop-blur-md` is not drawn. GPUI has no backdrop filter.
- The arrow keys move the stories from anywhere in the window, like EasyUI's listener on `window`. However, they do not if an element took the key and stopped it (a text input or a Calendar).
- Touch swipes are not handled. GPUI has no touch events.
- `useReducedMotion` and `tracking-tight` are not followed.

## Visual comparison with the demo

The 12 components were compared side by side with the demos on easyui.site. For the gallery, the pixels of images captured with `EGPUI_SHOT` and `EGPUI_SCRIPT` were measured; for the demos, the sizes and colors of the elements were measured in Chrome with `getComputedStyle` and `getBoundingClientRect`. "Reduce motion" is on on this Mac, so demos that use `useReducedMotion` were compared in a tab where it was turned off.

There are 2 remaining differences common to all the components. The text on easyui.site has negative letter spacing (about -0.15px at 12px), and GPUI's text cannot be given letter spacing, so strings in the gallery are slightly longer (Reveal Card's frame is 355px, against 346.8px). Also, the gallery's pages lay the demo out from the top, so its vertical position differs from the demo's, which is vertically centered in its area (item 5 of "Changes wanted from the integrator").

### AI Agent Activity

- Same: sizes, colors and text (dark theme and light theme), the ring of Running, and the state after pressing Collapse all (everything closed, Generate output is Active).
- Fixed: the shadow was given the same blur as in CSS, the `ring-2` of the circle of a running item was made an outline that does not paint under the background, and the focus ring of boxes with a border is now drawn from outside the border.

### Bookshelf

- Same: the size of the closed books, the hover state (the positions of the spine and the cover), the open state (page 137 × 193, width of the back of the cover 139, position), and the text of the description below.
- Fixed: the title on the spine was made a one-line picture turned by resvg. The books' shadows were given the same blur as in CSS. The order of the stripe colors on the back of the cover was made the same as in CSS (16% from 0 to 3px, 9% from 3 to 6px). The author's name on the cover and on the title page now wraps with letter spacing (0.2em and 0.22em), and on the title page the position of the title is decided by the number of lines of the author's name. The books were drawn without perspective ("Decisions").
- Remaining differences: the `blur(4px)` of the description is not drawn (GPUI has no filter). Sans and Mono spine titles are in the system's fonts (resvg). The text on a tilted cover is drawn level, not tilted, and letter spacing other than that of the author's name is not drawn.

### Calendar

- Same: sizes and colors (dark theme and light theme), the white background of the selected day, and the hover background (gallery #252525, demo #262626). The border in the light theme (black 6%) is almost the same color as the page's background in both, and cannot be seen.
- Fixed: the shadow of the frame on the page was given the same blur as in CSS.
- Remaining differences: the demo uses the ja format ("2026年12月", "日 月 火"), and the gallery uses en-US.

### Date Picker

- Same: the trigger 288 × 40, its border #525252 when open, and the popover 278 × 314 (8px below the trigger, background #0a0a0a, border #262626, corner radius 19.6). The motion of the opacity (in the demo, 0.34 at 52ms, 0.73 at 102ms, 0.97 at 202ms) is the same as the values calculated from the gallery's spring (520, 38, 0.7), except for about 8ms at the start.
- Fixed: the popover's shadow was given the same blur as in CSS, and the trigger's focus ring is now drawn from outside the border.
- Remaining differences: the popover's `scale` (0.96 to 1) is not drawn (GPUI cannot scale the grid of days). The date format is the same as for Calendar.

### macOS Folder Cards

- Same: the folder 192 × 143.5 and its shadow, the height to which the cards come out on hover and the tilt of the front flap (within 3px), the open cards (377 × 125.5, gap 14px, background #1c1c1f, border #29292c, corner radius 25.2), and the light theme.
- Fixed: the shadow was given the same blur as in CSS, and Close's focus ring is now drawn from outside the border.

### Package Box

- Same: the closed box and the shadow on the ground, the size and position of the open packing slip, and the text sizes.
- Fixed: the box's shadow was given the same blur as in CSS. PACKING SLIP and TOTAL are now drawn with letter spacing of 0.18em, and the word on the stamp with letter spacing of 0.16em and a tilt of -10°.
- Remaining differences: the demo's title (Thank you, Ana.) turns white with the site's `h3` color and cannot be seen, but the gallery's has the color of ink ("Decisions"). The word on the stamp is in the system's font (resvg). The pattern of the cardboard's surface (`feTurbulence`) is not drawn.

### Photo Box

- Same: the positions in the closed state and the open state, and the light theme.
- Fixed: the color stops of the cover are painted without seams, the shadow is layered with the same strength as a Gaussian blur, the titles of the prints are tilted together with the prints, and the letters on the box (`tracking-[0.24em]`) are spaced apart.
- Remaining differences: the cover's `backdrop-filter` and the `blur(2px)` behind an open print are not drawn (GPUI has neither). The letter spacing of the cover's title (0.02em) is not drawn.

### Profile Card

- Same: the card 448 × 540, corner radius 30, the layers of bands, and the light theme.
- Fixed: the shadow was given the same blur as in CSS. Missing color stops in the layers of the bands' round ends were fixed.
- Remaining differences: the dark layer at the bottom is drawn opaque, so the lower blue edge that shows through its 90% opacity in the demo does not appear. Letter spacing is not drawn. The hover and pressed states of Follow, the avatar and the link were made with the original values (1.025 times, 0.97 times, -3px and 75%) and were not compared in images.

### Reveal Card

- Same: the card's height 159, the colors (dark theme and light theme), and the tilt and the light with the mouse at 80% and 30% of the frame.
- Fixed: on the page, the frame was shrunk to the width of its content (the same form as the demo's Preview).
- Remaining differences: the width is larger by the letter spacing, at 355px.

### Spotlight Card

- Same: sizes and colors (dark theme and light theme), and the size and position of the light.
- Fixed: the light, which leaned toward purple and green, was made the same gray as in the demo (item 7 of "Changes wanted from the integrator").

### Stacked Cards

- Same: the layout and line breaks at the same width as the demo (678px), the colors (in the dark theme background #09090b and border #27272a, in the light theme #ffffff and #e4e4e7, body text #d4d4d8 and #52525c), corner radius 28, and shadow 0 20px 50px black 50%.
- Fixed: the shadow was given the same blur as in CSS. The right corners of the photo, which came out square, were rounded with the card's corners.
- Remaining differences: the color of the title is the color of the component's class ("Decisions"). As the body text has no letter spacing (`tracking-tight` and the demo's letter spacing), the line breaks are in slightly different places. The width of the gallery page is the `max-w-5xl` (1024px) of the demo's code, wider than easyui.site's area (678px). The motion of the cards stacking as the page scrolls was not compared.

### Story Cards

- Same: the ratio of the cards' widths (68%, 12%, 8% and 6%), the sizes of the title and the body text, the colors, and the light theme.
- Fixed: the shadow was given the same blur as in CSS, the buttons' focus ring was made an outline, and the focus ring is now drawn from outside the border. The corners of the photos, which came out square, were rounded with the card's corners. While the width of a card is moving too, only the squares at the corners are cut out and drawn.
- Remaining differences: a card becomes 1.02 times as large on hover, but the photo's `group-hover:scale-105` is not drawn (because the enlarged photo would show outside the card's round corners). The link's `backdrop-blur-md` is not drawn.

## Comparison after merging the shared parts

With a build that includes 63deb53 of `feat/easyui-all` (`text::TrackedText` for letter spacing, `truncate::TruncatedText` that cuts short with "…", `layout`, `focus::keyed_focus`, `canvas_2d::Radial`, the same placement as the Preview area, and so on), the 12 components were captured in the dark theme and the light theme and compared with easyui.site's demos again. The motion of the demos was measured, as before, in a tab with `prefers-reduced-motion` turned off.

- All 12 pages were operated with `EGPUI_SCRIPT` by sending Tab, Enter, Space, Escape, Shift-Tab and clicks on the component; none crashed, and the log had no panic.
- What the merge changed (the focus handles, the measuring functions, the shadows, `inset_0`, the light and the ground shadow of Package Box, the motion of the background of Calendar's selected day, and the text cut short with "…" in Date Picker and Story Cards) looked the same as in the earlier comparison.
- Letter spacing (`TrackedText`) and `tw_tabular_nums()`, which gives digits the same width, can now be drawn and were added. After that, 0d02144 of `feat/easyui-all` gave `TrackedText` a form that wraps (`wrap()`) and a form that cuts short with "…" (`truncate()`), so letter spacing was also added to text that wraps and text that is cut short with "…".
- In the gallery it takes about 100ms from a press until the state is captured. States in the middle of a motion were compared using states later than 100ms after the press.

### AI Agent Activity

- Same: the layout and colors in the dark theme and the light theme, and the state after pressing Collapse all.
- Fixed: `tabular-nums` was added to the times (such as `42ms`). The titles' `tracking-tight` was drawn with `TrackedText::truncate()`. "Activity" is 47.0px in the gallery and 47.13px in the demo, and "Analyze request" is 97.0px and 97.22px.

### Bookshelf

- Same: the shelf, the hover state and the open state. The width of the open book's title (24px) is 188.5px in the gallery, measured as the extent of the letters, and 188.23px in the demo.
- Fixed: the cover's title is drawn wrapping with `tracking-[-0.02em]`, the open book's title is drawn wrapping with `tracking-[-0.025em]`, and `tabular-nums` was added to the rating's number.
- Remaining differences: the title on a cover tilted by hover is shrunk to fit the drawn width of the cover, so its width cannot be compared with the demo's (the 2 lines are 0.816 and 0.810 times the demo's, shrunk by the same ratio).

### Calendar

- Same: the layout and colors, and the motion of the background of the selected day. The demo's background has moved by 0.302 at 54ms after the press, 0.681 at 105ms and 0.864 at 155ms. The first state that could be captured in the gallery is at 86%, the same position as the demo's state at 155ms.
- Fixed: `tabular-nums` was added to the day numbers.
- Remaining differences: the date format (ja in the demo, en-US in the gallery) is the same as before.

### Date Picker

- Same: the open state, and the trigger's text after a day is chosen (`Dec 24, 2026`).
- Remaining differences: the same as before (the popover's `scale` is not drawn, and the date format).

### macOS Folder Cards

- Same: the closed state, the layout of the open cards, and the light theme.

### Package Box

- Same: the closed box, the shadow on the ground (now drawn with `Radial`, it is a gray with the same spread as the demo's), and the layout of the open packing slip.
- Fixed: `tracking-[-0.02em]` was added to the title and the total of the packing slip. The title is 195.0px in the gallery and 195.54px in the demo, and the total is 68.0px and 69.72px.
- Remaining differences: the packing slip's `tabular-nums` is not drawn. The slip's text is drawn on a canvas, and the group's `card_canvas::Text` has no font features for its text (there are 19 places that make a Text, and the effect is 1 to 2px in the width of the numbers, so it was not added this time).

### Photo Box

- Same: the closed state and the light theme.
- Fixed: `tracking-[0.02em]` was added to the cover's title, which is drawn wrapping (from 84.5px to 86.0px).

### Profile Card

- Same: the picture of the bands (the same shape as the demo) and the size of the card.
- Fixed: `tracking-*` was added to the name, the handle, Follow, the numbers, the link and the bio. From the left of the name to the badge went from 83.0px to 75.5px (demo 73.3px), from 200K to 72 became 126.0px (demo 126.7px), and the bio went from 174.0px to 164.5px (demo 166.50px).

### Reveal Card

- Same: the size and colors of the card. The integrator gave the gallery's pages the same placement as the Preview area, so the wrapping added earlier on the page has been removed.

### Spotlight Card

- Same: the color of the light. The color under the pointer is #434e54, the same as the value of the original code's white 18% and sky blue 8% laid over #1c1c1f (#444e55).

### Stacked Cards

- Same: the layout, the colors, the corners of the photo, and the light theme.
- Fixed: the `tracking-tight` of the titles and headings is drawn, with wrapping. With the page temporarily made 678px wide like the demo, the title wraps into the same 3 lines as the demo, "Annual / letter / 2025", and the lines are 156.5px, 121.5px and 119.5px in the gallery, and 156.45px, 124.92px and 123.38px in the demo (the demo's are widths that include the space on the left and right of the letters).

### Story Cards

- Same: the state after moving to the next story (the same photo, title and layout) and the states on the way (the order in which the leaving card narrows and the entering card widens).
- Fixed: the heading's `tracking-tight` was drawn with `TrackedText::truncate()`, and the `tracking-tight` of the cards' titles with `wrap()`. The heading is 248.0px in the gallery and 249.93px in the demo, and a card's title is 307.0px and 310.36px.
- Remaining differences: the `line-clamp-2` of the cards' titles only hides the 3rd line and beyond, and does not put "…" where the text is cut.

### Requested from the integrator

Text with letter spacing that is cut short with "…" and text with letter spacing that wraps were requested, and went in as `TrackedText::truncate()` and `wrap()` (136ce8f, fixed in 0d02144). The `truncate()` of 136ce8f added "…" even when there was room, in a box of the width of its content ("Activity" in AI Agent Activity was cut about 4px narrower and became "Activi…"). It was checked that it is no longer cut in 0d02144.
