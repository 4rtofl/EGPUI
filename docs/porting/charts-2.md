<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group charts-2

The 3 chart components added in EasyUI's `7b8ea60` were built on the branch `feat/charts-2`. There is one commit for each component (not pushed). `b76285a`, which fixed the gallery's capturing, has also been merged in at the request of the integration session (`ebe3bd5`).

## Components

The components' types are `pub use`d directly under `egpui`. The same "Differences from EasyUI" are written in English at the end of each module's doc.

### Context Meter (`context-meter`)

- Types: `ContextMeter`, `ContextMeterBreakdownItem` and `ContextMeterThresholds` (`src/context_meter.rs`)
- Differences from EasyUI
  - The card's `ring-1` is not drawn. The inline `boxShadow` overrides it, so it is not visible on easyui.site either
  - The number's letter spacing (-0.035em) was copied with `text::TrackedText`. The `items-baseline` of its row is aligned with the margins of `text::baseline_margins`
  - A segment under the pointer is made 1.3 times as high, with ends rounded by half the new height. CSS's `scaleY` stretches the original rounding vertically, so its ends come out slightly flatter
  - For the Compact button's `active:scale-[0.96]`, the background, ring, icon and text are drawn at 0.96 times their size. It switches at once, as on easyui.site
  - `role="progressbar"`, `aria-*`, the text for screen readers and `className` were left out
  - `prefers-reduced-motion` is not read. The motion is turned off with `ContextMeter::animated`

### Dot Matrix Chart (`dot-matrix-chart`)

- Types: `DotMatrixChart`, `DotMatrixEvent`, `DotMatrixPoint`, `DotMatrixSample` and `DotMatrixTheme` (`src/dot_matrix_chart.rs`)
- Differences from EasyUI
  - The dots are drawn, with the same calculation as the original `<canvas>`, into an image at the window's scale factor, which is reused until they change. This is because GPUI's `paint_quad` rounds positions and sizes to the screen's pixels, which would leave the dots in a few different sizes
  - An event's `hour` and `x` became one `x`. `data` is 2 methods: `data` for a single series, and `ranges` for one series per range. Colors are `Hsla`, and their alpha is not used (EasyUI does not use the alpha of a hex color either)
  - `theme="auto"` follows EGPUI's `Theme`. A change of theme is drawn at once, without `transition-colors duration-200`
  - Arrow keys pressed with Ctrl, Alt or Cmd are not taken by the component and are passed to the outer element. EasyUI moves the marker in this case too
  - Touch is treated the same as the mouse. EasyUI clears the marker's hover when the finger is lifted
  - The card's `ring-1` (not visible on easyui.site either), `role`, `aria-label` and `className` were left out

### Stacked Area Chart (`stacked-area-chart`)

- Types: `StackedAreaChart`, `StackedAreaSeries`, `StackedAreaPoint`, `StackedAreaRange`, `StackedAreaPin` and `StackedAreaMarker` (`src/stacked_area_chart.rs`). The demo's data are `StackedAreaChart::default_series()` and `default_ranges()`
- Differences from EasyUI
  - A pin has its left edge on the line. The original class is `-translate-x-1/2`, which would center it, but framer-motion's `transform` overrides it, so on easyui.site too the left edge is on the line
  - The list of values and the tooltip have no `backdrop-blur-sm` (their background is 95% opaque)
  - The enlarged picture of a pin receives the pointer in its original 24px area
  - Arrow keys pressed with Ctrl, Alt or Cmd are not taken by the component and are passed to the outer element. EasyUI moves the crosshair in this case too
  - In place of `areaClassName`, there is `StackedAreaSeries::area_colors`, which takes the colors for the light theme and the dark theme. A range's `label` and a pin's `seriesKeys` were left out, as EasyUI does not read them
  - A change of theme is drawn at once, without `transition-colors duration-200`
  - `sm:` applies when the window is 640px wide or more
  - The card's `ring-1` (not visible on easyui.site either), `role`, `aria-*`, `ariaLabel` and `className` were left out. `prefers-reduced-motion` is not read
- Opaque areas are painted in order from the top one, each down to 1px below the edge of the area under it, so that they overlap. This is because painting adjacent areas separately mixed the background color into the pixels on their boundary, and a dark line was visible (it is not visible on easyui.site)

## Suggestions for the shared parts

None of these have been fixed. They are handled inside the components.

- `chart::to_fixed` and `animated_number::to_fixed` round by looking at the decimal notation, so their result can differ from JavaScript's `toFixed` (with 1.45 to 1 decimal place, JavaScript gives `1.4`). Context Meter and Dot Matrix Chart round with `context_meter::one_decimal`, and Stacked Area Chart with `two_decimals`
- When `PathIcon` draws lines in a half-transparent color, the round ends of the lines are painted twice and become darker. The "+" and "×" of Stacked Area Chart's chips are painted as one `Mesh`. Also, the view box is fixed at 24, so icons of 16 or 12 need their paths passed enlarged
- `chart::Baseline` has nothing that corresponds to `middle` and `top` of the canvas's `textBaseline`
- `chart::focus_outlines` always draws the page's common outline as well. It cannot be used in components that remove that outline with `focus-visible:outline-none`, so `focus::outline` was used directly
- There is no shared function that draws an inner ring (`ring-inset`)
- The `click` of `EGPUI_SCRIPT` always arrives as the first click, so double clicks cannot be tried

## What was checked

- The 4 commands under "Checking" in `AGENTS.md` pass
- The 3 pages, run with `EGPUI_SCRIPT="wait 5000"`, end without a crash, and nothing is written to the log
- With images of the dark theme and the light theme set beside easyui.site's demos, the sizes, colors and spacing are the same
- The images after operations are the same as the demos'
  - Context Meter: hover, click, Tab and Compact
  - Dot Matrix Chart: hover, pinning the marker, drag, Tab, arrows, Escape, and the form with a heading and ranges
  - Stacked Area Chart: hover on the plot and the pins, clicking a pin, switching ranges, chips and the switch, the Tab ring, arrows, and the form given `smooth`, `legend_order`, `format_value` and `following_label`. For the form where the parent holds the range and the hidden series, that the callbacks arrive and the display changes
- The motions of Stacked Area Chart (the list of values, the tooltip and the pins entering and leaving, the background of the range selection, the switch's thumb) were written to the log and set beside the values read from the demo at every frame, and they are the same except for a shift of 1 to 2 frames at the start

The demo's letter spacing (`-0.011em` on the body) is not applied, following EGPUI's rule. Text is wider than the demo's by that amount.

## What was not checked

- The double click of Dot Matrix Chart (it cannot be sent with the gallery's steps)
- The values in the middle of Context Meter's motions. The forms at rest were compared with the demo, but the values in the middle were not compared through the log
- Touch operation, and the look on anything other than macOS
- Setting the pin given a photo (`StackedAreaPin::avatar`) and the form for a window less than 640px wide of Stacked Area Chart beside the demo's images. They were captured in the gallery, and were seen to have the sizes and layout that the values of the original classes give
- The values in the middle of the color change of Dot Matrix Chart's range buttons
