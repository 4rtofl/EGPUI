<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group motion-effects

EasyUI's 12 components were moved to GPUI 0.2.2 on the branch `feat/motion-effects`. Each component has its own commit. Nothing was pushed and no PR was made.

## What was checked

At the last commit, these four passed.

```sh
cargo fmt --all
cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings
cargo test --locked --features gpui/runtime_shaders
cargo build --example gallery --features gpui/runtime_shaders
```

The gallery pages of the 12 components were each run for 5 seconds with `./target/debug/examples/gallery <slug>`. All of them kept running without crashing, and there was no panic in the log. For Wave Transition, the page was temporarily made to switch every 1.2 seconds, to check that it does not crash while the wave is running either (it was put back afterwards). The screen cannot be captured, so the look was not checked.

After the second round of work (keyboard and focus), the same four commands and the 5-second runs of the 12 pages passed again. The key behavior was checked by temporarily adding code to the gallery pages that sends keys with `Window::dispatch_keystroke` and recording where the focus went and the values; that code was then removed.

- Text Scramble Decoder: when the replay button starts the decoding, the focus moves to the row, and Tab goes on from there
- Meteors and Scroll Velocity Text: the range moves with →, ←, Home, End and Page Up, by one step, to the ends and by a tenth of its width. The scroll box scrolls with Page Down, ↓, End, Home, Space and Shift+Space
- Wave Transition: when a screen becomes inert, the focus inside it moves to the box. When Tab enters an inert screen, it goes on to the element after it

`dispatch_keystroke` sends only the key down and does not change `Window::modifiers`, so pressing with Enter and Space (GPUI calls the click on key up) and passing over an inert screen backwards with Shift+Tab were checked only by reading GPUI's source. The screen cannot be captured, so the look of the rings was not checked.

After the third round of work (the visual comparison with the demo), the same four commands passed again, and the pages of the changed components and the page of another group's Money Card, which uses `vector::fill_radial`, were run for 5 seconds each. None crashed, and there was no panic in the log. The look was checked on the window images written out with `EGPUI_SHOT` ("Visual comparison with the demo").

As the integration session asked, the content of the gallery follows `src/components/docs/detail/demos/items/<slug>.demo.tsx` (for Thinking Orb, `docs/detail/demos/thinking-orb.demo.tsx`; for Meteors, Glitch Text and Scroll Velocity Text, `docs/sections/NewComponentsShowcase.tsx`, which is read from there). For the demo's `sm:` sizes, the values on the `sm:` side were taken, because the gallery is wide.

## Components

### Butterfly (`butterfly`)

- Types made: `Butterfly`, `ButterflyVariant`, `AsciiSide` and `ButterflyBehavior` (`src/butterfly/mod.rs`; the ASCII wings are in `src/butterfly/ascii.rs`)
- Differences from EasyUI
  - The SVG and the `<pre>` are drawn on `canvas`. A line with a `linearGradient` of 3 colors is cut where the colors meet and drawn with gradients of 2 colors each
  - The line widths of `vector-effect: non-scaling-stroke` are drawn as px on the window, unscaled. The line ends (`strokeLinecap="round"`) are not round
  - The ASCII characters are placed by rotating their positions by -35° and the sway; the characters themselves are not rotated (GPUI cannot rotate characters)
  - The gradient of the ASCII's `background-clip: text` is one color for each character, the color at the character's center
  - The motion does not stop off screen or in a background tab (`IntersectionObserver`, `visibilitychange`), nor under `prefers-reduced-motion`
  - `aria_label` is for screen readers, and GPUI has no support for them, so it is not used
- Copied as on easyui.site (these look like bugs in EasyUI, but were left as they are, following the rule that the look of easyui.site is the reference)
  - Once the motion starts, the left line wing is flipped twice, by the outer `scale(-1 1)` and the inner `scale(-s …)`, and is drawn on the right. On easyui.site too, the wings are drawn only on the right, and the line wing and the ASCII wing overlap (the transform values and the look were checked in Chrome)
  - The antennae turn around (196, 156), because the CSS `transform-origin: 98px 78px` is added to the `rotate(a 98 78)` of the `transform` attribute (the right one turns around (204, 156)). This was checked on easyui.site by making an element with the same two and measuring its position
- gallery: the demo's `sm:grid-cols-2` is always 2 columns

### Circular Orbit (`circular-orbit`)

- Types made: `CircularOrbit` and `OrbitItem` (`src/circular_orbit.rs`)
- Differences from EasyUI
  - `scale` is replaced by multiplying the tile's width, height, corner radius and shadow
  - The tiles' `rotate` (±4°) and the `filter: blur` of the far tiles are missing (GPUI cannot rotate or blur divs and images)
  - The heading's `tracking-[-0.065em]` is replaced by `text::TrackedText`, which draws each character shifted a further 0.065em to the left
  - The heading's size (`text-5xl sm:text-7xl md:text-8xl`) is chosen by the width of the window instead of the width of the screen
  - `className`, `containerClassName` and `titleClassName` are not offered
  - The images are loaded with GPUI's `img`. They cannot be loaded unless the app supplies an http client, and then only the tile's background color shows (the gallery supplies the client of `examples/gallery/http.rs`, so the images show)
  - The motion does not stop under `prefers-reduced-motion`

