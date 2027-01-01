<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group buttons

The 21 components of group buttons were built by copying EasyUI's values (props and defaults, variants, sizes, states, colors, spacing, corner radii, shadows and animations). For each component, a gallery page was made with the same content as the demo in EasyUI's docs (`docs/detail/demos/items/<slug>.demo.tsx`, or `docs/detail/demos/<slug>.demo.tsx` for the inline ones).

After that, keyboard operation and the focus rings were made the same as EasyUI's (section "Keyboard and focus"). The shared parts (`focus`, `motion`, `tailwind`, `theme`, `icon`, `button`, `lib.rs`, and the gallery's `main.rs` and `pages/mod.rs`) were not changed at this stage.

## Requests for the integrator

### 1. Add 7 Lucide icons to `IconName`

The following 7 icons, which Morphing Icon's demo (`morphing-icon.demo.tsx`) uses, are not in `src/icon_names.rs`. The gallery's `examples/gallery/pages/morphing_icon.rs` uses the closest existing icons in their place. Once they are added, please put the original names back in that page's `ACTIONS` and in the CTA's icon.

| Icon in the demo | Icon used in its place in the gallery |
|---|---|
| `Bookmark` | `Save` |
| `BookmarkCheck` | `Check` |
| `Volume2` | `Music` |
| `VolumeX` | `X` |
| `Sun` | `Sparkles` |
| `Moon` | `Clock` |
| `Play` | `Film` |

`Pause`, `Lock` and `Unlock` (`LockOpen`) were already there.

### 2. Let the gallery read images from URLs (done)

Avatar Stack's demo uses photos from unsplash URLs. At integration, the gallery's `main.rs` was given an HTTP client that fetches with the system's `curl` (`examples/gallery/http.rs`). The gallery shows the photos. In an app that passes no HTTP client, the component shows the initial (`E` for `Elena`).

### 3. Additions wanted in `focus`

These are the things for which a substitute was written in the components, and those that could not be written.

