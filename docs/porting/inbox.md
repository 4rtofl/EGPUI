<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group inbox

Of the components added in EasyUI's commit `7b8ea60`, the 3 components Waitlist Card, Inbox Pulse and Crystal Prompt were built with GPUI 0.3.0 (branch `feat/inbox`). All 3 have text input, so they are an `Entity` (`Render`). The gallery pages have the same content as the demos that run on easyui.site's component pages (`demos/items/<slug>.demo.tsx`).

| Component | Files | Main types |
|---|---|---|
| Waitlist Card | `src/waitlist_card.rs` | `WaitlistCard`, `WaitlistCardTheme`, `WaitlistFormValues` |
| Inbox Pulse | `src/inbox_pulse/` (`mod.rs`, `data.rs`, `dial.rs`) | `InboxPulse`, `InboxPulseLayout`, `InboxPulseViewData`, and the types of its content (`InboxHourMetric`, `InboxWaitingThread`, `InboxSavedDay`, `InboxCommandAction`, `InboxAutomationItem` and others) |
| Crystal Prompt | `src/crystal_prompt/` (`mod.rs`, `crystals.rs`) | `CrystalPrompt`, `CrystalPromptModel`, `CrystalPromptPalette`, `CrystalPromptTheme`, `CrystalPromptSubmit` |

## Differences from EasyUI

Common to all 3:

- The letter spacing of easyui.site's `body` (-0.011em) is not applied. Text is a little wider (Crystal Prompt's "Auto" button is about 72.5px, against the demo's width of 71.8px).
- Buttons are clicked when Enter is released (in a browser, when it is pressed).
- `className`, `aria-*`, `role` and the handling of `prefers-reduced-motion` are left out.

### Waitlist Card

- The Promise of `onSubmit` is a `Task<Result<()>>`. When it ends in an error, "Something went wrong. Please try again." appears.
- The strap and the ribbon are drawn from paths. The ribbon's `drop-shadow` is an image of the blurred ribbon. While the ribbon turns by 0.6°, the shadow does not move.
- The submit button's `scale` was copied by changing the size of the background and the size of the text.

### Inbox Pulse

- The 24-hour circular chart is drawn in a `canvas`, and the hour under the pointer is found from the angle.
- The 2 cards are side by side when the component is 580px wide or more. The width is measured when it is drawn, so in a narrow place they are side by side for the first frame only.
- When the parent holds `automations`, it passes them with `set_automations`.
- A row's `title` is shown in EGPUI's tooltip in place of the browser's.

### Crystal Prompt

- The component holds the text. The parent reads it with `value`, writes it with `set_value` and receives changes with `on_change` (a form in which the parent holds `value` was not made). `listening` and `model` can be held by the parent or left to the component.
- `onSubmit` returns a `Task<Result<()>>`. When it ends in an error, the text and the attachments come back to the field.
- Attachments are held as file paths, and their type is decided from the extension. The file dialog cannot filter by `accept`, so files that do not match are refused after they are chosen. Copied files can be attached by pasting. Images that are not files, such as screenshots, cannot be attached because they have no path.
- The squares of the grid are drawn as quads. GPUI aligns the edges of a quad to the screen's pixels, so an edge that lies partway through a pixel is drawn by overlaying a faint quad.
- `backdrop-blur-*` is left out. The backgrounds of the buttons and the attachment chips let 5 to 15% of what is behind them through. Under them is laid the color of the grid below, averaged over the upper half and over the lower half.
- The model list's `scale` (0.97) is left out; only the opacity and the vertical movement were copied.
- Pressing Tab in the model list closes the list and moves on to the next element. In EasyUI, the focus moves into the list as it closes, and disappears with the list.
- When the input field goes over `maxHeight`, it scrolls without showing a scrollbar (because `TextInput` has no scrollbar).

## Suggestions for the shared parts

These are points that were left unchanged.