### Cursor Follower (`cursor-follower`)

- Type made: `CursorFollower` (`src/cursor_follower.rs`)
- Differences from EasyUI
  - `position: fixed` is replaced by `anchored` inside `deferred`. `anchored` moves a position that would stick out of the window back inside it, so at the window's edge the follower stops at the edge instead of sticking out by half as the original does
  - The enlargement while moving (`scale: 1.15`) is replaced by changing the size of the ring and the size of the default dot inside it. Text and icons in `children` do not grow
  - It is hidden when the pointer leaves the window (`mouseleave`) and when the window stops being the active one (`blur`), and shown again when the pointer next moves. In GPUI on macOS, the pointer leaving the window is known only while the window is active
  - The spring is not skipped under `prefers-reduced-motion`

### Evil Eye (`evil-eye`)

- Type made: `EvilEye` (`src/evil_eye.rs`)
- Differences from EasyUI
  - The SVG is drawn on `canvas`. A `linearGradient` of 3 or more colors is painted as separate bands, one for each pair of neighboring colors, and a `radialGradient` is painted as stacked rings of one color each
  - The round ends of the cord's dots (`strokeDasharray="3 3"` with `strokeLinecap="round"`) are replaced by a dash pattern lengthened by the roundness of the ends (4.6 and 1.4)
  - The centers the layers turn around are the values measured on easyui.site. framer-motion sets `50% 50%` and `transform-box: fill-box` in place of the `transformOrigin` written in the code, so each layer turns around the center of its own bounding box (the cord (179.97, 46), the cap (180, 169), the disc (180, 280))
  - `caption` is off-screen text for screen readers, and GPUI has no support for them, so it is not used
  - The motion does not stop under `prefers-reduced-motion`

### Glitch Text (`glitch-text`)

- Types made: `GlitchText`, `GlitchVariant`, `GlitchTrigger` and `GlitchIntensity` (`src/glitch_text.rs`)
- Differences from EasyUI
  - The text is drawn on `canvas` one character at a time. Its size is set by an element with the same text made transparent
  - `skewX` is replaced by cutting the text into 10 horizontal bands and shifting each band sideways
  - `scaleX` is replaced by widening and narrowing the spacing of the characters from the center, without changing their size
  - `clip-path` (the bands of slice) is replaced by the bands of `with_content_mask`
  - `filter: blur` and `text-shadow` are replaced by laying faint copies of the same text over each other, each shifted a little
  - There is no `mix-blend-mode` (`screen`, `difference`). The color layers are laid over each other normally
  - The `"inherit"` in pulse's `color` interpolates to and from the text's own color
  - `tracking-*` is replaced by setting the size with `text::TrackedText` and drawing each character shifted by a further `tracking`. A `tracking-*` in `className` is passed with `GlitchText::tracking`. The `tracking-wider` of scramble is 0.05em regardless of it
  - `as` (the name of the HTML element) is not offered
  - The motion does not stop under `prefers-reduced-motion`
- gallery
  - The demo's text input is a `TextInput`, and the text typed into it is passed to Glitch Text (`EASYUI KINETIC MOTION` when empty). While it has the focus, it shows the 2px ring of `focus-visible:ring-2 focus-visible:ring-[var(--indicator-active)]` (it was checked on easyui.site that this comes after `focus:ring-1 focus:ring-white` and wins)
  - `tracking-widest` is set with `GlitchText::tracking(0.1)`. There is no `break-all`

### Meteors (`meteors`)

- Type made: `Meteors` (`src/meteors.rs`)
- Differences from EasyUI
  - The CSS `@keyframes` (`rotate(angle) translateX(-600px)`) are replaced by drawing the meteors' heads and tails at the rotated positions on `canvas` each frame
  - The meteors are not removed under `prefers-reduced-motion` (GPUI cannot read this setting)
- gallery: the demo's `input type="range"` for the count (10 to 40) copies the range of Chrome's dark theme, measured on easyui.site ("Keyboard and focus" below). Clicking the text of the `<label>` does not move the focus to the range

### Morphing Blob (`morphing-blob`)

- Type made: `MorphingBlob` (`src/morphing_blob.rs`)
- Differences from EasyUI
  - `filter: blur(10px)` is replaced by laying 12 shapes over each other, the outline grown outward and inward, at opacities that make the edge look blurred
  - The `linearGradient` of 2 colors (`0% 0%` to `100% 100%`) is replaced by GPUI's `linear_gradient` at 135°
  - The motion does not stop under `prefers-reduced-motion`

### Nimbu Mirchi (`nimbu-mirchi`)

- Type made: `NimbuMirchi` (`src/nimbu_mirchi.rs`)
- Differences from EasyUI
  - The SVG is drawn on `canvas`. A `linearGradient` of 3 or more colors is painted as separate bands, one for each pair of neighboring colors, and a `radialGradient` is painted as stacked rings of one color each
  - For the same reason as in Evil Eye, the centers the layers turn around are the centers of each layer's bounding box measured on easyui.site (the chillies (173.54, 147.83), the lemon (184, 345), the strings below (171, 483))
  - `caption` is off-screen text for screen readers, and GPUI has no support for them, so it is not used
  - The motion does not stop under `prefers-reduced-motion`