- **Keys after a focus by mouse**: Chrome applies `:focus-visible` even to an element focused by mouse, once a key is pressed after that. `focus::is_focus_visible` is true only when the focus moved by Tab or by `focus_from_key`, so no ring appears in this case. Please add, to the gallery's outermost `on_key_down` or to `focus`, something that records the focused element as "moved to by key" when a key is pressed.
- **The Tab order and `deferred`**: GPUI's Tab order is decided by the drawing order, and `deferred` elements come last. OriginDropdown receives Tab in the `on_key_down` of its trigger and items, and moves the focus in the browser's order (trigger, items, next element). The items of Split Button's menu are not tab stops. If there were a way to put the tab stops inside a `deferred` in the order of the place where they are drawn, neither would need its substitute.
- **The focus of an element that becomes disabled**: a browser removes the focus from a focused `<button>` when it becomes disabled. In GPUI, if the focus moves to a handle that is not drawn, keys are sent to the root of the dispatch tree, and the gallery's outermost Tab may not be reached. For this reason, Morphing Button and Drag to Confirm keep the focus, hide the ring and ignore keys. If there were a function with which Tab moves on to the next element even after the focus is removed, they could switch to it.
- **When Enter clicks**: a browser's `<button>` clicks when Enter is pressed. GPUI's div clicks when Enter is released (for Space, both click on release). This was not changed in the components.
- **`focus_visible` and `outline` outside the crate**: `focus::focus_visible` and `focus::outline` are `pub(crate)`, so gallery pages cannot draw a ring on the buttons they make themselves (the variant switch of Rainbow Button, the button that increases Badge's count, and so on). At this stage, the buttons of the gallery's demos were not changed (they are not tab stops).
- **A ring outside an element with a border**: GPUI places an `absolute` child inside its parent's border, so when `focus::outline` is a child of an element with a border, it is drawn further in by the border's width. The components put it in a `pressable::border_box` layer to shift it outward.

### About Button

None of the components in this group uses `egpui::Button` inside. Their look and motion differ from component to component, and `Button`'s variants cannot reproduce them. Nothing that needs fixing in `button` was found.

## Keyboard and focus

For each component, the following 3 things were matched to EasyUI and the browser.

- **Elements that are tab stops**: the original `<button>`s (those not disabled) and the elements whose `tabIndex` is 0 were made tab stops, in the original order. An element with `tabIndex={-1}` (SpringSelect's list) takes the focus only by a click. A disabled `<button>` takes the focus neither by Tab nor by a click (it calls `prevent_default` on mouse down).
- **Focus rings**: they were drawn as the original classes and the rules of `src/styles/index.css` say: `.focus-ring` (a 1px `accent-ring`, 1px outside), `:where(button, [tabindex]):focus-visible` (a 2px `indicator-active`, 2px outside; stronger than a component's `outline-none`, weaker than `focus-visible:outline-none`), and Tailwind's `ring-*` (`box-shadow 0 0 0 Npx`). For components whose ring moves by a `transition`, what moves was copied (only the color for `transition-colors`, the width and the offset too for `transition-all`, the ring for `transition-shadow`). The color moves from the original text color (`currentColor`).
- **Key operation**: the operation a browser gives a `<button>` (Enter and Space click; `:active` while Space is held down) was copied, as was framer-motion's behavior of treating the time Enter is held down as `whileTap`. The `onKeyDown` handlers of the original source (Split Button, Drag to Confirm, Liquid Toggle, Torque Dial, SpringSelect and Branching Submenu) and Escape on `document` (SpringSelect and OriginDropdown; received with `cx.observe_keystrokes`) were copied too.

## What the group shares: `src/pressable.rs`

Code that several components use was put in `src/pressable.rs`. It is added to `lib.rs` as `mod pressable;` (not exposed outside the crate). The name was chosen so as not to collide with the shared parts of other groups. If other groups have something that does the same job, please merge them at integration.

- `child_id`: makes the key of an inner state from the component's id
- `pointer`, `track_pointer`: keep the hovered and pressed states in `use_keyed_state`
- `scaled`, `scaled_xy`: shrink an `absolute` layer that fills its parent, keeping its center (in place of `scale`)
- `bounds`, `measure`, `local`: measure an element's position in the prepaint of a `canvas`
- `follow_pointer`: while dragging with the button held down, receives mouse moves and the release anywhere in the window (the `pointermove` and `pointerup` that EasyUI attaches to `window`)
- `paint_ring`: splits a rounded border into small pieces and paints each in a color decided by its position (the edges of Neon Edge Button and Rainbow Button)
- `focus_handle`: keeps the focus handle in `use_keyed_state`, under a key made from the component's id
- `key_press`, `track_key_press` (`TAP_KEYS`, `ACTIVE_KEYS`, `CLICK_KEYS`): keep the state of a key being held down on a focused element (`whileTap` and `:active`)
- `css_outline`, `css_ring` (`OutlineTransition`): draw CSS outlines and rings with their `transition` motion
- `border_box`: an `absolute` layer that covers a parent with a border, out to the outside of the border

## Decisions

What `AGENTS.md` did not settle was decided as follows.

- **In place of `scale`**: motions that change size are applied to the `absolute` layer that draws the background, border, shadow and focus ring (`pressable::scaled`); the size of the text and icons is not changed. If the text size changed too, the text's wrapping and width would change every frame. As exceptions, Book Call Button and Avatar Stack's circles and tooltips are seen to change size text and all, so their text size changes too.
- **Components made an Entity**: components whose key operation EasyUI handles itself were made an `Entity` (`Render`), as `AGENTS.md` says. They are Split Button, Drag to Confirm, Liquid Toggle, Torque Dial, SpringSelect and Branching Submenu. OriginDropdown takes its trigger and the menu's content as children, so it was made a `RenderOnce` that keeps its focus handle in `use_keyed_state`.
- **An Entity's value**: an Entity cannot be passed its props again on every draw, so the value is kept inside the Entity, and when the parent holds it, the parent rewrites it with `set_value` or `set_confirmed`.
- **How the focus is lost**: when a focused element disappears (a menu closes, a submenu is swapped), in a browser the focus is removed, and the next Tab goes on from where the element was. OriginDropdown and Branching Submenu move the focus to an element placed there that is not a tab stop, so that Tab goes on in the same order.
- **`prefers-reduced-motion`**: no component supports it (the same as `Button`). The sections by component mention it only where it stands out.
- **How it was checked in the gallery**: motions that need a click or a hover (typing, opening, closing, swapping) were run for 5 seconds with a temporary change that starts in that state, and the change was undone before the commit.

## By component

### Book Call Button

- Module: `src/book_call_button.rs`, gallery: `examples/gallery/pages/book_call_button.rs` (`-- book-call-button`)
- Type: `BookCallButton`

Differences from EasyUI:

- framer-motion's `scale` (1.01 on hover and 0.975 when pressed) is applied to every length in the button (the capsule's position, the text size, the icon, the focus ring), changing the size while keeping the center
- The phone icon's `scale` and `rotate` are drawn by turning its points in a `canvas`
- The text's `tracking-[-0.045em]` (tighter letter spacing) is not applied, as GPUI does not have it
- The root's `box-shadow: inset 0 0 0 3px #111` is not drawn, as in EasyUI too it is hidden under the black layer on top of it and cannot be seen
- There is no `prefers-reduced-motion`

### Liquid Ripple Button

- Module: `src/liquid_ripple_button.rs`, gallery: `examples/gallery/pages/liquid_ripple_button.rs` (`-- liquid-ripple-button`)
- Types: `LiquidRippleButton`, `LiquidRippleButtonVariant`

Differences from EasyUI:

- The 1.02 scale on hover and the 0.97 scale when pressed are applied to the background, border, shadow, waves, ripples and focus ring, which change size while keeping their center; the size of the text and icon is not changed
- The 3-color gradient of the shining line on the water's surface (transparent, `cyan-300/80`, transparent) is drawn as two 2-color gradients side by side
- The text's `drop-shadow-sm` and `tracking-tight` are not applied, as GPUI does not have them
- There is no `prefers-reduced-motion` (which shows no waves and no ripples)

### Magnetic Button

- Module: `src/magnetic_button.rs`, gallery: `examples/gallery/pages/magnetic_button.rs` (`-- magnetic-button`)
- Types: `MagneticButton`, `MagneticButtonVariant`, `MagneticButtonSize`

Differences from EasyUI:

- The pulling motion (`x`, `y`) moves the `left` and `top` of a `relative()` element
- The 0.96 scale when pressed is applied to the background, border, shadow and focus ring, which change size while keeping their center; the size of the content is not changed
- The glow on hover (a 3-color gradient with `blur-sm`) is not blurred, and is drawn as two 2-color gradients side by side

### Morphing Button

- Module: `src/morphing_button.rs`, gallery: `examples/gallery/pages/morphing_button.rs` (`-- morphing-button`)
- Types: `MorphingButton`, `MorphingButtonStatus`, `MorphingButtonVariant`

Differences from EasyUI:

- The 0.97 scale when pressed is applied to the background, border, shadow and focus ring, which change size while keeping their center; the size of the content is not changed
- The `scale` with which the success and error content enters and leaves (from 0.8) is left out so that the button's width does not move; the content enters and leaves by opacity alone
- The content's vertical motion (`y`) moves the `top` of a `relative()` element
- When a focused button starts loading (disabled), a browser removes the focus. Here the button keeps the focus, hides the ring and stops taking keys. The next Tab moves on to what follows the button, as in a browser

### Neon Edge Button

- Module: `src/neon_edge_button.rs`, gallery: `examples/gallery/pages/neon_edge_button.rs` (`-- neon-edge-button`)
- Type: `NeonEdgeButton`

Differences from EasyUI:

- The light that goes around the edge (a rotating `conic-gradient`) is drawn in a `canvas` by splitting the 1px rounded border into small pieces and painting each in the color of its angle as seen from the button's center
- The 0.98 scale when pressed (`active:scale`) is applied to the edge, background and focus ring, which change size while keeping their center; the size of the content is not changed
- There is no `prefers-reduced-motion` (which stops the light and makes it fainter)

### PressButton

- Module: `src/press_button.rs`, gallery: `examples/gallery/pages/press_button.rs` (`-- press-button`)
- Types: `PressButton`, `PressButtonVariant`, `PressButtonSize`

Differences from EasyUI:

- The motion that shrinks the button by different factors horizontally and vertically when pressed (`scaleX`, `scaleY` and the `scale: 0.97` of `whileTap`) is applied to the background, border and focus ring, which change size while keeping their center; the size of the content is not changed

### Rainbow Button

- Module: `src/rainbow_button.rs`, gallery: `examples/gallery/pages/rainbow_button.rs` (`-- rainbow-button`)
- Types: `RainbowButton`, `RainbowButtonVariant`, `RainbowButtonSize`

Differences from EasyUI:

- The 5-color gradient that flows along the edge (made by moving the `background-position` of a `background-size: 200%`) is drawn in a `canvas` by splitting the edge into small pieces and painting each in the color of its position
- The glow below (a gradient with `blur(12px)`) is drawn with the `BoxShadow` blur of 16 strips, into which it is split horizontally
- `brightness-110` on hover multiplies the brightness of the drawn colors by 1.1
- The 0.98 scale when pressed (`active:scale`) is applied to the background, edge, glow, and focus ring and outline, which change size while keeping their center; the size of the content is not changed
- There is no `asChild` (which moves the button's look to a child element), as in GPUI the type of the child element is not fixed
- There is no `prefers-reduced-motion`

### Typewriter Button

- Module: `src/typewriter_button.rs`, gallery: `examples/gallery/pages/typewriter_button.rs` (`-- typewriter-button`)
- Types: `TypewriterButton`, `TypewriterButtonVariant`

Differences from EasyUI:

- There is no typewriter sound for each character (`soundEnabled`, `soundVolume`; a sound made with Web Audio), as GPUI has no way to play sound
- The 1.02 scale on hover and the 0.97 scale when pressed are applied to the background, border, shadow and focus ring, which change size while keeping their center; the size of the text is not changed. The 1px rise on hover (`y: -1`) moves the `top` of a `relative()` element

### Split Button

- Module: `src/split_button.rs`, gallery: `examples/gallery/pages/split_button.rs` (`-- split-button`)
- Types: `SplitButton` (Entity), `SplitButtonOption`, `SplitButtonSize`, `SplitButtonVariant`

Differences from EasyUI:

- For focus and key operation (up and down in the menu, Home, End, Enter, Space, Escape and Tab), it is an `Entity` (`Render`). It is made with `cx.new(|cx| SplitButton::new("Deploy", cx).options(…))`
- When Tab is pressed in the menu, in EasyUI the focus moves to the first item of the menu as it closes, and is removed when the menu disappears (the next Tab moves on to the element after Split Button). Here it moves to the element after Split Button at once. The menu's items are not tab stops (GPUI draws the menu last, so the items would come at the end of the Tab order)
- The icon of a menu item (EasyUI's `icon` is a ReactNode) is taken as an `IconName`
- The menu's `scale` (from 0.96, about its upper right) is applied to the menu's background, border and shadow; the size of the items is not changed. The vertical motion (`y`) moves the `top` of a `relative()` element
- The 0.98 scale when pressed (`active:scale`) is applied to each button's background and focus ring; the size of the content is not changed
- The buttons' shadow (`shadow-*`) is not drawn, as in EasyUI too it is cut by the `overflow-hidden` that wraps the buttons and can hardly be seen
- There is no `prefers-reduced-motion`

### Drag to Confirm

- Module: `src/drag_to_confirm.rs`, gallery: `examples/gallery/pages/drag_to_confirm.rs` (`-- drag-to-confirm`)
- Types: `DragToConfirm` (Entity), `DragConfirmActionType`, `DragConfirmVariant`, `DragConfirmSize`

Differences from EasyUI:

- To confirm with Enter, Space or → while the handle is focused, it is an `Entity` (`Render`). It is made with `cx.new(|cx| DragToConfirm::new(cx).label(…))`
- `icon` and `confirmedIcon` (ReactNodes in EasyUI) are taken as `IconName`s
- There is no vibration on confirming (`haptic`, `navigator.vibrate`), as GPUI does not have it
- The handle's 1.04 scale of `whileDrag` and 0.96 scale of `whileTap`, and the confirmed text's appearance from a 0.94 scale, are expressed by the handle's background and border and by the text's opacity; the size of the icon and text is not changed (the confirmed icon appears from a scale of 0 with `Icon::scale`)
- The shadow inside the track (`shadow-[inset_…]`) is not drawn, as GPUI has no inset shadow
- The hidden button for screen readers (`sr-only`) is an invisible 1px element, the tab stop after the handle, and confirms with Enter and Space. When the focused hidden button becomes disabled by confirming, a browser removes the focus. Here it keeps the focus and stops taking keys, and the next Tab moves on to what follows it, as in a browser

### Liquid Toggle

- Module: `src/liquid_toggle.rs`, gallery: `examples/gallery/pages/liquid_toggle.rs` (`-- liquid-toggle`)
- Type: `LiquidToggle` (Entity)

Differences from EasyUI:

- For focus and key operation (Space, Enter and the arrows), it is an `Entity` (`Render`). It is made with `cx.new(|cx| LiquidToggle::new(cx).width(88.).height(44.))`
- GPUI does not have the blob's radial gradient (`radialGradient`, center 35%, 35%, radius 85%, opacity 1 to 0.75), so 6 copies of the blob's shape, shrunk toward the center, are stacked to make it denser toward the center
- The amount by which the blob is stretched while it moves is 6 times the progress of 1 frame (1 draw in GPUI), as in EasyUI (group merge-input changed this from a form that takes 1 frame to be 1/60 of a second)
- There are no `offLabel` and `onLabel`, as they are names for screen readers and do not appear on the screen
- There is no `prefers-reduced-motion`

### StretchSwitch

- Module: `src/stretch_switch.rs`, gallery: `examples/gallery/pages/stretch_switch.rs` (`-- stretch-switch`)
- Type: `StretchSwitch`

Differences from EasyUI:

- The 1.18 horizontal and 0.86 vertical scale while pressed changes the knob's width and height, keeping its center

### Torque Dial

- Module: `src/torque_dial.rs`, gallery: `examples/gallery/pages/torque_dial.rs` (`-- torque-dial`)
- Type: `TorqueDial` (Entity)

Differences from EasyUI:

- For focus and key operation (the arrows, Home and End), it is an `Entity` (`Render`). It is made with `cx.new(|cx| TorqueDial::new(48., cx).unit("%"))`
- EasyUI's `value` is held by the parent alone, which rewrites it in `onChange`. Here the dial holds the value, and when turned it changes its own value and then reports it with `TorqueDial::on_change`. The parent can rewrite it with `TorqueDial::set_value`
- The inertia after letting go is damped to 0.92 times on every draw, as in EasyUI (group merge-input changed this from a form that damps it every 1/60 of a second)
- The arc of the scale and the knob's mark are drawn in a `canvas`. The mark's small shadow (`shadow-xs`) is missing

### SpringSelect

- Module: `src/spring_select.rs`, gallery: `examples/gallery/pages/spring_select.rs` (`-- spring-select`)
- Types: `SpringSelect` (Entity), `SpringSelectOption`

Differences from EasyUI:

- For focus and key operation (↓, ↑, Enter, Space and Escape), it is an `Entity` (`Render`). It is made with `cx.new(|cx| SpringSelect::new(cx).options(…))`
- The list's `scale` (from 0.98) is applied to the list's background, border and shadow; the size of the items is not changed. The vertical motion (`y`) moves the margin above it
- When the parent holds the selected value, it is passed with `SpringSelect::value` and rewritten with `SpringSelect::set_value`

### OriginDropdown

- Module: `src/origin_dropdown.rs`, gallery: `examples/gallery/pages/origin_dropdown.rs` (`-- origin-dropdown`)
- Types: `OriginDropdown`, `OriginDropdownItem`, `DropdownSide`

Differences from EasyUI:

- GPUI draws the menu last, so the menu's items come at the end of the Tab order. The trigger and the items receive Tab and move the focus in the order trigger, items, next element, as in a browser. Going back from the next element with Shift+Tab skips the last item and moves to the trigger
- When a focused item disappears with the menu, in a browser the focus is removed. Here the focus moves to an element after the trigger that is not a tab stop. The next Tab and Shift+Tab move to the element after Origin Dropdown and to the trigger, as in a browser
- An item's `icon` (a ReactNode in EasyUI) is taken as an `IconName`
- The menu's `scale` (from 0.96) is applied to the menu's background, border and shadow; the size of the items is not changed. The motion in the direction it appears (`x`, `y`) moves the margin
- EasyUI's `origin-right-top` and `origin-left-top`, for the left and right sides, are names Tailwind does not have, so they have no effect, and in a browser the menu grows from its center. Here too the left and right sides grow from the center

### Branching Submenu

- Module: `src/branching_submenu.rs`, gallery: `examples/gallery/pages/branching_submenu.rs` (`-- branching-submenu`)
- Types: `BranchingSubmenu` (Entity), `BranchingSubmenuItem`, `BranchingSubmenuChild`

Differences from EasyUI:

- For focus and key operation (↓, ↑, →, Enter and Escape), it is an `Entity` (`Render`). It is made with `cx.new(BranchingSubmenu::new)`
- When a focused item on the right disappears (when closed with Escape, or when the mouse is put over an item on the left), in a browser the focus is removed. Here the focus moves to an element at the end of the component that is not a tab stop, and keys are ignored. The next Tab and Shift+Tab move to the element after the component and to the last item on the left, as in a browser
- The background of the selected item (which moves from item to item with framer-motion's `layoutId`) is a single layer placed on the left column; the positions and heights of the items are measured, and its `top` and `height` are moved with springMorph
- For the change in size of the frame on the right (`layout`), the height of the content is measured and the height of the frame is moved with springGentle. The change in position of the outer frame (`layout="position"`) is missing
- The 0.98 scale (`scale`) when the content on the right is swapped is reduced to opacity and vertical motion alone, without changing the text size
- There is no `label` (a name for screen readers), as it does not appear on the screen
- There is no `prefers-reduced-motion`

### Morphing Icon

- Module: `src/morphing_icon.rs`, gallery: `examples/gallery/pages/morphing_icon.rs` (`-- morphing-icon`)
- Type: `MorphingIcon`

Differences from EasyUI:

- `from` and `to` (ReactNodes in EasyUI) are taken as `Icon`s, because in GPUI only an svg can do the turning and shrinking motion (`rotate`, `scale`)

### Badge

- Module: `src/badge.rs`, gallery: `examples/gallery/pages/badge.rs` (`-- badge`)
- Types: `Badge`, `BadgeVariant`, `BadgeTone`

Differences from EasyUI:

- EasyUI swaps its children vertically when they change, only if they are a string or a number. Here text to be swapped is passed with `Badge::text`, and content that is not swapped with `child`
- There is no `tabular-nums`, which makes digits equally wide
- The 2x scale of the dot's `animate-ping` changes the width and height, keeping the dot's center

### Avatar Stack

- Module: `src/avatar_stack.rs`, gallery: `examples/gallery/pages/avatar_stack.rs` (`-- avatar-stack`)
- Types: `AvatarStack`, `AvatarStackItem`, `AvatarStackSize`, `AvatarStackOverlap`

Differences from EasyUI:

- To express the stacking order (`z-index`) by the drawing order, the circles are laid out side by side with `absolute`. The width of the row is decided from the number of circles, their size and their overlap
- The 1.25 scale of a hovered circle changes the circle's width and height and the size of its initial, keeping the circle's center. The tooltip's appearance from a 0.85 scale also changes the size of the tooltip and of its text
- The triangle under the tooltip (a square with `rotate-45`) is drawn in a `canvas`
- The image of `src` is read with GPUI's `img`. An image at a URL can be read when the app has an HTTP client. While it cannot be read, the initial is shown

### Alert

- Module: `src/alert.rs`, gallery: `examples/gallery/pages/alert.rs` (`-- alert`)
- Types: `Alert`, `AlertTitle`, `AlertDescription`, `AlertTone`

Differences from EasyUI:

- `icon` (a ReactNode or `false` in EasyUI) is taken as an `IconName`, and is removed with `Alert::no_icon`
- The motion that brings the height to 0 on closing (from `height: "auto"` to 0) shrinks it from the height measured in the previous frame
- The 0.95 scale when the close button is pressed is applied to the button's background, focus ring and outline; the size of the × is not changed

### Skeleton

- Module: `src/skeleton.rs`, gallery: `examples/gallery/pages/skeleton.rs` (`-- skeleton`)
- Types: `Skeleton`, `SkeletonText`, `SkeletonAvatar`, `SkeletonReveal`

Differences from EasyUI:

- The size and shape are set with `Skeleton`'s `Styled` methods (`h_4()`, `rounded_full()` and so on) in place of EasyUI's `className`
- The band of light (a 3-color gradient: transparent, white, transparent) is drawn in a `canvas` split into a left and a right half, as GPUI's gradients have 2 colors. To show it only inside the rounded corners, each half is painted as a rounded rectangle and cut at the middle of the band
- There is no blur (from `blur(4px)`) as the content of `SkeletonReveal` appears. There are only opacity and vertical motion

## Visual comparison with the demo

The pages of the 21 components were captured in the gallery (`EGPUI_SHOT`, in dark and light colors), easyui.site's demos were opened with Claude in Chrome, and the values of `getBoundingClientRect()` and `getComputedStyle()` were compared with the positions and colors of the pixels in the captured images. The demos were opened in a window in which `prefers-reduced-motion` was made false (in this Chrome reduce is true, and the demos appear in their form without motion).

What was compared:

- The shape at rest (layout, size, color, text, borders, corners, shadows, icons): all 21 components
- Open and switched-on shapes: the menus of Split Button, Spring Select and Origin Dropdown, Liquid Toggle switched on, Skeleton while loading, Avatar Stack on hover (the tooltip and the raised circle), and Press Button on hover. On the gallery's side these were captured with a temporary build with changed initial values (not committed)
- Motion: the final shape and the values of the transition (spring, time, delay, ease) were compared with the original source. The clocks of the demo and the gallery cannot be synchronized, so shapes in the middle of a motion were not compared by pixels

For numbers, "Same" is written where the demo's value and the gallery's value are the same within 0.5px (1 pixel of the image).

### Remaining differences overall

- Letter spacing: GPUI does not have the demo's `tracking-*` (`letter-spacing` of -0.176px and so on), so elements with text are 1 to 6px wider than in the demo (the number of characters times that value)
- Cutting at rounded corners: GPUI's `overflow_hidden` cuts to a rectangle. Where something has to stay inside rounded corners, the component draws it in a matching shape (Liquid Ripple Button and Avatar Stack)
- GPUI's shadows are also painted under the element. In an element with a half-transparent background or none, the color inside changes by the color of the shadow (Liquid Ripple Button's ripple ring, the bar on Morphing Icon's page)
- Inner shadows (`shadow-inner`) are not applied, as GPUI does not have them (the box on Avatar Stack's page)

### By component

- **Book Call Button**: Same: 306x96, the capsule (10px inside, 36%), `#82ff22`. Fixed, remaining differences: none
- **Liquid Ripple Button**: Same: 183x48 and 129x48, gap 12, the colors of the background, border and waves. Fixed: the waves went outside the rounded corners, so they are now drawn in a `canvas` to fit the shape inside the rounded corners. The white glow of the upper half (sheen) stuck out of the corners as a rectangle, so its upper corners were rounded. The shadow of the line on the water's surface was switched to `theme::shadow`. Remaining differences: the ripple ring when pressed is cut to a rectangle and goes a little outside the rounded corners. The ring's glow (a shadow) also paints the inside of the ring
- **Magnetic Button**: Same: 202x52, gap to the text 16, colors. Fixed, remaining differences: none
- **Morphing Button**: Same: 147.5x38 and 120x38, gap 12, the emerald-400 and rose colors. Fixed, remaining differences: none
- **Neon Edge Button**: Same: 164x44, the background and text colors. The shadow blur was 2 times CSS's, but this was fixed in the shared parts (`theme::shadow`). Remaining differences: none
- **PressButton**: Same: 127.3x40 and 82.5x40, gap 12, colors. Hover was the same too (the first is #dcdcdd by `opacity-90`, the second has background #1c1c1f and border #343438). Fixed, remaining differences: none
- **Rainbow Button**: Same: 208.6x40 and 218.9x40, gap 16, font weight 600, the band of the edge. Fixed: the glow below (`filter: blur(12px)`) is now drawn with `theme::gaussian_shadow` (the value of `blur` is the standard deviation of the Gaussian). Remaining differences: in the demo the glow has `z-index: -1` and is drawn behind a parent with a background color (the demo's box), so it cannot be seen. GPUI cannot draw a child behind its parent's background, so in the gallery the glow is visible
- **Typewriter Button**: Same: box 438x104, buttons 181.5x38 and 174.5x38, colors. Fixed, remaining differences: none
- **Split Button**: Same: 121.8x40, 148.5x42 and 119x40, gap 16, red-600/90, the divider, the open menu's position (aligned to the right edge of the group, 8px below), corners, item height 36 and colors. Fixed: the open menu was 160x116 with items 152 wide (the demo: 160x118, items 150 wide). The background was drawn with an absolute element and the border's 1px was not counted in the size, so the padding was made 5px
- **Drag to Confirm**: Same: bar 512x46.7, stage 512x160, track 384x48, text 12px 500, colors. Fixed, remaining differences: none
- **Liquid Toggle**: Same: 88x44, the background and border, the blob's radial (1 to 0.75). Switched on it was the same too: the blob's center is 66px from the left, and "ON" shows through from under the blob. Fixed, remaining differences: none
- **StretchSwitch**: Same: row widths 177.2 and 142.8, row height 34.9, gap 16, switch 36x20, colors. Fixed, remaining differences: none
- **Torque Dial**: Same: knobs 120 and 85, colors. Fixed: the label's line was 15px and the box was 9px shorter than the demo's (265 against 274), so the label is now placed inside a line of 16px text (24px)
- **SpringSelect**: Same: label 12px 500, gap 6, button 384x40, the open list (6px below, 384x103, background surface). Fixed, remaining differences: none
- **OriginDropdown**: Same: buttons 114.6x36 and 105.9x36, the open menu (aligned to the left of the button, 8px below, 200x137.7, the text positions). Fixed, remaining differences: none
- **Branching Submenu**: Same: 576x237, items 180x53, right panel 358x211, the text positions, colors. Fixed, remaining differences: none
- **Morphing Icon**: Same: colors (the theme's values). Fixed (the gallery page): the CTA was 168x36 (the demo 167.1x38) and the bar 262x62 (the demo 272x70.5). The background was drawn with an absolute element and the border's 1px was not counted in the size, so it was added to the padding. The bar's buttons are `inline-block`, so they were given the height at which a 20px icon sits on a line of 16px text (26.5px). Remaining differences: the bar's background is `surface-raised/90` with `shadow-lg`, and in GPUI the shadow is painted under the background too, so the background is slightly darker
- **Badge**: Same: 3 badges (93, 90.4 and 72.1 x24, gap 12), the count badge 111.2x38, frame 544x82, colors. Fixed, remaining differences: none
- **Avatar Stack**: Same: box 512x140, circles 44 (each shifted by 32px), the control bar, the tooltip on hover (36px above the circle, height 22) and the raised circle (55px, 6px up). Fixed: the photos stuck out above and below the circles (GPUI's `ObjectFit::Cover` draws the image in a rectangle larger than the circle and does not cut it to the circle). The square in the middle of the image that was read is now cut out and drawn. The triangle under the tooltip appeared away from the tooltip, at the upper right of the circle (the canvas had no `top` and `left`, and was placed after the tooltip's text), so it was put at the bottom center of the tooltip. The `ring-2` on hover was switched from a shadow's spread to a ring by `focus::outline`. Remaining differences: the `shadow-inner` of the page's box is not applied
- **Alert**: Same: 3 alerts (544x76, gap 12), icon 16, text 14/20, close button 28x28, the Review button, and the background, border and text colors in dark and light colors. Fixed, remaining differences: none
- **Skeleton**: Same: the shape at rest (the button, the 416x98 card) and the shape while loading (416x104, circle 48, bars 209.3x16, 314x14 and 194.7x14, background neutral-800/70 and neutral-200/70, the band of light's white 7% and 65%). Fixed, remaining differences: none

### Fixes made to the group's components together

- 14 `absolute` canvases without `top` and `left` were found, and `top_0().left_0()` was added to them (Split Button, Drag to Confirm, Torque Dial, SpringSelect, OriginDropdown, Branching Submenu, Alert, Skeleton, and Rainbow Button's page). GPUI's `div` lays out as a block, so when the parent is not flex, they are placed after the previous child, and the position drawn and the area measured (such as the area that decides whether a press was outside the menu) are off. For Torque Dial, the images before and after the addition were the same

### Requests for the shared parts (from the visual comparison)

- It would be good to add to the table "What GPUI 0.2.2 lacks" in `AGENTS.md`: "give an `absolute` element `top` and `left` too (without them, in a block parent it is placed after the previous child)"
- The same thing probably happens with round images (such as round avatars with `object-cover`) in other groups. If Avatar Stack's `square_photo` (which makes the square in the middle of the image that was read into a BMP and passes it to `img`) is moved to the shared parts, other groups can use it too
- GPUI 0.2.2 does not have letter spacing, cutting at rounded corners, inner shadows, or drawing a child behind its parent's background, so these probably cannot be fixed in the shared parts either. They will have to be written as differences in each group's report

## Comparison after merging the shared parts

With a build that took in 63deb53 of `feat/easyui-all` (which contains the changes of the 4 sessions that merged the shared parts), the 21 components were compared with easyui.site's demos once more. After the comparison, d713c85 (`wrap` and `truncate` of `TrackedText`) and 6b50ae3 (writes the images of `EGPUI_SCRIPT` on another thread) were taken in too, and the images of the 6 pages given letter spacing were confirmed to be the same as before taking them in. No text in the group has `tracking-*` on text that wraps or text cut with "…", so `wrap` and `truncate` are not used.

How it was compared:

- The gallery's pages are now placed in the middle of an area with `min-h 440` and `p-8`, the same as easyui.site's Preview area. The demo's area is 892px wide and the gallery's is 980px wide, so positions were compared by x from the middle of the area and y from the top of the area
- The demos were opened in a tab in which `prefers-reduced-motion` was made false, and `getBoundingClientRect()` and `getComputedStyle()` were read on every `requestAnimationFrame` to take the values at each time after the press (11 components)
- The gallery was pressed and captured with `EGPUI_SCRIPT`. In the middle of a motion, only 1 image was captured per run. When several are captured in one run, from the 2nd image on they show a shape even later than the time written (with the build of 6b50ae3 too, when Liquid Toggle was captured at 50ms and then 100ms, the blob in the 2nd image had moved on to its position at 200 to 300ms as captured 1 image per run. It was the same both times)
- The gallery's images showed the shape 55 to 75ms after the time written (the same offset in 5 components: Liquid Toggle, StretchSwitch, Book Call Button, Alert and Badge. The load average was 8 to 50). Shapes in the middle of a motion were compared with the demo's values at the time with this offset added

### Remaining differences overall

- The body's letter spacing: easyui.site gives `body` and `p` `letter-spacing: -0.011em` (-0.176px at 16px; child text inherits this px value), and EGPUI does not (a rule of the shared parts, in the crate doc of `src/lib.rs`). Text without `tracking-*` is wider by the number of characters times 0.176px, and elements whose width is decided by text are 1 to 13px wider. Every width difference under "Remaining differences" by component below is due to this
- Besides letter spacing, the "Remaining differences overall" of the previous comparison (cutting at rounded corners, shadows also painted underneath, inner shadows) remain as they were

### By component

- **Book Call Button**: Same: the capsule (-143 from the center, 182 from the top, 110x76), the motion on hover (how the capsule's width grows and how the text disappears follow the same spring curve as the demo). Fixed: the text's `tracking-[-0.045em]` was applied with `TrackedText`. For "Book a call", the range of the text in the demo is -34.8 to 106.7, and the gallery's ink ends at 107.5. Remaining differences: none
- **Liquid Ripple Button**: Same: the 2 buttons (183x48 and 129x48, 196 from the top). Fixed: `tracking-tight` was applied to the default text (Water Ripple), and the text of the gallery page is passed with `TrackedText::new(text, -0.025)`. GPUI's letter spacing is not inherited by children, so the text of children is made a `TrackedText` by the user of the component (written in the doc). Remaining differences: the same as in the previous comparison (the ripple ring when pressed)
- **Magnetic Button**: Same: height 52, 178 from the top. Remaining differences: width 204 (the demo 202). This is due to the body's letter spacing
- **Morphing Button**: Same: the height 38 of the 4 buttons, the width 120 of the 2nd to 4th, gap 12. Remaining differences: the 1st is 150 wide (the demo 147.5). This is due to the body's letter spacing
- **Neon Edge Button**: Same: the position and color of the 164x44 button. Remaining differences: none
- **PressButton**: Same: position and height, 174 and 226 from the top. Remaining differences: widths 130 and 84 (the demo 127.3 and 82.5). This is due to the body's letter spacing
- **Rainbow Button**: Same: the control bar (58.7 high, 42.7 from the top) and the stage (280 high). In the demo too, the bar's background stayed `#202020` in the light theme. The width fills the area (916 in the gallery, 828 in the demo), and differs by the difference in the areas' widths. Remaining differences: the same as in the previous comparison (the glow below)
- **Typewriter Button**: Same: the interval at which characters appear (30ms at first, then every 65ms; 5 characters in the image 300ms after the press, and in the demo too the 5th character at 308ms), the minimum width of 120 while typing. Remaining differences: box 446 (the demo 438), buttons 186 and 178 (the demo 181.5 and 174.5). Mono text inherits the body's letter spacing too, so this is due to it
- **Split Button**: Same: the positions of the 3 groups (Deploy 122, heights 40 and 42), the open menu (160x118, aligned to the right edge of the group, 8px below). The size and opacity in the middle of opening were also the same as the demo's values for the original spring (400, 25, 0.5). Remaining differences: Save Draft 151 and Delete 121 (the demo 148.5 and 119). This is due to the body's letter spacing
- **Drag to Confirm**: Same: bar 512x46.7, stage 512x160, the track's position. Fixed: `tracking-tight` was applied to 2 texts. For "Slide to delete database →", the range of the text in the demo is -71.2 to 71.2, and the gallery's ink is -70.0 to 70.5. Remaining differences: none
- **Liquid Toggle**: Same: 88x44, blob 35x35, the blob's left edge once switched on (5.5 from the center, the demo 5.6). For the blob's motion, captured 1 image per run at 50, 100, 150, 200 and 300ms, the fraction of the way it had moved was 0.69, 0.85, 0.92, 0.98 and 1.0, the same as the demo's values (0.25 at 55ms, 0.59 at 104ms, 0.79 at 154ms, 0.91 at 205ms, 0.98 at 305ms) shifted by about 65ms. Remaining differences: none
- **StretchSwitch**: Same: the knob's motion (18px; 0.39, 0.64, 0.81 and 0.89 at 0, 25, 50 and 75ms; the demo 0.34 at 53ms, 0.69 at 103ms, 0.88 at 153ms), and that the color changes at once. Remaining differences: the switch is 1.6 to 2.4px to the right (because the row's label text is wider by the body's letter spacing)
- **Torque Dial**: Same: box height 274, the knob, 83 from the top. Fixed: `tracking-tight` was applied to the value (48%). The range of the text in the demo is -12.1 to 12.1, and the gallery's ink is -11.5 to 12.5. Remaining differences: box width 471 (the demo 457.9), because the 69-character description text is wider by the body's letter spacing
- **SpringSelect**: Same: button 384x40 (211 from the top, the demo 210.5), the open list. Fixed: `tracking-tight` was applied to the label (Workspace). The range of the text in the demo is -192.0 to -131.8, and the gallery's ink is -191.5 to -132.0. Remaining differences: none
- **OriginDropdown**: Same: the open menu, the ring when Tab moves to an item (the 1px outline of `.focus-ring`; its corners are not rounded, and it goes outside the menu's left edge. The same shape was confirmed by pressing Tab in the demo). Remaining differences: button widths 117 and 108 (the demo 114.6 and 105.9). This is due to the body's letter spacing
- **Branching Submenu**: Same: the outer frame (576x237, 72 to 309 from the top), the right panel (85 to 296), items 180x53. Remaining differences: none
- **Morphing Icon**: Same: bar 272x70.5. Remaining differences: CTA width 171 (the demo 167.1). This is due to the body's letter spacing
- **Badge**: Same: the count badge 112x38 (the demo 111.2), the count's background red-500 and text red-950 (the same colors in the demo), the swap of the count (the new count is 2px below at 50ms and 0.5px below at 100ms, the same as the demo's values at 115ms and 165ms). Fixed: `tabular-nums` was applied to the count that is swapped (`tw_tabular_nums`). Remaining differences: the widths of the 3 badges above, 95, 93 and 74 (the demo 93, 90.4 and 72.1). This is due to the body's letter spacing
- **Avatar Stack**: Same: box 512x140 (92 from the top), the row of circles, the order in which the tooltip appears on hover (part of the text at 50ms, all of it at 100ms). Remaining differences: control bar widths 228 and 205 (the demo 224.6). This is due to the body's letter spacing
- **Alert**: Same: 3 alerts (544x76, 94, 182 and 270 from the top), the closing motion (the position of the 2nd alert, which rises as it moves toward the middle of the area, is 145.5 at 50ms and 144.5 at 100ms, the same as the demo's 146.4 at 121ms and 144.7 at 171ms), the shape after closing (the 2nd at 114 from the top, the Reset button at 294). Remaining differences: Reset button width 160 (the demo 155.3). This is due to the body's letter spacing
- **Skeleton**: Same: card 416x98 (199 from the top), the card while loading 416x104 (196 from the top). Remaining differences: button width 178 (the demo 173.2). This is due to the body's letter spacing

### What was run with keys and clicks

The pages of the 21 components were run with `EGPUI_SCRIPT` in this order: a click on the component, then Tab, Enter, Space, Escape, Tab and Shift-Tab, then another click and Escape. All 21 pages ran to the end without crashing, and there was no panic in the logs. In the images after Tab, every page showed a focus ring or the selected shape.

### What the integrator was told

- The gallery's images show the shape 55 to 75ms after the time written (the same offset in 5 components)
- With the build of 6b50ae3 too, when several images are captured in one run, the 2nd shows a shape 100 to 200ms ahead of the one captured 1 image per run (for Liquid Toggle's blob, captured at 50ms and then 100ms, the fraction of the way moved in the 2nd image is 0.97. With 1 image per run it is 0.85 at 100ms, 0.98 at 200ms and 1.0 at 300ms). Besides the time to write the PNG, the time to read the window's pixels is probably being spent too
- The body's letter spacing is not applied in the group's components (following the rule of the shared parts). The width differences are as above

## What was checked

The 4 commands of `AGENTS.md` were passed on top of the last commit.

```sh
cargo fmt --all
cargo clippy --all-targets --locked --features gpui/runtime_shaders -- -D warnings
cargo test --locked --features gpui/runtime_shaders
cargo build --example gallery --features gpui/runtime_shaders
```

- clippy passed without warnings
- All 235 unit tests and 145 doc tests passed (these are the numbers for the whole crate; 2 of the doc tests are ignored; counted with the build after merging the shared parts)
- `./target/debug/examples/gallery <slug>` was run for 5 seconds on each of the 21 components' pages; all kept running without crashing, and there was no panic in the logs
- The pages of the 12 components changed by the comparison with the demo (Avatar Stack, Liquid Ripple Button, Rainbow Button, Torque Dial, Morphing Icon, Split Button, Alert, Branching Submenu, Drag to Confirm, OriginDropdown, Skeleton and SpringSelect) were also run for 5 seconds each; they kept running without crashing, and there was no panic in the logs
- With the build after merging the shared parts, the pages of the 21 components were run with `EGPUI_SCRIPT`, sending clicks, Tab, Enter, Space and Escape; none crashed, and there was no panic in the logs
- For focus rings and key operation, the work goes as far as copying the behavior read from the original source and index.css. The only Tab ring compared against easyui.site's screen is the ring of OriginDropdown's items
