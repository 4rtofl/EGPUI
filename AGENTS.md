<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Rules for agents (EGPUI)

What agents (Claude Code, Codex and others) follow when they work on EGPUI. `CLAUDE.md` only loads this file.

## What is built

[EasyUI](https://easyui.site)'s components, rebuilt with GPUI 0.3.0 (`gpui` on crates.io; the gallery opens its window with `gpui_platform`). The original source is EasyUI's commit `7b8ea60`, cloned at `/Users/totosuki/Project/EGPUI-easyui-source-7b8ea60`. Only read it: run no command there.

| To read | Where |
|---|---|
| A component's source | `src/components/ui/<Name>.tsx` (each component's files are in `files` of `registry.json`) |
| Props, features and descriptions | `src/components/registry/details/<slug>.ts` |
| The demo that runs on the component's page on easyui.site | `src/components/docs/detail/demos/items/<slug>.demo.tsx`. When it only returns `INLINE_DEMO_COMPONENTS`, the `docs/detail/demos/<slug>.demo.tsx` that `docs/detail/inline-demo-registry.tsx` points to |
| The small picture in the list of components | `src/components/registry/previews/items/<slug>.tsx` (most are mock-ups that do not use the component, so do not take them as the gallery's demo) |
| Shared parts | `src/lib/` (`chart-primitives.tsx`, `AccessibleDialog.tsx`, `dashboard-chart-utils.ts`, `motion-tokens.ts`) |
| Colors and corner radii | `src/styles/tokens.css` and the `@theme` of `src/styles/index.css` (already in EGPUI's `Theme`) |

Copy the values of the original code as they are: props and their defaults, variants, sizes, states, colors, spacing, corner radii, shadows, and the springs, durations and delays of animations. The look to match is easyui.site's dark theme (`.dark`); `Theme::light()` switches to the light one.

## Language

Write everything in the repository in English: documents, reports, the docs and comments in the code, and the gallery. Japanese stays only as data (the `ja-JP` locale of Candlestick Chart, the strings of a test).

## Places and names

- One module per component: `src/<the slug in snake_case>.rs` (`src/smooth_accordion.rs` for `smooth-accordion`). When it does not fit in one file, `src/<name>/mod.rs` and files under it
- Add `pub mod <name>;` to the components' section of `src/lib.rs` at its alphabetical place, and the main types to the `pub use` section below
- Shared parts that only the components of your own group use (a chart's axes, the base of a dialog) go into a module of the group (such as `src/chart.rs`). First see whether the existing `motion`, `icon`, `theme` and `tailwind` are enough
- Gallery: write `pub fn build(window: &mut Window, cx: &mut App) -> AnyView` in `examples/gallery/pages/<name>.rs`, and add the `mod` line and the entry of `PAGES` to `examples/gallery/pages/mod.rs` at their alphabetical places. Its content is the same as the demo that runs on the component's page on easyui.site (`demos/items/<slug>.demo.tsx`)
- `cargo run --example gallery -- <slug>` opens at that component's page
- Every new file starts with its copyright and license ("Copyright and license" in `CONTRIBUTING.md`). A component and its gallery page also name EasyUI's author and MIT

## The form of the API

- `Name::new(id)`, and builder methods named after React's props in snake_case. The defaults are React's
- Choices (variant, tone, size) are `#[non_exhaustive]` enums
- Callbacks are `on_<name>(impl Fn(&<what it hands over>, &mut Window, &mut App) + 'static)`
- children (ReactNode) are taken as `impl IntoElement` and kept as `AnyElement`
- State the parent holds (whether it is open, the value picked) comes in as props. State only the component has (hover, being on its way to closed) is kept in `window.use_keyed_state`, under a key made from the component's id. A component that needs focus or text input is an `Entity` (`Render`)
- Colors come from `cx.theme()`. Tailwind's named colors (`rose-500`) are `egpui::tailwind::ROSE_500`. `dark:` is a branch on `theme.is_dark()`. `bg-[var(--surface)]` and `bg-surface` are `theme.surface` (EasyUI's `tailwind.config.js` is not used, so `bg-surface` and the like have no color on easyui.site; use the Theme's color, as was meant)
- Corner radii are the `rounded*()` of `Theme`. In EasyUI, `rounded` is 4px, `rounded-sm` 8.4px, `rounded-md` 11.2px, `rounded-lg` 14px, `rounded-xl` 19.6px and `rounded-2xl` 25.2px (measured on easyui.site on 2026-12-13; they differ from Tailwind's defaults). A value such as `rounded-[10px]` stays that many px
- Typefaces are `theme.font_sans` (Geist) and `theme.font_mono` (JetBrains Mono). The gallery's outermost element sets `font_sans`
- Icons are `Icon::new(IconName::…)`. The docs of `src/icon_names.rs` tell which `IconName` a lucide-react name is (`Loader2` is `LoaderCircle`). GPUI's svg does not take its parent's text color, so always give `.color()`. `strokeWidth` is `.stroke_width()`
- Animations are `egpui::motion`
  - A value that moves when the state changes (framer-motion's `animate`): `motion::animate(window, cx, key, target, Spring::SNAPPY)`. With an `initial`, `motion::animate_from`
  - `AnimatePresence`: `motion::presence`
  - A motion that repeats, or that runs only when the element first appears: GPUI's `with_animation(id, Spring::….animation() or Tween::new(…).animation(), |element, delta| …)`. `repeat: Infinity` is `.repeat()`
  - The names of `motion-tokens.ts` are `Spring::GENTLE`, `Tween::EASE_SOFT` and so on. Keep a transition's values (stiffness, damping, mass, duration, ease, delay) as in the original
  - Interpolate values with `motion::lerp` and colors with `motion::mix`

## What GPUI 0.3.0 lacks, and what to do instead

| CSS or browser feature | Instead |
|---|---|
| A div's `transform` (translate, scale, rotate) | For translate, move `left` and `top` of a `relative()` or `absolute()` element, or its margin. For scale, animate the width and height (and the text size) around the center, or use opacity. For rotate, use `Icon::rotate` (svg only), or draw the turned points in a `canvas` |
| `filter: blur`, `backdrop-filter` | A glow is `theme::gaussian_shadow` (pass the r of `filter: blur(r)` as it is). Frosted glass is a translucent background |
| `box-shadow`, `shadow-*` | Pass CSS's numbers as they are to `theme::shadow(x, y, blur, spread, color)` (GPUI's `blur_radius` is the standard deviation, and CSS takes half of its blur as the standard deviation, so the function passes on half). Tailwind's `shadow-*` are `.tw_shadow_*()`. GPUI's `.shadow_*()`, and a `BoxShadow { .. }` with CSS's numbers, blur twice as much: do not use them. GPUI's shadow also fills the inside of the element, so draw `ring-*` with `focus::outline`. An `inset` shadow can be drawn with `inset: true` of `BoxShadow` |
| `outline`, `ring-*`, `focus-visible:*` | `focus::outline`, `focus_visible` and `focus_ring`. GPUI places absolute children from the inside of the border, so use `focus::outline_with_border` on a box with a border |
| `position: absolute` (without `top` and `left`) | Without `.flex()`, a GPUI div stacks its children as blocks, and puts an absolute child without `top` and `left` after the child before it. An absolute child without an inset is also placed inside its parent's padding (`.absolute().size_full()` is off by the padding and sticks out). Add `top_0()`, `left_0()`, `inset_0()` and so on |
| Text in a flex row (without `min-w-0`) | Asked for its min-content width, GPUI's text gives the width of its one unwrapped line, so it does not shrink: it overflows and squeezes the elements next to it. Give the text's element `min_w_0()`, and the dot or icon next to it `flex_none()` |
| A child over a border (a count badge, for example) | GPUI draws a border after the children, so the border's line crosses the child. Make it a sibling outside the bordered element, laid on top |
| Cutting corners with `overflow-hidden` and `rounded-*` | GPUI's `overflow_hidden()` cuts to a rectangle, not along the rounded corners. Give the child that reaches the corners the same radius, or keep the child inside |
| A color with `opacity` | `Hsla::opacity(f)` multiplies the current alpha by `f`. `c.opacity(c.a * t)` applies the alpha twice: write `c.opacity(t)` |
| `grid-rows-*` (`minmax(0, 1fr)`) in a grid without a set height | The rows of GPUI's `grid_rows(n)` become 0 high when the grid's height is not set, and their contents overlap. Make the rows a flex column, or give the grid a height |
| The proportions of `grid-cols-*` (`minmax(0, 1fr)`) | Copied as flex with a basis of 0, each column's horizontal padding is added to its basis and the proportions are off. Put the cell in a column box without padding, and the padding inside it |
| A value moved by framer-motion's spring | Move it with `motion::WithMotion::with_motion(id, spring, animator)` and take the spring's value in the animator (GPUI 0.3.0's `with_animation` works even when the easing leaves 0 to 1) |
| Light or a gradient drawn by laying translucent paths over each other | GPUI 0.2.2 drew paths into an 8-bit intermediate texture, so the hue shifted where they overlapped, and today's components paint each pixel only once (rings side by side, each without the circle inside it). 0.3.0 draws paths directly. To overlap them as the original does, check the colors in a picture |
| Rows or text that wrap inside a `max-w-*` | taffy 0.9 lays out the children of a flex element without a set width at the width before `max_w` narrows it, and keeps using the heights it found. Give the outer element a width, or put `max_w` on a block div and make the flex inside it `w_full` |
| Gradients of three or more colors, radial gradients | `gpui::linear_gradient` takes two colors: draw with divs laid over each other, or a `canvas` |
| A `<canvas>`'s 2D and WebGL | Draw in the paint of `gpui::canvas` with `window.paint_quad` and `window.paint_path` (`gpui::PathBuilder`), every frame with `window.request_animation_frame()` |
| `letter-spacing`, `mix-blend-mode`, `clip-path`, `mask` | Not there. Make it look close |
| The ends and corners of a path's line (`stroke-linecap`, `stroke-linejoin`) | `PathBuilder`'s `PathStyle::Stroke(StrokeOptions { line_cap, line_join, .. })`. `LineCap` and `LineJoin` are in `gpui` |
| `role`, `aria-*`, screen readers | `div`'s `role()`, `aria_label()` and so on (`accesskit`). Today's components do not set them |
| `-webkit-font-smoothing: antialiased` (text not thickened) | Not there. On macOS, GPUI 0.3.0 draws lines thicker the lighter the text's color is. It cannot be turned off for one component; setting the whole app's `AppleFontSmoothing` to 0 turns it off. Left as it is, text is thicker than with EasyUI's `antialiased` |
| The vertical position of glyphs (finer than 1px) | GPUI 0.3.0 draws glyphs at a vertical position rounded to 1px (0.2.2 to 1/4px on macOS). A glyph can sit up to 1px (0.5pt) lower |
| Scroll offsets, the clipboard | `ScrollHandle`, `cx.write_to_clipboard` |

For whatever was replaced, add a "Differences from EasyUI" section at the end of the component's module docs, and list what was replaced with what.

## Text input

A component that needs text input uses `TextInput` of `text_input`. Fields of one digit each are `OTPInput` of `otp_input`. Do not write text input again inside a component.

## Checking

This Mac has no Xcode, so add `--features gpui_platform/runtime_shaders` (the CI's macOS passes without it). It has neither pipx nor libmagic, so run `reuse` with uv and the libmagic of `pylibmagic`.

```sh
cargo fmt --all
cargo clippy --all-targets --locked --features gpui_platform/runtime_shaders -- -D warnings
cargo test --locked --features gpui_platform/runtime_shaders
cargo build --example gallery --features gpui_platform/runtime_shaders
uvx --from reuse==6.3.0 --with pylibmagic python -c 'import pylibmagic; from reuse.cli.main import main; main()' lint
```

- For each component made, run `EGPUI_SCRIPT="wait 5000" ./target/debug/examples/gallery <slug>` for its 5 seconds, and check that it ends without crashing and that the log has no panic. Started with neither `EGPUI_SCRIPT` nor `EGPUI_SHOT`, the window comes to the front and gets in the way of whoever is working on this Mac
- Check the look by writing a picture of the window with `EGPUI_THEME=dark EGPUI_SHOT=<picture>.png ./target/debug/examples/gallery <slug>` (`examples/gallery/shot.rs`; it needs no permission to record the screen). With `EGPUI_SHOT` or `EGPUI_SCRIPT`, the window is not shown on the screen and takes no keyboard input, so work on this Mac can go on while it runs (also when it presses before the picture). The picture is drawn by GPUI's `Window::render_to_image`, not taken from the screen. It is twice the size, in sRGB. A runtime_shaders build is slow in its first frames, so the wait (`EGPUI_SHOT_DELAY_MS`) is 4000 by default
- For the middle of a motion after a press, press and take pictures at set times with `EGPUI_SCRIPT`. Example: `EGPUI_SCRIPT="wait 3000; click 486 194; wait 120; shot a.png; key tab; wait 400; shot b.png"`. The steps are `wait <ms>`; `at <ms>` (waits until `ms` after the script began; a `shot` takes about 20ms and delays the `wait` after it by as much, so use `at` for several pictures at matching times); `move`; `down`; `up`; `click <x> <y>` (moves, waits 50ms, presses, waits 80ms and releases); `key <key>` (`tab`, `enter`, `shift-tab` and so on); and `shot <picture>` (it shows the state at the time it is written in the script; the PNG is written on another thread). Coordinates are in pt from the top left of the window's content (half the picture's px). Pictures of the middle of a motion (100 to 200ms after the press) differ from run to run (seen while other groups' builds held the load average at 5 to 7). Compare the settled state after 300ms or more, and take several pictures of a state in between. The time from the press to the picture shifts with each start, so to compare the curve of a motion it is surer to log the component's values and times for the moment, and set them beside values read from the demo in `requestAnimationFrame` (the demo starts moving 10 to 17ms after the click, on the next frame)
- GPUI draws a window only while the screen's display link runs, and does not for a window that is not on the screen. So the gallery draws a frame itself whenever GPUI has drawn none within one frame of the screen (1/120 of a second on this Mac), and draws once more right before a picture (with `EGPUI_SHOT` and with `EGPUI_SCRIPT`)
- What the original steps once per `requestAnimationFrame` (components on a canvas, for example) steps once per draw in GPUI too. Chrome on this Mac draws about 120 times a second, so the demo also runs at that speed
- When the original code does not tell how something looks or moves, you may open `https://easyui.site/components/<slug>` in Chrome (Claude in Chrome) and look. Close the tab you opened
- Write tests only for calculations that could break without anyone noticing (coordinates, interpolation, arrangement)

## Commits

- One commit per component. The title is a Japanese sentence that ends in a verb, such as 「<EasyUI's name> を作る」, and the body is 1 or 2 lines. End with a `Co-Authored-By: Claude …` trailer
- Do not push. Do not open a pull request
- Do not change files of another group's components. In shared files (`src/lib.rs`, `examples/gallery/pages/mod.rs`), only add your own lines
- When you want a change in the shared parts (`motion`, `icon`, `icon_names`, `theme`, `tailwind`, `assets`, `button`, the gallery's `main.rs`), do not make it: write it in the group's report. The integrator makes it
- Write the group's report in `docs/porting/<group>.md` and commit it. For each component, give the names of the types made and its "Differences from EasyUI"