### Scroll Velocity Text (`scrollvelocitytext`)

- Type made: `ScrollVelocityText` (`src/scrollvelocitytext.rs`)
- Differences from EasyUI
  - `letter-spacing` is replaced by `text::TrackedText`. As in the original, the box widens by the letter spacing, and the text wraps after a space when it exceeds the parent's width. To shrink below the width of one line and wrap inside a flex row, it needs `min_w_0`, as GPUI's text does
  - `transform: scale3d` is replaced by drawing the same text, with its font size multiplied by `scale`, in the box enlarged around `transformOrigin`. The box that is laid out is the one before the enlargement, so, as with the original `transform`, the layout around it does not move
  - The scrolling is read from the element passed with `scroll_handle` instead of `scrollContainerRef`. When none is passed, the amount the wheel is turned anywhere in the window is read instead of the window's `scroll`
  - `transformOrigin` is taken as fractions of the width and height (0 to 1) instead of a CSS string
  - `as` (the name of the HTML element) is not offered, and the motion does not stop under `prefers-reduced-motion`
- gallery
  - The `input type="range"` of Intensity (0.5 to 2.5 in steps of 0.1) is the same range as in Meteors
  - The scroll box is a Tab stop and scrolls with the keys, as in Chrome ("Keyboard and focus" below)
  - The `sticky` of the description tag at the top does not exist in GPUI, so the tag moves with the scrolling
  - `scrollBy({ behavior: 'smooth' })` is replaced by moving `ScrollHandle::set_offset` with the motion of Chrome measured on easyui.site (the square root of the scrolled px × 25ms, `cubic-bezier(0.4, 0, 0, 1)`)

### Text Scramble Decoder (`text-scramble-decoder`)

- Types made: `TextScrambleDecoder` and `ScrambleTrigger` (`src/text_scramble_decoder.rs`)
- Differences from EasyUI
  - The glow of the text while decoding (`drop-shadow-[0_0_8px_rgba(52,211,153,0.35)]`) is missing (GPUI cannot put a shadow on text)
  - `tracking-tight` is replaced by `text::TrackedText`, which draws each character 0.025em closer
  - As in the browser, the replay button loses the focus when the decoding starts and the button becomes disabled. The focus moves to the row of the text and the button (not a Tab stop) instead of the page (GPUI sends keys only to elements that are drawn, so the row takes them and passes them on to the window)
  - The decoding is not skipped under `prefers-reduced-motion`

### Thinking Orb (`thinking-orb`)