- The doc of `Tween::ease_in_out` says that a transition with only a `duration` is `easeInOut`. When Waitlist Card's motion was measured frame by frame on easyui.site, transitions with only a `duration` moved with `easeOut`. These 3 components use `Easing::EASE_OUT`.
- lucide icons that are not in `IconName` are written as paths inside the components. They are `AlarmClock`, `Calendar`, `Flame`, `Pencil` and `TextAlignStart` (Inbox Pulse), and `Mic`, `MicOff`, `FileCodeCorner` and `FileSpreadsheet` (Crystal Prompt).
- The shape of `Zap` has changed in the version of lucide that easyui.site uses. `IconName::Zap` is the earlier shape.
- `prompt_input`, `animated_file_upload` and `crystal_prompt` each have their own `accept` check and file size display.
- Prompt Input's doc says that GPUI's clipboard does not pass files. GPUI 0.3.0 passes paths with `ClipboardEntry::ExternalPaths`, so pasting can be added in the same way as in Crystal Prompt.
- There is no function that draws an underline away from the text (`underline-offset-*`), so it is drawn by `underlined` in `waitlist_card.rs`.
- GPUI also paints shadows inside the element, so in an element with a half-transparent background or with `opacity` applied, the inside gets darker. In Crystal Prompt's disabled state, the shadows were drawn only outside, with `outer_shadows`. Prompt Input's `PromptFrame` also uses shadows and `opacity` together in its disabled state, so the same should happen there (not looked at in an image).
- `on_hover` is called as if the pointer had left when a key is pressed (GPUI 0.3.0). Components that keep the hover while text is typed set `hover_listener_mode(HoverListenerMode::InputModalityIndependent)`.

What was noticed in `shot.rs` (not fixed, as instructed):

- While the steps are running, a component's timers and the continuation of a `cx.spawn` sometimes do not run. When a timer firing every 500ms was run on Crystal Prompt's page, it did not run even once until the 4.7 seconds of steps ended (debug build, load average 15 to 24). In `wait`, when drawing 1 frame takes longer than 1 frame of the screen (8.3ms), the next waiting time becomes 0. GPUI's `timer(0)` finishes at once, so the main thread has no time to run other tasks. This means that checking with `EGPUI_SCRIPT="wait 5000"` does not go through what happens after a timer either. It should work if a short time (such as 1ms) is waited on every frame even when drawing is late.
- `key enter` is sent with GPUI's `dispatch_keystroke`. This function also puts a newline character into the input field unless the component stops the key's propagation, so a newline can remain in a multi-line field that submits with Enter. With real key input on macOS, Enter arrives as a command and not as a character, so no newline should be put in (this is only from reading GPUI's source; it was not tried with a real key).

## What was checked

- The 4 commands of "Checking" in `AGENTS.md` pass.
- The gallery pages of the 3 components were run with `EGPUI_SCRIPT="wait 5000"`, and it was seen that they do not crash and that there is no panic in the logs.
- Images of the dark theme and the light theme, and images after presses, hovers and key operation, were captured and compared with easyui.site's demos in size, color and spacing.
- Crystal Prompt's grid matches the result of running the original `drawCrystalField` in JavaScript in the number of squares, their sizes and the totals of their colors (kept as a test).
- For Inbox Pulse's switch, and for the motion in which the waiting-time bars grow from 0, the shapes partway through were also looked at in images.
- States that do not appear in the demo were captured by temporarily rewriting the gallery page, which was then restored. For Crystal Prompt, these are attachments, the limit error, long text, `streaming`, `disabled`, `palette`, `theme`, `paused`, and the overlay when files are dragged over it.
- Crystal Prompt's pasting (text and files), Escape, the return of the text and attachments when sending fails, and the disappearance of the error after 4 seconds were confirmed with temporary tests, which were then deleted.

## What was not checked

- Dragging files over from Finder and dropping them, and the file dialog. Neither can be tried without showing the window on the screen.
- The dimensions when the window is narrower than 640px (the gallery's window is 1200px).
- Enter while converting with Japanese input (IME).
- The tooltip of Inbox Pulse's rows.
