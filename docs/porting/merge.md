<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

## merge-text

Branch `feat/merge-text`. The functions each group had made for the way text is drawn were brought together into shared modules.

### What was merged

#### 1. Letter spacing (letter-spacing): `egpui::text::TrackedText`

- The new module `src/text.rs` (`pub mod text`) holds `TrackedText`, an Element that draws one line of text with letter spacing. It is made with `TrackedText::new(text, em)` and `TrackedText::px(text, px)`. It is also `pub use`d at the crate root.
- For components that draw inside a `canvas`, `TrackedLine::shape`, which returns glyphs laid out with letter spacing, and its `paint`, `paint_on_baseline` and `paint_glyphs` (which draws chosen glyphs) were also made `pub`. `text::tracked(text, size, em)`, which puts a `TrackedText` in a `div` with a fixed text size, is `pub(crate)`.
- Copies removed: `chart::Spaced` and `chart::spaced` in charts, `money_card::tracked` in forms-2, `vector::tracked` in motion-effects (Circular Orbit), and `showcase::tracked_text` and `tracked_mono` in showcase. The gradient text in not_found and `card_canvas::paint_spaced` in cards laid out characters one by one themselves; they now use `TrackedLine`. The headings of pricing and pull-to-refresh (Financial Stats Card) also became `TrackedText`.
- It is based on `chart::Spaced` in charts (which calls `shape_line` for each character and adds the letter spacing between characters). When merging, the following 3 points were matched to Chrome.
  - The whole line goes through one `shape_line`, and each glyph is shifted by the number of characters before it × the letter spacing. Chrome keeps kerning even with letter spacing, so this is closer to Chrome's width than the earlier approach of shaping character by character. "NASDAQ" in Candlestick Chart (8.5px, 500, 0.68px) was 39.98px before, is 39.09px now, and is 39.09px in Chrome's DOM.
  - When the letter spacing is not 0, `liga` and `clig` are turned off (the same as Chrome).
  - The line height is the unrounded value, the same as GPUI's `Text` (the earlier `chart::Spaced` used the rounded value of `line_height_in_pixels`).
- Images from before and after the change were compared (the dark theme, 4000ms and 4600ms after launch). Funnel Chart, Earnings, Traffic Card, Interactive Area Chart, Donut Chart, Expandable Data Row, Pricing, Photo Box, Package Box and Bookshelf have the same pixels. The ones that differed, because kerning tightened the characters, are Candlestick Chart, Wallet Balance (PayPal, WISE and stripe), Money Card (YOUR BALANCE went from 107.61px to 106.00px), Payment Receipt Printer (the shop name went from 99.0px to 91.0px, Chrome 90.50px; the barcode number from 44.0px to 43.0px, Chrome 43.44px), Airport Matrix Clock, Pull To Refresh and Stat Card (3px). The layout does not change in any of them.

#### 2. Functions that line up baselines: `egpui::text::baseline`, `mono_baseline` and `baseline_margins`

- `chart::baseline` and `chart::baseline_margins` were moved to `text` and made `pub`. `mono_baseline` was added for JetBrains Mono (ascent 1.02, descent 0.30). The ascent and descent of a line shaped by GPUI are 1.0050049 and 0.29499817 for Geist, and 1.0200043 and 0.30000305 for JetBrains Mono, which match the numbers in the formulas.
- The call sites in charts (Funnel Chart, Live Line Chart, Activity Heatmap, Metric HUD, Traffic Card and Candlestick Chart) now call `text::`. The value and unit of Metric HUD are in JetBrains Mono, so they use `mono_baseline` (they move by 0.1px or less, and the image is the same).
- In the 6 places where texts of different sizes were lined up with `items_baseline()` (which lines up the bottom edges in GPUI), it was replaced by `items_start()` and the margins from `baseline_margins`. Texts that inherited their line height were given EasyUI's line height. The "offset" in the table below is how far the small text's baseline is below the baseline of the large text, such as the price (in image px; − if above).

| Component | Texts lined up | Before the change | After the change | Compared with easyui.site |
|---|---|---|---|---|
| Pricing | price and period (`text-5xl` and `text-sm`) | 2.1 | −0.75 | the period's top is at 26.07pt, 26pt on easyui.site |
| Payment Receipt Printer | TOTAL: and the amount (mono `text-xs` and `text-sm`) | 2.5 | −0.5 | the top of TOTAL: is 2.72pt below the amount's, 3pt below on easyui.site |
| Pull To Refresh | the value's integer and decimal parts (38px and 26px) | 4.5 | 1.5 | the decimals' top is 10.26pt below the integer's, 10.5pt below on easyui.site |
| AI Response | a source's title and host (13px and 11.5px) | 1.2 (calculated) | 0.25 | the host's top is 1.66pt below the title's, 1.5pt below on easyui.site |
| Smart Comparison | price and period (mono 20px and 10px) | the period's top at 13pt | 10.1pt | 10pt on easyui.site |
| Schedule Planner | title and date (11.5px and 11px) | 0.4 (calculated) | 0 | the date's top is at 0.55pt, 0.5pt on easyui.site. The pixels are the same |