- Types made: `ThinkingOrb` and `ThinkingOrbState` (`src/thinking_orb.rs`)
- Differences from EasyUI
  - The 2D of `<canvas>` is replaced by `gpui::canvas`. The particles are round quads, `shadowBlur` is a round `BoxShadow`, and `createRadialGradient` is drawn as stacked rings of one color each
  - The `shadowBlur` of the glow at the center (a blurred shadow in the shape of the glow's circle) is replaced by a round shadow about the size of the middle of the glow
  - When `dark` is not passed, `Theme::is_dark` decides, instead of the `dark` of `document.documentElement`
  - The motion does not stop off screen (`IntersectionObserver`), nor under `prefers-reduced-motion`

### Wave Transition (`wave-transition`)

- Types made: `WaveTransition`, `WaveType`, `WavePalette` and `WaveSource` (`src/wave_transition.rs`)
- Differences from EasyUI
  - There is no `clip-path: ellipse()`. The next screen is clipped to a rectangle instead of an ellipse. The rectangle's corners are placed at first on the outer edge of the ring of the color wave, and move closer to the ellipse's bounding rectangle toward the end
  - The `scale` of the two screens (the original screen shrinks, and the next screen comes back from 1.06 times) is missing
  - The color wave's `filter: blur(7px)` is missing. `saturate(1.35)` is applied to the colors. `conic-gradient` and `mask-image` are replaced by painting small quadrilaterals, divided by angle and radius, one by one
  - The glow of the edge (an `inset` `box-shadow`) is replaced by stacked rounded borders that get fainter inward
  - `source` (a React ref) is taken as a `WaveSource`. `WaveSource::marker` is placed in the element the wave comes out of
  - The two screens overlap in a CSS grid. Here, the original screen sets the size, and the next screen is laid over it at the same size
  - Only the focus and pointer parts of `inert` are copied. Tab does not stop inside an inert screen, and the focus that was inside a screen that became inert moves to Wave Transition's box instead of the page (GPUI sends keys only to elements that are drawn, so the box takes them and passes them on to the window). While the next screen is showing, the pointer does not reach the original screen. While going back, the next screen takes the pointer even though it is inert, and the pointer does not reach the original screen under it
  - `aria-hidden` is for screen readers, and GPUI has no support for them, so it is not used
  - The motion is not shortened under `prefers-reduced-motion`
- gallery: the `shadow-inner` (the shadow inside) of the recipient's circle is missing, because GPUI's shadows have no `inset`

## Keyboard and focus

In the original source of the 12 components, the only element that the browser gives the focus to is the replay button of Text Scramble Decoder. The elements of the other components are `role="img"`, `role="region"`, a `span` with `onClick` and the like, and are not Tab stops. Wave Transition puts `inert` on its two screens.

- The replay button of Text Scramble Decoder (with `trigger="manual"`): it is a tab stop only while it is not disabled, and Enter and Space start the decoding again. Only when the focus came by Tab, it shows the ring of `.focus-ring:focus-visible`, 1px of `accent_ring`, 1px outside (`.focus-ring` wins over the global rule in `index.css`). Because of `transition-all`, the ring moves there over 150ms from what the `outline: none` of `.focus-ring` leaves: 3px thick, in the text color, 0px outside. `active:scale-[0.95]` and the `transition-all` (150ms) of the hover colors were added too
- Wave Transition: as in its "Differences from EasyUI" above

The `<button>`s of the gallery's demos were made tab stops too (Glitch Text, Meteors, Scroll Velocity Text, Thinking Orb and Wave Transition). Their order is the order of the demo's DOM.

- The ring of the buttons is the `:where(button):focus-visible` of `index.css` (2px of `indicator_active`, 2px outside), because the demo has no focus class. The `focus-visible:outline-[#3B82F6]` of Confirm in Wave Transition is the same color. The demo's buttons have `transition-colors` or `transition-all`, so the color of the ring changes over 150ms from `outline-ring/50` (it was checked on easyui.site that the color just after the ring appears is `accent_ring` at half strength, and that it later becomes `#3b82f6`)
- The range (Meteors and Scroll Velocity Text): as measured on easyui.site, an 8px high track in the middle of a 16px high box (an edge of 1px `#858585`, white up to the center of the thumb, `#3b3b3b` beyond it) and a round white 16px thumb. ← and ↓ lower it by one step, → and ↑ raise it by one step, Page Down and Page Up move it by a tenth of its width, and Home and End move it to the ends. It moves to where it is pressed and by dragging. Its ring is a rectangle of 2px `#3B82F6`, 2px outside
- The scroll box of Scroll Velocity Text: there is no focusable element inside it, so Chrome makes it a Tab stop and scrolls it by 40px with ↑ and ↓, by 87.5% of the box's height with Page Up, Page Down and Space (up with Shift), and to the ends with Home and End. All of these move with the same smooth motion of Chrome as in the gallery entry of Scroll Velocity Text above. Its ring is Chrome's `outline: auto` (the rule in `index.css` does not apply) in the shape measured on easyui.site: `#101010`, 1px on each side of the edge, with 2px of `outline-ring/50` laid over it inside the edge

The functions that draw the Tab stops of the gallery's demos (`demo_button`, `range` and `outline`) are in `examples/gallery/pages/meteors.rs`, and the other pages use them from there. `examples/gallery/pages/mod.rs` is one of the shared parts, so no new module was added to it.

## Visual comparison with the demo

In the third round of work, the 12 components were compared side by side with the demos on easyui.site, and the places that differed were fixed. The demo is the reference, and the gallery was given the same form.

- How it was compared: the gallery's window was captured with `EGPUI_SHOT`, and the colors and positions of the pixels were read. The demo was opened in Chrome, its sizes and colors were measured with `getBoundingClientRect()` and `getComputedStyle()`, and captures of the zoomed screen were compared by eye.
- With this Mac's "Reduce motion" setting as it is, the demo appears in its form with the motion stopped, so it was opened in a window where `matchMedia` was overridden. That window is 1110px wide, and the demo's area in it is 678px (840px in a normal window).
- The states (a scrolled box, a focus ring) were captured by temporarily changing the gallery's initial state, which was put back afterwards (not committed).
- Light colors: Circular Orbit, Cursor Follower, Scroll Velocity Text, Text Scramble Decoder and Thinking Orb were compared by capturing both the demo and the gallery in light colors. For the other components, the demo's values and the values of `Theme::light()` were compared in the code.

### Remaining differences overall

- **Letter spacing**: the body of easyui.site has `letter-spacing: -0.011em`. GPUI has no letter-spacing, so text is slightly wider than in the demo. The same goes for `tracking-*`. Only in the two places with large characters (the heading of Circular Orbit and the amount of Wave Transition), the line is shaped into glyphs and the glyphs are drawn shifted one by one, which gives the same spacing as the demo.
- **Width of the area**: the demo's area is 840px, and the area of the gallery's page is 916px. Components whose size depends on the width, and text that wraps, are wider in the gallery.
- **Mono characters in `font-black`**: easyui.site loads JetBrains Mono only up to the weight 600, so Chrome draws 900 by thickening the 600 characters. GPUI does not thicken characters, so they come out at the weight 600 (the headings of Glitch Text and Scroll Velocity Text).
- **Colors such as `text-text-primary`**: the CSS of easyui.site has no `--color-text-primary`, so text with this class comes out in the page's text color (the same value as `text_primary`). It is the same as `theme.text_primary` in the gallery.

### Changes to the modules shared in the group

- `vector::glow` (the heads of the meteors in Meteors, the dots of Thinking Orb): the numbers of the CSS box-shadow and of the canvas's `shadowBlur` are now passed unchanged to `theme::shadow`. Before, the CSS numbers were put into GPUI's `BoxShadow`, so the glows were blurred twice as much.
- `vector::fill_radial`: a radial gradient is now painted with 8 to 64 rings between each pair of color stops, according to the difference between the two neighboring colors. Before, there were few rings and the steps were visible. Another group's Money Card (`src/money_card/mod.rs`) uses it too, so its rings become finer as well. The function's signature was not changed.
- `vector::tracked` (newly added): shapes a line of text into glyphs and draws them on `canvas`, each shifted by a set spacing. It stands in for `tracking-*`.

### Results by component

#### Butterfly

- The same: the height of the body 380px, the description (`mt-3`, 12px, mono, #a1a1a6), the divider (#29292c, 48px below the description), the height of the three pictures below 230px, the green gradient in light colors (#166534→#15803d).
- Fixed: nothing.
- Remaining differences: the 4.8px ASCII characters look darker and denser than in Chrome. Reason: GPUI and Chrome draw small characters differently. There is no `tracking-tight` either.

#### Circular Orbit

- The same: the colors in light colors (heading #050505, tile background neutral-200, ring black/0.04), the 1px edge of the tiles.
- Fixed: the tiles' shadow was blurred twice as much, because the CSS numbers were put into `BoxShadow` unchanged. It now uses `theme::shadow`. The heading's `tracking-[-0.065em]` (6.2px closer per character at 96px) is drawn with `vector::tracked`, which makes the width of the characters 184.5px (the demo's box is 186.6px).
- Remaining differences: the tiles' ±4° rotation and the blur of the far tiles are missing. Reason: GPUI cannot rotate or blur divs and images. The size of the ring depends on the width of the area, so it is larger in the gallery.

#### Cursor Follower

- The same: the colors in light colors (#ffffff, #e4e4e7, #f1f1f2, #52525b, #0a0a0a, #71717a).
- Fixed (component): the element of the circle that follows the pointer was laid out as a flex child, and the page's content was shifted 24px (the `gap`) down. The original is out of the flow with `position: fixed`, so it was made an absolute element of size 0.
- Fixed (gallery page): the card was 163.5px (184.5px in the demo). This is taffy 0.9's `max_w` problem, so `max_w` was put on a block div. The badge is `inline-flex` and sits on the baseline of a line of 16px text, so it was moved 1.5px down.
- Remaining differences: none.

#### Evil Eye

- The same: the sizes, the positions and the thread's color (neutral-500, neutral-300), in dark and light colors.
- Fixed: nothing.
- Remaining differences: none.

#### Glitch Text

- The same: the controls panel 58.5px (58.7px in the demo at a width where it fits on one line), the group of tabs 32.5px, the tabs 22.5px, the gap between the groups 16px.
- Fixed (gallery page): the focus ring of the input field and of the Retrigger button, which have a border, was drawn too far in by the width of the border. It now uses `focus::outline_with_border`.
- Remaining differences: `tracking-widest` (4.8px wider per character) is missing. Reason: the size of the text's box is set by an element of transparent text and the color layers are laid over it, so changing the spacing would mean redrawing every layer. `font-black` is at the weight 600 ("Remaining differences overall"). In the narrow area of the demo's window the text wraps with `break-all`, but the gallery's area is wide, so it is one line.

#### Meteors

- The same: the controls panel (`p-3`, corners 19.6px, #202020, border #363636), the buttons 24.7px with corners 11.2px, the gaps 8px and 6px, the range 80×16px, the card 412px with corners 25.2px, `shadow-2xl` and `p-8`, the badge 26px, the heading 24/32px at 700, the text 14/20px in #a3a3a3, the Explore button 142×32px with corners 19.6px and `shadow-md`. In light colors too, the card stays dark, as in the demo.
- Fixed (gallery page): the controls panel was 50.7px (52.5px in the demo). The 11px buttons inherit the line height ratio 4/3 of the parent's `text-xs`, so `tw_text_xs()` was put on the panel. The `animate-ping` of the badge's dot faded out earlier than in the demo. Tailwind's `animate-ping` applies `cubic-bezier(0, 0, 0.2, 1)` over the 0–75% segment, so it was given that form.
- Fixed (component): the glow of the meteors' heads was blurred twice as much (the change to `vector::glow`).
- Remaining differences: the `tracking-wider` of the uppercase text and the `tracking-tight` of the heading are missing. The `backdrop-blur-sm` of the controls panel is missing (GPUI has no blur). The card's text wraps at different places because of the width of the area.

#### Morphing Blob

- The same: shape, size and colors. For the light colors, the values of `Theme::light()` were checked in the code.
- Fixed (component): 12 outlines were laid over each other in place of `filter: blur(10px)`, and the steps were visible. Now 32 are laid over each other, 1.25px apart across a width of 40px.
- Remaining differences: the blur is an approximation made by laying outlines over each other. Reason: GPUI has no `filter: blur`.

#### Nimbu Mirchi

- The same: placement, size and colors.
- Fixed (component): steps were visible in the lemon's radial gradient (the change to `vector::fill_radial`).
- Remaining differences: none.

#### Scroll Velocity Text

- The same: the controls panel 56px, the buttons 30px (corners 14px, #242424, border #363636), the gap between the buttons 8px, the scroll box 380px (corners 25.2px, #111113, border #363636, `shadow-2xl`), the description at the top of the box, the form after scrolling 300px (dark and light colors).
- Fixed (gallery page): "1.2x" wrapped onto 2 lines in its 24px field. In the demo it overflows the field and stays on one line, so it was made not to wrap.
- Remaining differences: the heading's `font-black` is at the weight 600 ("Remaining differences overall").

#### Text Scramble Decoder

- The same: the text (14px, 500, mono, #0a0a0a in light colors), the replay button 28×28px (corners 14px, white, border #e4e4e7), the gap between the text and the button, the description (12px, `text_subtle`).
- Fixed: nothing.
- Remaining differences: `tracking-tight` (0.35px closer per character) is missing, so the text is about 5px wider than in the demo (the demo's box is 177.1px, the width of the gallery's characters 182px). Reason: while decoding, the characters change every frame, and the user's style applies to the text too, so switching to `vector::tracked` would make the style's font size have no effect.

#### Thinking Orb

- The same: the display box 512×260px (corners 25.2px, #070709, border #222227), the orb 80px (the size of the dots and the glow at the center), the state tag, the colors of the controls panel (#1c1c1f, border #29292c, corners 19.6px), the state buttons 26px with corners 14px, the buttons for the size and the like 26.5px with corners 4px.
- Fixed (gallery page): the headings (COGNITIVE STATE PRESET and others) were laid out as 15px lines with gaps of 6px and 4px. The demo's headings are inline `span`s inside a block, so they sit on the 24px lines of 16px text, and the margins of `space-y-*` do not apply. The headings were made 24px lines, and the box of the characters sitting 7.5px lower was copied too (the buttons are 41px from the top of the panel, as in the demo). The border of the controls panel closed across the buttons of the bottom row (taffy 0.9's `max_w` problem). `max_w` was put on a block div, which makes the panel 187.5px (188px in the demo). The Size heading was split into two texts and came out one line lower, so it was made one text.
- Remaining differences: the `tracking-wider` of the headings is missing.

#### Wave Transition

- The same: the card 344×404px (corners 32px, #202020, border white/0.09), the avatar 40px, the Purchasing row (12px, white/0.55), the details box (150px from the top of the card, corners 22px, white/0.025, border white/0.09), the positions of the dividers in the details, the Confirm button 308×46px (#f7f7f8, round).
- Fixed (gallery page): the card's shadow was blurred twice as much, because the CSS numbers were put into `BoxShadow` unchanged. It now uses `theme::shadow`. The `tracking-[-0.045em]` of "$49.00" was copied with the same way of drawing as in Circular Orbit (the characters are 93.5px wide; the demo's box is 96.2px and includes the −1.4px after the last character). `vector::tracked` cannot be used from the gallery, so the same code was written in the page.
- Remaining differences: none.

## Comparison after merging the shared parts

In the fourth round of work, with a build that takes in `feat/easyui-all` (the shared `text::TrackedText`, `layout`, `canvas_2d`, `focus::keyed_focus` and so on, and the gallery's stage), the 12 components were compared with the demos on easyui.site once more.

- How it was compared: as in the previous round, the gallery was captured with `EGPUI_SHOT` and `EGPUI_SCRIPT`, and the demo was opened in a window with `matchMedia` overridden and measured. The gallery's stage starts 65pt lower than the demo's stage, so the positions where the pointer is placed were shifted by that much. The middle of a motion was captured one image per launch (because in the build before the merge, capturing in succession delayed the images from the second on by the time it takes to write the PNG).
- Light colors: the 12 components were captured in light colors and looked at. For Nimbu Mirchi, the demo was set to light colors too, and the forms with the pointer on it were compared side by side.
- Crashes: on all 12 pages, a click on the component and Tab, Enter, Space and Escape were sent with `EGPUI_SCRIPT`, and it was checked that nothing crashes and that there is no panic in the log.
- The demo's CSS motion: "Reduce motion" is on on this Mac, so the `@media (prefers-reduced-motion: reduce)` and the transitions in the demo's CSS stay in effect even with `matchMedia` overridden. The motion set by CSS (the letter spacing and enlargement of Scroll Velocity Text, the color change of Text Scramble Decoder) was compared by removing those rules or against the values in the original code.

### Results by component (fourth round)

#### Butterfly

- The same: the positions of the three butterflies and of the description at the top.
- Fixed (gallery page): the `tracking-tight` of the description was added with `TrackedText`. Like the original `<p>`, it is a paragraph that wraps at the width of the box and is centered (`TrackedText::wrap` and `text_center`).
- Remaining differences: as in the previous round, the 4.8px ASCII characters look darker and denser than in Chrome.

#### Circular Orbit

- The same: the title "Orbit" had the same position and width as in the previous round (the characters span 463 to 604px), also after the integration replaced `vector::tracked` with `TrackedText`.
- Remaining differences: as in the previous round, the tiles' `rotate` and `filter: blur` are missing.

#### Cursor Follower

- Fixed (component): it was hidden the whole time the window was not active, so in a gallery run in the background it did not appear even when the pointer moved. Like the original `blur`, it is now hidden once when the window stops being active, and shown again when the pointer next moves.
- The same: the circle was 32px, its border 1px (`#f2f2f3` at 30%), its background the same color at 10%, and the dot inside 4px (the demo measured with `getComputedStyle`, the gallery by its pixels).
- Remaining differences: as in the previous round, at the window's edge it stops at the edge instead of sticking out by half (because `anchored` moves it back inside the window).

#### Evil Eye

- The same: 1.5 seconds after placing the pointer at the lower right of the circle, how far the eyeball moves left from the center (18 to 19px in the demo and the gallery) and the tilt of the cord.

#### Glitch Text

- Fixed (component and gallery page): the `tracking-*` of `className` is now taken by `GlitchText::tracking`, and the characters are drawn shifted one by one. The gallery passes the demo's `tracking-widest`. The `tracking-wider` of scramble was added too. The characters span 692.5pt, which agrees with the demo's box of 705.6px (it includes the space before and after the characters and the 4.8px after the last character).
- The same: in light colors, the text of the input field and of the tag comes out dark on a dark background. The demo is the same (`text-text-primary` has no CSS, so it takes the page's text color).
- Remaining differences: there is no `break-all`, and the gallery's area is wide, so it is one line. `font-black` is at the weight 600 ("Remaining differences overall").

#### Meteors

- Fixed (gallery page): the `tracking-wider` of the tag and the label and the `tracking-tight` of the heading were added with `TrackedText`.
- The same: pressing a color button (Sky Tint) changes the selected button and the color of the meteors. The dot to the right of the tag has the fixed color `#E5E5E5` in the original too. In light colors, the heading comes out dark on a dark background in the demo as well.
- Remaining differences: as in the previous round, the `backdrop-blur-sm` of the controls panel is missing.

#### Morphing Blob

- The same: 2 seconds after placing the pointer at the upper right, how far the shape moves from the center toward the pointer (the demo 46px right and 29px up, the gallery 35px right and 28px up; the shape varies each time).
- Remaining differences: as in the previous round, the blur is an approximation made by laying outlines over each other.

#### Nimbu Mirchi

- The same: in light colors, 1.5 seconds after placing the pointer on the right, the tilt of the chillies, the position of the lemon and the direction of the strings.

#### Scroll Velocity Text

- Fixed (component): before, the box that is laid out kept its size at rest, and the widened characters were drawn on one line. In the original, the box widens by the letter spacing, and the text wraps when it exceeds the parent's width. Measured in the demo with the CSS reduced motion rules removed, in a 676px area with a letter spacing of 0.2984em and an enlargement of 1.192 times, the heading became two lines, "BUILD THE" and "FUTURE". The box is now laid out with `TrackedText::wrap`, and the enlarged text is drawn as an enlarged copy of the same text. `max_w_full` was put on the box (inside the `items_center` of a flex column, `TrackedText::wrap` returns the width of one line as its minimum width, so without it the box grows wider than its parent and does not wrap). In the gallery's area (915pt) the text fits on one line up to 0.6em, so the letter spacing was temporarily set to 1.6em to check the form wrapped onto two lines (not committed). The opacity was applied twice to the strength of the text's color; that was fixed too.
- Fixed (gallery page): the smooth scrolling of Scroll Down and the others was given the motion of Chrome measured in the demo. Measuring the scroll positions of 120px, 360px and 40px in the demo gives a time of the square root of the scrolled px × 25ms and the curve `cubic-bezier(0.4, 0, 0, 1)`, which fits 65 points with an average difference of about 1%. With the earlier 0.4-second `EASE_IN_OUT`, 120px arrived about 0.15 seconds later than in the demo. The demo's `text-center` was put on the heading.
- Remaining differences: on this Mac, the CSS reduced motion rules fix the demo's letter spacing at 0.02em, and it does not enlarge either. The gallery draws the moving form of the original code.

#### Text Scramble Decoder

- Fixed (component): `tracking-tight` was added with `TrackedText`.
- The same: the speed of the decoding. The demo starts decoding about 0.15 seconds after the press, and the 22 characters are decoded by about 0.9 seconds. In the gallery too, "EASY" is there at about 0.38 seconds, and at about 1.1 seconds everything is decoded and the color changes.
- Remaining differences: the glow of the text while decoding (`drop-shadow`) is missing. In the demo on this Mac the color change after decoding is immediate, because the CSS transition is cut; in the gallery it takes the 150ms of the original code.

#### Thinking Orb

- Fixed (gallery page): the `tracking-wider` of the labels and the tag was added with `TrackedText`.
- The same: pressing Connecting and Shaping changes the text of the tag and the selected button.

#### Wave Transition

- Fixed (gallery page): "$49.00" was switched from the code copied into the page to `TrackedText`.
- The same: the motion after the press. In the gallery, a ring of color appears at the button about 0.4 seconds after the press, the ring spreads beyond the box at about 0.6 seconds, the next screen appears at about 0.8 to 1.0 seconds, and the color is gone at about 1.3 seconds. In the demo too, a small ring appears at the center of the button right after the press. The positions of the rows at rest are the same as in the previous round.
- Remaining differences: as in the previous round, the `scale` of the two screens and the color wave's `filter: blur(7px)` are missing.

## Modules shared in the group

Neither is `pub` (`mod vector;` and `mod hanging;` in `src/lib.rs`).

- `src/vector.rs`: used by the components that draw on `canvas`: reading SVG path data, affine transforms, linear and radial gradients (3 or more colors are split into bands), lines, and drawing text one character at a time (drawing a line with changed letter spacing moved to `text::TrackedText` in the integration)
- `src/hanging.rs`: used by Evil Eye and Nimbu Mirchi: reading the pointer, the two springs of the swing, and the hanging layout

## Requests for the integrator (the shared parts)

1. (Done) In the gallery's `main.rs`, please pass an http client to `Application` (`with_http_client`). In the integration, a client that fetches with the system's `curl` (`examples/gallery/http.rs`) was passed
2. (Done: `focus::leave` returns the focus to the window's outermost element in the next frame) When a `Button` becomes `loading` or `disabled` while it has the focus, it drops its `track_focus`, so the focus stays on an element that is not drawn. When the element with the focus is not drawn, GPUI sends keys only to the node of the window's root view (`Window::focus_node_id_in_rendered_frame`), so the `on_key_down` of the window's outermost element is not called, and Tab stops working until something is clicked. The browser takes the focus off a button that became disabled and moves it to the page. For the replay button of Text Scramble Decoder, the row element is given a focus handle that is not a Tab stop, and the focus is moved there
3. (Done) `focus::outline`, `focus::focus_visible` and `focus::focus_ring` are `pub(crate)`, so they cannot be used from the gallery. The rings of the gallery's demo buttons are drawn with an `outline` of the same form written in `examples/gallery/pages/meteors.rs`. If they are made `pub`, it will be replaced with them
4. (Done: the ring's color moves from the text color to `accent_ring` in 150ms) `Button` is `focus-ring transition-colors`, but its ring appears in `accent_ring` at once. In the browser, the `transition-property` of `.transition-colors` includes `outline-color`, so the ring's color goes from the `currentcolor` that the `outline: none` of `.focus-ring` leaves (the button's text color) to `accent_ring` over 150ms (on easyui.site it was checked, with a demo button that has `transition-colors` without `focus-ring`, that the ring's color just after it appears differs from the color 150ms later)
5. (Done: `text::TrackedText`) (Third round) Please put a function that draws `tracking-*` in the shared parts (`tailwind` or similar). In this group, `vector::tracked`, which shapes a line into glyphs and draws them shifted one by one, was written inside the crate, and the same code was copied into the gallery's Wave Transition page (because `vector` is not `pub`). It can be used for the other groups' text with `tracking-*` too
6. (Third round) On easyui.site, Chrome draws JetBrains Mono in `font-black` by thickening the 600 characters, but GPUI does not thicken characters. To match it, one option is to put JetBrains Mono 800 in `assets`, so that the 800 (ExtraBold) characters can be drawn when the weight 900 is asked for. This group could not settle it, so it was left at 600

## Decisions made on unclear points

- The double flip of Butterfly and the center its antennae turn around look like bugs in EasyUI, but were copied, following the rule that the look of easyui.site is the reference. To fix them, change `wing(scale, height, scene.moved)` in `src/butterfly/mod.rs` to `false`, and the centers of the antennae to (98, 78) and (102, 78)
- The centers that the layers of Evil Eye and Nimbu Mirchi turn around are the values measured on easyui.site, not the `transformOrigin` in the code. This is because, with the way framer-motion 13 handles SVG, the values in the code are not used
- The size of Wave Transition's clipping rectangle (at first, 0.772 times the radii of the clipping ellipse) is the value that puts the rectangle's corners on the outer edge of the ring of the color wave. Toward the end it gets closer to the ellipse's bounding rectangle and covers the whole box
- The `<button>`s, the ranges and the scroll box of the gallery's demos were made Tab stops, like the components. The components were what was asked for, but the rule is that the gallery is the same as the demo on easyui.site, and in the demo they are Tab stops
- The ranges, which were earlier replaced by buttons to raise and lower the value, copy the look measured in Chrome. This is because having the same key behavior as a range takes an element that is one tab stop and moves with the arrow keys

## Departures from the rules

- In the folder of EasyUI's source (`/Users/totosuki/Project/EGPUI-easyui-source`), a command for reading (`cd`, then `cat` and `ls`) was run once. Nothing was changed there. Everything else was read from the working folder by absolute path
