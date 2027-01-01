<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group cards-2

The 4 components added by EasyUI's update (commit `bffca39` → `7b8ea60`) have been built with GPUI 0.3.0. There is one commit for each component (branch `feat/cards-2`).

| Component | Types | Module |
|---|---|---|
| Before After Slider | `BeforeAfterSlider`, `BeforeAfterImage` and `BeforeAfterSliderOrientation` | `src/before_after_slider.rs` |
| Wave Slider | `WaveSlider` (alias `WakeSlider`) | `src/wave_slider.rs` |
| Developer Card | `DeveloperCard` and `DeveloperCardTheme` | `src/developer_card.rs` |
| Lookbook Folder | `LookbookFolder` | `src/lookbook_folder/mod.rs` and `src/lookbook_folder/art.rs` |

## Differences from EasyUI

The differences common to all 4 are that `className` is not offered, that `prefers-reduced-motion` is not followed (GPUI has no such setting), and that `aria-*` is not set.

### Before After Slider

- For the images' `imageClassName`, the 3 filters the demo uses (`brightness`, `contrast` and `saturate`) became methods of `BeforeAfterImage`. GPUI has no `filter`, so the pixels of the loaded image are computed once on a background thread, and the image is shown when that is done.
- The labels' `backdrop-blur-md` is not drawn. Their half-transparent black is laid over the image, which is not blurred.
- The `ring-1` around the image is not drawn. It is not visible on easyui.site either, as the inline `box-shadow` replaces it.

### Wave Slider

- A bar stretched by the wave is drawn with the corner radius of its stretched height. `scaleY` also stretches the half circles at the ends vertically, but here they stay half circles.
- To turn the wave off, use `wake(0.)`.

### Developer Card

- The portrait is EasyUI's SVG made into an image of the size in pixels at which it is shown, and cut to a circle.
- `whileTap` shrinks the button's background, text and icon toward the center.
- `liveClock` is the local time on Unix (macOS and Linux), and UTC elsewhere.
- The `ring-1` around the card is not drawn (for the same reason as in Before After Slider).

### Lookbook Folder

- The cover, the back folder and the ruled page have their CSS gradients, blurs and shadows rewritten as SVG, which is made into images on a background thread, once for each size. Until the images are ready (less than 1 second from the first frame), the folder is not shown.
- While the cover turns, its image is divided into vertical strips 4px wide, each drawn at the height given by `rotateY` and `perspective: 1400px`. While it rests tilted on hover, one image computed pixel by pixel is used, because with the strips a step of 1 pixel was visible on the top edge.
- The text on the cover is moved and shrunk letter by letter together with the cover. The letters are not squeezed in width alone. No text is drawn on the cover once it is turned over.
- The `backdrop-filter: blur(9px)` that shows through the closed cover tilts together with the cover.
- The sizes are only those of `sm:` (640px wide or more).
- The close button is a Tab stop only while the folder is open. In EasyUI, it is a stop even while it cannot be seen.
- The text of the message cannot be selected (`select-text`).

## What was checked

- The 4 commands under "Checking" in `AGENTS.md` pass.
- For all 4, the gallery's page ran for 5 seconds and ended without a crash, and the log has no panic.
- The dark theme and the light theme, and the state after hover, press, drag, the Tab ring and key operations, were checked in images, and the sizes, colors and spacing were compared with easyui.site's demos. The remaining differences are the weight of the text and the darkness of the edges of slanted lines.
- Props that the demos do not use (vertical orientation, long text, `default_open`, `open` held by the parent, `child` and `signature`, narrow widths and so on) were checked by temporarily rewriting the gallery's pages, which were then put back.
- The double click of Before After Slider and the clipboard of Developer Card were checked with tests. This is because `EGPUI_SCRIPT` can only send clicks whose `clickCount` is 1, and pressing in the gallery overwrites the Mac's clipboard.

## What was not checked

- Comparison with the demos' motion: the Chrome that was used has `prefers-reduced-motion: reduce`, so the banner and `whileTap` of Developer Card and the turning of Lookbook Folder's cover did not move in the demos. The springs and times are the values of the original source.
- The images in the middle of the motions of Before After Slider, Wave Slider and Developer Card were captured with the `shot.rs` from before `b76285a` (which captures 50 to 75ms after the time written).
- The look of `disabled` in Wave Slider, and the page that Developer Card's `hire_href` opens and its focus ring.
- Display on anything other than macOS.

## Suggestions for the shared parts

- **`examples/gallery/shot.rs`**: when drawing one frame takes longer than one frame of the screen (1/120 of a second), work in `cx.spawn` does not advance during `wait`. `next.saturating_duration_since(now)` becomes 0, and GPUI's `timer` returns without waiting when given 0, so the main thread does not move on to other work. At a load average of 11, the images of Lookbook Folder were ready in 0.3 seconds, but were not shown until `wait 4000` ended. Making the wait at least 1ms is expected to fix it, but this has not been tried. Until then, taking a `shot` once in the middle of the steps made them appear in the images after it.
- **`examples/gallery/shot.rs`**: when the steps have no `move`, the real mouse's position at that moment can cause a hover. To capture the form without hover, first move out of the component, as with `move 5 700`.
- **`examples/gallery/shot.rs`**: with a step that sends a click whose `clickCount` is 2, double clicks could be checked in the gallery.
- **Local time**: the same code that calls `localtime_r` is in `calendar.rs`, `money_card/format.rs` and `developer_card.rs`. It could be merged into one function.
- **`text.rs`**: making `break_lines` `pub(crate)` would allow the `wrap` of `lookbook_folder` (the line wrapping of text drawn letter by letter) to be removed.
- **`canvas_2d::svg_image`**: with a form that takes a `SvgRenderer` instead of `&App`, an SVG could be made into an image on a background thread. For now, the same code is in `draw` of `lookbook_folder/art.rs`.