- The offsets of 1.5px or less that remain after the change are thought to come from how GPUI places glyphs. On macOS, `rasterize_glyph` in gpui 0.2.2 rounds the fraction of a glyph's y down in steps of 0.25 device px, adds it to CoreGraphics' upward coordinates, and draws into a bitmap with one row added. This puts the baseline −0.75 to +0.5 device px away from where it should be. Two texts can be off by different amounts, so the difference can reach 1.25px. The 1.5px of Pull To Refresh is 0.25px beyond that range. The margins match the layout of easyui.site to within 0.25pt, so this was not pursued further here.
- easyui.site (Chrome) rounds the ascent and descent to whole px when it places them in the line, so its baseline positions differ from the formula by up to 0.5px (the top of Pricing's period is 26.07 by the formula and 26.0 in Chrome).

#### 3. `tabular-nums`: `egpui::tailwind::tabular_nums` and `TailwindText::tw_tabular_nums`

- `src/tailwind/mod.rs` now holds `pub fn tabular_nums()`, which returns the `tnum` font feature, and `TailwindText::tw_tabular_nums()`, which puts it on an element. GPUI's text style holds only one list of font features, so on an element that has it this list replaces the inherited list of features (the same as the earlier functions).
- Copies removed: `chart::tabular` and `tnum` in charts (`chart::TextStyle::tabular` uses `tailwind::tabular_nums()`), `data::tabular_nums` in data, `money_card::tabular` in forms-2, and `tabular` in the gallery's Data Table and Advanced Data Table pages.
- The images from before and after the change have the same pixels for the 10 charts pages, Money Card, Bar Chart, Data Table, Advanced Data Table, Schedule Planner, AI Response and Activity Heatmap (in Money Card only the time on the clock differs; in Live Line Chart and Stat Card, the parts that are moving).

#### 4. The difference in the body's letter spacing

- The crate doc in `src/lib.rs` and the README's section on components now say that the `letter-spacing: -0.011em` of easyui.site's `body` and `p` is not applied, so text comes out 2 to 3% longer. On the 16px body it is -0.176px, and the text inside inherits this px value as it is (the computed style of the 14px "Forever" in Pricing is also -0.176px). "Forever" in 14px Geist is 46.91px in easyui.site's DOM, and 48.13px with the letter spacing set to 0 (2.6%).
- The request for this work said "about 1%", but the two texts measured (the 14px "Forever" and one 14.5px sentence in AI Response's demo) gave 2.6% and 2.7%.

### What was not merged

- **The letter spacing of Scroll Velocity Text** (`scrollvelocitytext`): it changes the letter spacing and the scale every frame, and draws in a `canvas` with `vector::shape` and `paint_line`. It does not fit the form of a one-line `TrackedText`, so it was left as it is.
- **`Lettering`, `lettered_width` and `truncate_lettered` in cards**: these measure the width and cut the text with "…". They give the same width as `TrackedLine` (GPUI's width + letter spacing × number of characters) without making a list of glyphs. The only difference is that they do not turn off `liga` and `clig` in text with letter spacing. The letter spacing in svg pictures is drawn by resvg.
- **drop-shadow on text**: the only function that draws a drop-shadow on text was `drop_shadow_text` in `examples/gallery/pages/effect_controls.rs`, in the effects gallery (Speed Warp uses it). Text Scramble Decoder (`drop-shadow-[0_0_8px_…]`) and Liquid Ripple Button (`drop-shadow-sm`) do not have the shadow. The blurred copies in Glitch Text blur the text itself, and the `drop-shadow` in Car Smoke Page Transition is an image's shadow, so they do different jobs. The function was therefore left in effects. When the two components above get their shadow, it should be moved to `text`. The doc of `drop_shadow_text` began with one line of `muted`'s doc, so that line was moved above `muted`.
- **The typeface of text in svg** (item 8 in `docs/porting/cards.md`: the spines in Bookshelf, the title in Photo Box and the stamp in Package Box): the public API of gpui 0.2.2 has no way to pass the crate's fonts to resvg. `SvgRenderer` uses a private static `FONT_DB` that has loaded only `load_system_fonts()`, and also makes its `usvg::Options` internally. There is no API to add fonts, and gpui does not re-export resvg or usvg. The alternative is to add resvg 0.45 and usvg 0.45 (the same versions as gpui's, already in `Cargo.lock`) as direct dependencies, make `usvg::Options` with a `fontdb` that has loaded Geist and JetBrains Mono from `assets/fonts/` (the bytes that `src/assets.rs` holds) and the system fonts, and draw with `resvg::render` in `canvas_2d::svg_image` instead of `cx.svg_renderer()`. The dependencies in Cargo.toml could not be changed, so this was not done.
- **The outer row of Funnel Chart** (the number and text in `items-baseline`): on easyui.site the second `p` wraps to the next line (top 37), so they are not lined up on the baseline. EGPUI wraps too, so it was not changed.
- **`items_baseline()` that lines up texts of the same size** (Funnel Chart, Payment Receipt Printer, 2 places in Candlestick Chart, Earnings, Traffic Card, and the box that swaps values in Financial Stats Card): lining up the bottom edges also lines up the baselines, so these were left as they are.
- **Drawing all text with `TrackedText`**: not done. Speed would hardly change, because like GPUI's `Text` it calls `shape_line` once per line (using the same cache) and draws the glyphs (an estimate from reading the code; the time was not measured). The work is large. `TrackedText` is one line only, and has no wrapping, `truncate`, `text_align`, way to know which character was pressed (`InteractiveText`), or text input. Most text in the components becomes GPUI's `Text` through `.child("…")`, so changing all of it would mean rebuilding wrapping with letter spacing and then changing the text of about 140 components.

### What other groups can now use

- Components without `tracking-*` (those whose doc says there is no letter spacing or that it is not applied): Lock Input, Payment Receipt Printer (in part), Text Scramble Decoder, Smart Comparison, AI Response, AI Agent Activity, Schedule Planner, Glitch Text, Advanced Data Table, Model Picker, Liquid Ripple Button, Profile Card, Gooey Menu, Sticky Pages, Car Smoke Page Transition, Stacked Cards, Chat, Form, Photo Box, Wallet Balance, Story Card, Code Snippet Deck, Glass Navbar, Animated Number, Animated File Upload and Book Call Button. The `tracking-[-0.035em]` of Pricing's price is not applied either. One-line text can be drawn with `TrackedText`. They were not changed in this merge (each component has to be compared with its demo).
- Components without `tabular-nums`: Product Tour, Badge, Sidebar, AI Agent Activity, Calendar, Prompt Input and Package Box. "GPUI has no font features in its styles" in Calendar's doc is wrong: `tw_tabular_nums()` can apply it.

### Remaining differences

- The body's letter spacing (item 4 above).
- In text with letter spacing, `liga` and `clig` are turned off (the same as Chrome). The earlier `chart::Spaced` did not turn them off.
- The line height of `TrackedText` is the unrounded value (the same as GPUI's `Text`). The earlier `chart::Spaced` rounded it.
- Baseline offsets of 1.5px or less (item 2 above).

## merge-paint

Branch `feat/merge-paint`. The functions each group had made for drawing (SVG paths, Tailwind's shadows, gradient colors, radial light, and tools for canvas 2D) were brought together into shared modules. `feat/easyui-all` (e0425ca, with motion's `with_motion` and merge-text) was merged in along the way.

How the images were compared: in the gallery from before the change (bedeb86) and after it, the window was captured in the dark theme 4000ms after launch and the pixels were compared. For pages that keep moving, two captures from before the change were also compared with each other, to see whether the difference stayed within that range.

### What was merged

#### 1. Functions that read SVG paths: `svg_path::parse`, `flatten` and `contours` (`pub(crate)`)

- `src/svg_path.rs` was rewritten as a shared module. `parse` turns every command (M L H V C S Q T A Z, relative and absolute, repeated numbers, packed numbers and arc flags) into a sequence of `Segment`s. `trace` passes them to a `PathBuilder`, and `flatten` turns them into sequences of points (`Contour`) at the fineness it is given (`Flatness { curve_steps, arc_step }`). `contours` is `parse` plus `flatten` at the default fineness. The module also holds `cubic`, `quadratic` and `arc`, which make sequences of points, `partial` for framer-motion's `pathLength`, and `stroke` for lines with round ends.
- It is based on path_icon's parser (which reads every command and converts arcs to center form with the formulas in F.6.5 of SVG 1.1).
- Copies removed: `parse`, `Reader`, `trace` and `cut` in path_icon; `parse_path`, `PathReader`, `quadratic`, `arc` and `partial` in data; `parse_path`, `tokenize`, `cubic` and `quadratic` in vector; the earlier `svg_path::parse` in effects; and `svg_arc` in auth_card, which calculated the arcs of the GitHub mark itself (it now reads EasyUI's original path as it is).
- It is `pub(crate)` because people who use EasyUI's components have no occasion to read SVG paths (icons are drawn with `Icon`).
- The 118 SVG path strings in src were read by the 4 old parsers and the new one, and the points they give were compared (with a temporary rustc program). The points match those of the vector and data parsers to within 7.6e-6, and the `Segment`s are the same as path_icon's. Against the earlier effects parser, in the 4 paths with arcs, the number of lines a half circle is divided into differed by 1 (the shape is the same).
- The images were compared on 31 pages. Pages that do not move, such as data-table, login, sign-up, particle-delete, evil-eye and nimbu-mirchi, have the same pixels.

#### 2. Tailwind's shadows: `egpui::tailwind::ShadowSize` (`pub`) and `.tw_shadow_*()`

- `src/tailwind/mod.rs` now holds `ShadowSize` (`None`, `TwoXs`, `Xs`, `Sm`, `Md`, `Lg`, `Xl` and `TwoXl`). `shadows()` returns the layers of Tailwind 4's `shadow-*` as `theme::shadow`, and `colored(color)` replaces the black of each layer with `color` (`shadow-<color>/N`). `.tw_shadow_*()` of `TailwindShadow` uses this too. It is `pub` because it lets people put Tailwind's shadows on their own elements outside the components. It was not added to the `pub use` in `src/lib.rs` (it is available as `egpui::tailwind::ShadowSize`).
- Copies removed: `TwShadow` in data (the `shadow` of `ButtonLook` became `ShadowSize`), `shadow_sm` and `shadow_lg` in chart, `shadow_xs` in chat, `theme_shadow_xs` in interactive_timeline, and `shadow_lg` in date_picker. About 20 other files that wrote shadows as numbers were also changed, in the places confirmed in EasyUI's source to be Tailwind classes (schedule_planner, batch_gesture_tray, product_tour, smart_comparison, notification_stack, model_picker, avatar_stack, combobox, metric_hud, code_snippet_deck, sheet, money_card, prompt_input, morphing_mega_menu and others).
- The images were compared on 31 pages. Only in interactive-timeline did the shadow's alpha go from 0x0d/255 (0.051) to Tailwind's 0.05, and 8 pixels differ by 1 level. In prompt-input only the timing of the text input's blinking cursor differs (the same difference appears between captures from before the change when their timing is shifted).

#### 3. The function that gives a gradient's color: `canvas_2d::gradient_at` (`pub(crate)`)

- `gradient_at(stops, t, mix)` gives the color at `t` from the color stops (`(position, color)`; the color is `Rgba` or `Hsla`). `Mix::Premultiplied` multiplies by alpha before mixing, as CSS does, and `Mix::Straight` mixes the colors as they are, as SVG and canvas do. `rgba_stop`, which makes a stop, was added too.
- It is based on the earlier `gradient_at` in canvas_2d (which took the way to mix as a bool).
- Copies removed: `gradient_at` in card_canvas and showcase, `color_at` in vector (now a one-line function used only inside vector) and `mix_srgb`, `mix_srgb` in chart (replaced by `motion::mix`), the mixing inside `gradient` in rainbow_button, `sample` in ai_response, and the const fns that make stops in not_found and wallet_card.
- The formulas of the old functions were read and compared. The handling of the ends and the mixing formula are the same, and the difference is about 1 ulp of floating-point rounding. The earlier function in card_canvas turned a color with alpha 0 into black; the color is now kept (alpha is 0, so it looks the same). The images were compared on 25 pages: pages that do not move have the same pixels, and pages that move stayed within the range of difference between captures from before the change.

#### 4. Tools for canvas 2D: one of each in `canvas_2d` (`pub(crate)`)

| What it does | What was kept | Copies removed |
|---|---|---|
| `Math.random()` | `canvas_2d::random` (an `Rng` per thread; splitmix64) | `random` in vector (xorshift64*) |
| `Math.random().toString(36)` | `canvas_2d::random_base36` | `random_base36` in activity_feed and animated_file_upload |
| mulberry32 | `canvas_2d::mulberry32` | `rng` in chart, `Mulberry32` in ai_image_reveal (they give the same numbers; the tests were moved to canvas_2d) |
| Round dot | `canvas_2d::circle` | `dot` in vector, `round_dot` in path_icon, `dot` in torque_dial, `disc` in not_found and financial_stats_card (each paints one quad with rounded corners, so the pixels are the same) |
| Ellipse, rounded rectangle, convex clipping and filling | `canvas_2d::ellipse`, `rounded_rect`, `signed_area`, `degenerate`, `clip_convex`, `fill_polygon`, `fill_even_odd`, `fill_clipped` and `to_point` | the ones with the same names in card_canvas (which these are based on), `ellipse`, `rounded_rect`, `clip_convex` and `to_point` in vector, `ellipse` and `rounded_rect` in not_found |
| Points on a Bézier curve | `svg_path::cubic` and `quadratic` | `cubic` and `quadratic` in card_canvas, `quad` in not_found (all the same formula) |
| `#rrggbb` | `canvas_2d::hex` and `hexa` | `hex` in card_canvas, chart and data, `hexa` in card_canvas, `hex` in hanging (the form that takes alpha) |
| BMP | `canvas_2d::bmp` | the part of `square_bmp` in avatar_stack that writes the header (the part that crops was kept) |

- card_canvas, chart, data and hanging re-export the names of the removed functions from canvas_2d and svg_path with `pub(crate) use` (`fill` in card_canvas is `fill_polygon`, and `hex` in hanging is `hexa`). This way the call sites did not have to change in component files that other sessions were editing.
- `clip_convex` takes "decide the direction of the clip shape from its area" and "return nothing if the clip shape has fewer than 3 points" from vector's version, and "skip edges that are too short" from card_canvas's. Every current call site passes a clip shape of 3 or more points.
- The images were compared on 40 pages. The rounded rectangles in vector and not_found now draw a corner with 9 points instead of 7, and 4 pixels differ in evil-eye and 8 in nimbu-mirchi. The sequence of random numbers changed, but both versions take the seed from the time, so the demos' motion differs every time, as before. The differences in ai-agent-activity (176 pixels, at most 2 levels) and story-card (25 pixels, at most 3 levels) are thought to come from a shift in capture time, since the functions they use have the same formulas.

#### 5. Painting radial light once per pixel: `canvas_2d::Radial` and `Scene3::radial_local`

- `Radial` in card_canvas (CSS's `radial-gradient`) was moved to canvas_2d together with `shrink` and `fill_clipped`. `rings`, which returns the shapes and colors of the rings, was added, and `paint` fills them with the even-odd rule. When translucent, it paints one ring at a time, each an outer ellipse with the inner ellipse cut out, so every pixel is painted only once.
- `Scene3` in card_canvas gained a shape filled with the even-odd rule (`Shape::Polygons`) and `radial_local`, which turns a `Radial` in a face's coordinates into rings and puts them on the face.
- What was changed (before, translucent circles were stacked so that the accumulated alpha came to the intended value):
  - The ground shadow of package_box (`radial-gradient(closest-side, rgba(45,28,10,0.34), rgba(45,28,10,0.14) 58%, transparent 100%)`): 16 circles became 32 rings.
  - The light on the paper in package_box (`radial-gradient(120% 80% at 20% 0%, rgba(255,255,255,0.7), transparent 60%)`): 10 circles became 24 rings.
  - The blob of liquid_toggle (`radialGradient`, opacity 1 to 0.75): 7 shrunken blobs became 5 rings, each a shape with the next shape inside it cut out, and the 2 innermost blobs. At the edge of the smallest hole (a radius of about 5 device px) GPUI left some pixels unpainted (they remained even with the inner blob made 10% larger), so only the 2 innermost are painted on top of each other as before. Their color is almost opaque (0.94 and 0.97), so rounding to 8 bits does not shift the hue. Before, `color.opacity(color.a * opacity)` multiplied by alpha twice, so it was changed to `color.opacity(opacity)` (the same for the default opaque color).
- They were compared with easyui.site (Chrome, 2x). In the light theme, how much darker than the background it is at 7 points fixed relative to the box's lower corner: demo 10.3, 6.0, 16.0, 16.7, 8.3, 15.0 and 5.7; before the change 11.7, 7.3, 16.0, 16.0, 7.3, 16.0 and 7.3; after the change 10.0, 6.3, 16.7, 16.7, 8.0, 14.0 and 6.3. In the dark theme, all three differ from the background by about 1 level and cannot be seen. The light on the paper is within 0.7 levels of the demo at 10 points on the paper's edge, both before and after the change. liquid-toggle differs from before the change by 1 level or less (533 pixels), so it was not compared with the demo.

### What was not merged

- **Reproductions of blur** (`shadow_layers` and `soft_shadow` in card_canvas (Photo Box and Package Box), the seal sticker in package_box, `blur_layers` in morphing_blob, the shadows of the 404 and the X in not_found, the light in financial_stats_card, and the copies of the text in glitch_text): these reproduce CSS's `filter: blur` and `box-shadow` with translucent layers of a shape that grows little by little. The shapes are rounded rectangles or text, so they do not become elliptical rings, and they are combined with `outside`, which paints only outside a shape, so they were not changed this time.
- **Light drawn by stacking GPUI's shadows** (auth_card, rainbow_button, prompt_input and glyph_matrix): these are GPUI's shadows (quads) and not paths, so the problem of colors being rounded in an 8-bit intermediate texture does not occur.
- **What already paints each pixel once**: spotlight_card, reveal_card and profile_card, which use `Radial` from card_canvas; `canvas_2d::radial_gradient` (shooting_stars, dot_shader, ai_image_reveal and car_smoke_page_transition); and `vector::fill_radial` (thinking_orb, evil_eye, nimbu_mirchi and money_card).
- **One-line `hex` and `hsla` functions used only inside their file** (about 50): they are scattered over files that other sessions are editing, and each is a single line of `gpui::rgb(…).into()`, so they were kept.
- **`faded` in not_found**: it clamps the factor to 0 to 1 before multiplying. `canvas_2d::faded` clamps the value after multiplying. They differ when a spring goes past 1, so it was kept. `with_alpha` in bookshelf, package_box and candlestick was also kept, because it works a little differently from `Hsla::opacity` (which clamps the factor) and `Hsla::alpha`.
- **The xorshift in pull_to_refresh**: it gives f64s from a seed fixed for each component, and decides how the numbers in the demo move. Replacing it would change the demo's numbers, so it was kept.
- **The ways of drawing lines with round ends** (`paint_round_stroke` in data, `svg_path::stroke`, `stroke_round` in card_canvas, path_icon, and `stroke_round` in vector) and **the two `PathIcon`s** (path_icon and data): some fill the line with triangles and paint each pixel once (for translucent colors), and others put circles on top of the line (for opaque colors), so the pixels at the joints would change on many pages. They were not changed this time.
- **`fill_even_odd` and `stroke` in vector**: they take a `Paint` (gradient) and an opacity instead of a color, so they were kept separate from the ones with the same names in canvas_2d.
- **`over` in rainbow_button**: it is the color of two layers on top of each other, not a gradient, so it was kept.

### Remaining differences

- The alpha of the shadow in interactive-timeline went from 0.051 to 0.05 (item 2 above).
- The corners of the rounded rectangles in evil-eye, nimbu-mirchi and not-found now have 9 points (item 4 above).
- When `PathIcon` in path_icon draws a line partway (`length` below 1), it turns arcs into points along the arc. Before, it turned them into chords. The only thing that uses this now is the check in Model Picker (straight lines only), so the picture does not change.
- The ground shadow and the light on the paper in package_box are now painted as rings (item 5 above; they came closer to the demo).

## merge-layout

Branch `feat/merge-layout`. The functions each group had made for layout and measuring were brought together into shared modules, and the gallery's pages were laid out the same way as the Preview area on easyui.site. None of the new modules are needed by people who use EasyUI's components, so they are `pub(crate)` (`mod layout;`, `mod pointer;` and `mod photo;`).

### What was merged

#### 1. Screen width breakpoints: `tailwind::BREAKPOINT_SM`, `MD`, `LG`, `XL` and `2XL`

- In 37 files, the places that compared the screen width with 640, 768, 1024 and 1280 now use `BREAKPOINT_*`. The constants of individual groups, `expandable_search::SM`, `expandable_data_row::{SM, MD}` and `product_tour::SMALL`, were removed.
- Left as numbers: places that use 640 or 768 as an initial width or a prop's default value (the initial widths of Live Line Chart, Bar Chart and Candlestick Chart, Bookshelf's default width, Photo Box's `max_w`, Story Card's `max_w`, and the default of Data Table's `card_breakpoint`). The numbers are the same as the screen width breakpoints, but they mean something else.

#### 2. Absolute without a position: `.absolute().size_full()` to `.absolute().inset_0()`

- The 37 places (24 files) meant to lie over the parent were changed.
- Not changed: Combobox's list (which is meant to sit in the flow with `w_full`), and 37 places with an absolute element that has no size.
- The first images of the 142 pages are the same, except for pages that move with time. Places that measure only the size do not change, because an absolute child's size in % is resolved inside the padding. In the places that measure the position (Combobox's input field, Form's Select, Notification Bell, Peek Card and the center of Radio), the parent has no padding. The image with Form's Select open is also the same.

#### 3. The canvas that measures an element's bounds: `layout::Measured`, `measure`, `on_bounds`, `write_bounds` and `Slots`

- The functions that receive bounds through a canvas with an empty paint were brought together in `src/layout.rs`.
  - `on_bounds(f)`: a canvas laid over the parent, which passes the bounds to `f` on every draw.
  - `write_bounds(state, write)`: writes the bounds into state, and if they changed, redraws with `cx.notify()` and `window.request_animation_frame()` (in the frame that created the state, notify alone sometimes does not cause a redraw).
  - `Measured` (`new`, `bounds`, `bounds_or_default`, `is_measured`, `width` and `probe`) and `measure(window, cx, key)`: use one element's bounds, with the value from the previous frame.
  - `Slots`, `use_slots`, `slot_probe` and `slot_probe_in`: the bounds of any number of numbered elements (used by the `layoutId` highlight in navigation).
- Copies removed: `pressable::{bounds, measure}`, `chart::{probe, Measured, measured, measure}`, `card_canvas::measure`, `nav_layout::{Measured, use_measured, measure, measure_in}`, `schedule_planner::measure`, `focus_mode::measure` and `payment_receipt_printer::measure`. In addition, 51 canvases written directly inside components became `on_bounds` or `write_bounds`.
- It is based on `Measured` in chart (which holds its state in keyed state and redraws only when it changes).

#### 4. The function that moves height from 0 to auto: `layout::auto_height`

- `overlay::auto_height` was moved to `layout`, and the imports of the 11 files that call it were changed. `advanced_data_table::grow`, which did the same thing, was removed (drawer uses `min_h` to keep the padding and border of `box-sizing: border-box`).

#### 5. `layoutId` motion: `layout::animate_bounds` and `glide`

- `nav_layout::{animate_bounds, Glide, glide}` was moved to `layout`.
- The 4 places that moved x, y, width and height with a spring each became `animate_bounds`: the view tabs in Schedule Planner, the row highlight in Model Picker, the highlight of `SegmentedControl` in chart, and the highlight of the selected day in Calendar. The images 900ms after a click are the same before and after.

#### 6. Hover and pressed state, and movement during a drag: `pointer::Pointer`, `Hover` and `follow`

- These are in `src/pointer.rs`.
  - `Pointer` (`new`, `of`, `track`, `track_press`, `hover_listener`, `pick` and `scale`): whether the pointer is over the element, and whether the left button is pressed. Copies removed: `pressable::{Pointer, pointer, track_pointer}`, `showcase::{Pointer, pointer}` and `nav_layout::Press`.
  - `Hover` (`new`, `colors`, `mix` and `listener`): CSS's `:hover` and the transition to it. `nav_layout::Hover` was moved here.
  - `follow(on_move, on_up)`: during a drag, receives pointer movement and release anywhere in the window. Copies removed: `pressable::follow_pointer`, `overlay::track_pointer`, and the canvases in Sheet, Sidebar and Pull To Refresh.
- `Pointer` in showcase also measured the element's size, so the 7 places that use the size (2 in Batch Gesture Tray, 3 in Not Found, Wallet Card and Financial Stats Card) now measure it with `layout::Measured`.
- The `on_up` of `follow` is called only when the left button is released (the same as `pressable::follow_pointer`). `overlay::track_pointer` and the 3 canvases called it when any button was released. A browser's `pointerup` comes when the last button is released, so for a drag started with the left button, the left button alone is closer.
- Hovering, pressing and after release (Button, Floating Action Dock, Batch Gesture Tray and Wallet Card), and the middle of a drag and after release (Pull To Refresh, Drag To Confirm, Notification Stack and Sheet), were captured with `EGPUI_SCRIPT` and are the same before and after. After a hover, Floating Action Dock ends up in one of the same few shapes, varying from run to run, in both the build before and the build after.

#### 7. Round photos: `photo::square_photo`, `picture` and `cut`

- `square_photo` in Avatar Stack (which cuts the center square out of the loaded photo and passes it to `img`; an `img` with `ObjectFit::Cover` rounds the corners of the whole overflowing picture, so it is not cut into a circle) was moved to `src/photo.rs`.
- `image` was moved from dev-dependencies to dependencies, and `RenderImage` is made from BGRA pixels without going through BMP (`photo::picture` and `photo::cut`). gpui uses image 0.25 with its default features, so no crates are added and Cargo.lock does not change.
- Changed to `square_photo`: Avatar Stack, the avatar in Dynamic Island, and `face` in Money Card (when it is a photo's address). `card_canvas::corner_cut` in Cards (the corners of the photos in Stacked Cards and Story Cards) became `photo::cut`. The gallery's images are the same before and after (the gallery passes no photos to Dynamic Island and Money Card).

#### 8. The gallery's layout: `stage` in `examples/gallery/main.rs`

- The Preview area of easyui.site was reproduced (`w-full flex items-center justify-center` inside `relative min-h-[360px] sm:min-h-[440px] p-2 sm:p-8 flex items-center justify-center overflow-hidden`). A page shrinks to the width of its content and sits in the center of the area. In windows narrower than 640px it uses 360px and p-2. Only Morphing Mega Menu goes without `overflow-hidden` (the same as the site). `deferred` popovers have no content mask, so they are not cut off when they go outside the area.
- Wrappers removed on the page side: Reveal Card (item 5 in `docs/porting/cards.md`), FAQ and Prompt Input. Their `w_full` demos had become narrow inside a wrapper that shrank to the width of its content.
- `page()` (the column that stacks several demos vertically) now takes the full width and centers its content (`w_full` and `items_center`). Without a width, the `w_full` demos inside shrink to the width of their content (Activity Feed and Animated File Upload).
- Form's card became `w(448).max_w_full()` (the same width as CSS's `w-full max-w-md`). Inside the `items_center` column, taffy 0.9 laid out the `full_width` button in the card at the width before `max_w` narrows it, and the button stretched outside the card.

### What was not merged

- `chart::follow`: there is no copy that does the same thing (`overlay::SpringValue` is a value moved by a drag, which is a different job).
- Focus functions such as `nav_layout::use_focus`: in the scope of merge-input (the answer of the integrating session).
- The canvases with an empty paint in `data::truncated` and `data::watch_overflow`: in the scope of merge-text and merge-input. They can be changed to `layout::on_bounds`.
- The height motion of Expandable Data Row, Recovery Ledger, Payment Status and Particle Delete: they keep the content in the flow and move between two measured heights. This has a different form from `auto_height`, which moves from 0 to the measured height.
- The highlight in Branching Submenu: it fills the column's width (`left_0` and `right_0`) and moves only its top and height. With `animate_bounds`, x and the width would move too.
- `card_canvas::flag`: it only holds one bool, and has nothing to do with measuring.
- Other places that receive the window's pointer movement (Hanging, `on_pointer_move` in chart, Candlestick Chart, Not Found, Cursor Follower, Morphing Blob and Dependency Trace): unlike `follow`, which receives it only during a drag, they decide hover by comparing with the drawn bounds.
- `canvas_2d::bmp` and `bmp_image` (in the scope of merge-paint): AI Image Reveal and Car Smoke Page Transition make their `RenderImage` with BMP. They can be changed to `photo::picture`.
- Photos in rectangles with rounded corners (the tiles in Circular Orbit and the small attachment picture in Prompt Input): with `ObjectFit::Cover` and `rounded`, as with round photos, the corners are rounded at the corners of the overflowing picture. They are square, so `photo::square_photo` and `rounded` can fix them. They were not changed, being outside the scope of round photos.
- Wrappers on pages that wrap themselves in `div().flex().justify_center()` or similar and whose shape does not change with the new layout (Calendar, Chat, Model Picker and others): they are no longer needed, but were kept.

### Remaining differences

- The gallery's area is 980px wide (the 1200px window minus the 220px list on the left). On easyui.site the area is 904px in a 1272px window. The site's area was set to 980px with JS, the position and width of the demos on 34 pages were measured, and they were compared with the left edge of the demos drawn in the gallery's images (Bar Chart and Live Line Chart at x=106, width 768; FAQ and Expandable Data Row at x=154, width 672; Animated File Upload and Funnel Chart at x=234, width 512; and so on). The 4 pages that did not match (FAQ, Prompt Input, Activity Feed and Animated File Upload), and Form, whose button stretched outside the card, were fixed as described above.
- The bar at the top of the area (the Copy Prompt button) and the area's rounded border are not drawn. The gallery gives the whole page section the area's background color (`#18181B` and `#F1F1F2`).
- Pages made with `page()` stack demos that the site does not have below, so they are taller than the area and are laid out from the top. Each demo sits in the center at the width of its content.
- `square_bmp` in Avatar Stack, whose header merge-paint had changed to be written by `canvas_2d::bmp`, was moved to `photo` in a form that does not go through BMP, so it was removed when that branch was merged in.
- The requests in `docs/porting/buttons.md` (round images) and in items 5 and 9 of `docs/porting/cards.md` were done in this branch. Those documents are the groups' reports, so they were not changed.

## merge-input

Each group had been doing the same things separately: pressing and scrolling with keys, focus handles, scrollbars, text cut with "…", CSS color transitions, and motion that advances one step per draw. These were reduced to one of each in shared modules. The branch is `feat/merge-input` (made from bedeb86 of `feat/easyui-all`, with f3f9fdf and 9e4ecbb merged in along the way, and finally e309425, which contains merge-text, merge-paint and merge-layout).

### What was merged

| Merged into | Visibility | Came from | Applied to |
|---|---|---|---|
| `focus::clicked_by(event, key)` | `pub` | `data::clicked_by`, `nav_layout::is_link_click`, `story_card::follows_link`, and `effect_controls::toggles` in the gallery | `<a href>` (Enter only): the links in Dynamic Island, Breadcrumb, Glass Navbar, Morphing Mega Menu, Story Card, Profile Card, Stacked Cards, TradingView in Candlestick Chart, Book Call Button and Not Found. `type="checkbox"` (Space only): Code Snippet Deck, and "Ambient Glow" in the gallery's Shooting Stars and Rainbow Button |
| `focus::scroll_by_key(scroll, event, own, vertical)` | `pub` | `data::scroll_by_key` | Data Table and AI Response (already), Model Picker's list (`tabIndex={0}`, with Page Up, Page Down and Space) |
| `focus::popover_tab` | `pub(crate)` | `overlay::popover_tab` | Peek Card and Notification Bell (already) |
| `focus::keyed_focus(window, cx, key, tab_stop)` | `pub(crate)` | `nav_layout::use_focus` and `use_tab_stop`, `showcase::tab_stop`, `overlay::tab_stop`, `auth_card::tab_stop`, `data::tab_focus`, `pressable::focus_handle` and `story_card::tab_stop` | The 70 files that called these 8, and 25 files that wrote the same form without making it a function (Chart, Date Picker, form's components, Earnings and others) |
| `scrollbar::Scrollbar`, `watch_overflow` and `WIDTH` | `pub` | `data::Scrollbar`, and `scrollbar_thumb` in Combobox | Data Table, Advanced Data Table, Schedule Planner and Combobox (already), the lists in Spotlight Search, Command Menu and Model Picker, Chat's message list, thread list and horizontal scrolling of code, Prompt Input's model list, and the message list in the gallery's Prompt Input demo (`PromptInputDemo`) |
| `truncate::truncated` and `TruncatedText` | `pub(crate)` | `data::truncated` | Schedule Planner (already), and 84 places (37 files) in other groups with text in a `.truncate()` box |
| `motion::transition_color(window, cx, key, target, tween)` | `pub` | `data::transition_color` | Data Table, Advanced Data Table, AI Response and Schedule Planner (already), Stepper (a copy that split one color into 4 values and moved them) |

- The color and thickness of the scrollbar were measured in Spotlight Search on easyui.site (a content width of 504px in a box 510px wide, track `--bg` #111113, thumb `--border` #29292c). It follows `::-webkit-scrollbar` in `tokens.css` and is the same in every box. It shows only when the box overflows, and as in Chrome it takes 6px from the content's width (for horizontal scrolling, from the box's height). In a list at the edge of a box with rounded corners, the bar is cut by that rounding.
- `Scrollbar` is `pub` because on easyui.site the same CSS also gives a bar to scrolling boxes that users write themselves. The gallery's Prompt Input demo is the conversation screen of the original `PromptInputDemo`, and the scrollbar was put on its message list.
- Text cut with "…": GPUI 0.2.2 keeps using text that does not wrap as laid out at the width it was first measured at (the full width of the row) (`elements/text.rs` line 373), so in a box whose width is decided by flex, the text is cut off without "…" even when the box gets narrower. The earlier `data::truncated` laid it out again at the width from the previous frame, so every use needed an id, and it redrew one frame late each time the width changed. This was made into the element `TruncatedText`, which adds "…" at the actual width after layout and draws it. It needs no id and no redraw. GPUI's `truncate_line` only adds up character widths and does not subtract kerning, so it takes even a line that just fits to be wider than the box and cuts it. The text is therefore cut only when the width of the laid-out line is wider than the box. The images of Schedule Planner were the same as before. The text in the `.truncate()` boxes of other groups also became `TruncatedText` (it gives the same result in boxes of a fixed width, so it was applied to all of them). In the demos the text fits in its box, so the images do not change.
- `scrollbar::watch_overflow` now uses `layout::write_bounds` from merge-layout to redraw when whether the box overflows has changed (this removes one copy of the canvas with an empty paint, and also redraws in the frame that created the state).
- One step per draw: Torque Dial's inertia and Liquid Toggle's stretch took one step per 1/60 second, and now take one step per draw. The other components already took one step per draw, or decided their motion from the time.
- In Torque Dial, the speed went back to 0 every time GPUI sent a move whose position had not changed, and there was no inertia after release (the same in the build before). Moves whose position has not changed are now ignored, so the inertia works.

### What was not merged

- The focus ring's color in `button.rs`: it moves only when the ring appears and not when it disappears, so it is not the same as `transition_color` (which moves both ways). It has the same form as `pressable::css_outline`.
- About 75 files that mix two fixed colors with `mix_css` by a progress value (0 to 1 from `motion::animate`): they only go back and forth between two colors, so the colors are the same as with `transition_color`. Replacing them would not change how they look, so they were left as they are.
- Colors with 3 or more states, and nested transitions (Field, Checkbox and Radio in form, Batch Gesture Tray, Date Picker, Financial Stats Card, Morphing Mega Menu, Lock Input, FAQ and others): they are built so that the color when the target changes midway differs from a CSS transition, and changing them to `transition_color` would change the motion.
- Tab order handling: `on_trigger_key` and `on_search_tab` in Combobox, `tab_in_order` in Origin Dropdown and `tab_out` in Split Button do more than `popover_tab`, such as closing the list on Tab, so they were left as they are. The same goes for the Tab order inside `deferred` in Date Picker and Morphing Mega Menu.
- `effect_controls::focus_handle` in the gallery: the gallery is outside the crate, so it cannot use `keyed_focus`, which is `pub(crate)`. People who use the components do not need `keyed_focus`, so it was not made `pub`.
- The item names with highlighting in Combobox (`StyledText`) and the `AnyElement` cells in Advanced Data Table are not strings, so they cannot be `TruncatedText` and still use GPUI's `truncate()`. The `.truncate()` in `data.rs` is being checked by the data group, so it was not touched.
- `child_id` exists separately in `pressable`, `overlay`, `showcase`, `data` and `vector`. It is outside merge-input's responsibility, so it was left as it is.

### gpui's `test-support`

It was not added to dev-dependencies. The calculations for pressing and dragging are checked by tests of pure functions (`thumb`, `dragged` and `paged` in `scrollbar`).

- It adds 9 crates to Cargo.lock (addr2line, backtrace, gimli, git2 0.20.4, libgit2-sys 0.18.8, libz-sys 1.1.33, object, rustc-demangle and vcpkg; from 712 to 721). libgit2 and zlib are built from C, so CI would take longer on its 3 OSes, but no reason was found for it to fail. CI cannot be run here.
- Cargo's resolver 2 also applies dev-dependencies' features to examples, so `cargo run --example gallery` would also run on GPUI with `test-support`. GPUI with `test-support` redraws dirty windows right away each time it finishes flushing effects (gpui 0.2.2 `app.rs` line 1237). Where something notifies a view while drawing (`scrollbar::watch_overflow` and `layout::write_bounds`), it draws again within one frame, so components that advance one step per draw (Torque Dial, Liquid Toggle and the canvas components) would move at a different speed from users' apps. The gallery could then no longer be used to check looks and motion, so it was not added.
- The `TestPlatform` for tests does not measure text (`NoopTextSystem`), so in components laid out by the size of their text, the positions to press do not match a real window.

### Differences left as they are

- On easyui.site, ⌘K in Command Menu's demo opens the site's search, so Command Menu's scrollbar cannot be seen there. The CSS is the same, so the values measured in Spotlight Search were used.

### Conflicts resolved when merging in

When e309425 was merged in, there were conflicts in 97 places in 72 files. Most were `use` lines and the two lines that make the hover and the focus of the same component.

- `use` lines: starting from the original version, names that either side added were added, and names that either side removed were removed.
- The lines for hover and pressed state became `pointer::Pointer` and `layout::Measured` from merge-layout, and the focus lines became `keyed_focus` (`Pointer` in showcase was removed by merge-layout and `tab_stop` by merge-input, so neither was kept).
- For `truncated` in data.rs, merge-layout had changed the canvas inside to `inset_0`, but with `TruncatedText` the canvas is gone, so merge-input's form was used. The tests in data.rs had been moved to other modules by both sides, so the whole test module was removed.
- For the gallery's Prompt Input, the outer wrapper that merge-layout removed was removed, and the message list's scrollbar was kept.
