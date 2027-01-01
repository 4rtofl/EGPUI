<!--
SPDX-FileCopyrightText: 2026 4rtofl

SPDX-License-Identifier: MPL-2.0
-->

# Report of group data

The 4 components of group data were built, their keyboard operation and focus rings were matched to EasyUI, and their look and motion were compared with easyui.site's demos and fixed. They were compared again in the build made after the shared parts were merged, and the size of Advanced Data Table's bordered buttons and the letter spacing of the 4 components were fixed ("Comparison after merging the shared parts"). What still differs is mainly the letter spacing (-0.011em) that texts inherit from easyui.site's `body`. The change wanted from the integrator in the shared parts is item 12 of "Suggestions for the shared parts".

- Branch: `feat/data` (not pushed)
- What was checked: the 4 commands under "Checking" in `AGENTS.md` pass, and the gallery opened on each component's page does not crash for 5 seconds. On each page, clicks on the component and Tab, Enter, Space and Escape were sent with `EGPUI_SCRIPT`, and it ran to the end with no panic. The look and the motion were compared between images of the gallery's window (`EGPUI_SHOT`, `EGPUI_SCRIPT`) and easyui.site opened in Chrome ("Visual comparison with the demo"). Operations such as dragging and typing, and the keyboard operation, were not tried by hand. Schedule Planner's operations were checked by calling the functions behind them from temporary code inside the running gallery ("Schedule Planner's operations were checked with temporary code" in "Decisions and reasons").

## What was built

| Name in EasyUI | slug | Module | Types |
|---|---|---|---|
| Data Table | `data-table` | `src/data_table.rs` | `DataTable`, `DataTableRow`, `DataTableColumn`, `RowId`, `CellValue`, `Sort`, `SortDirection`, `ColumnAlign`, `ColumnWidth`, `Density`, `Sparkline`, `SparklineTrend`, `DeltaPill`, `GoodWhen` |
| Advanced Data Table | `advanced-data-table` | `src/advanced_data_table.rs` | `AdvancedDataTable`, `AdvancedDataTableRow`, `ColumnDef`, `FilterOption`, `ViewMode`, `ColumnAlign`, `SortDirection` |
| Schedule Planner | `schedule-planner` | `src/schedule_planner.rs` | `SchedulePlanner`, `ScheduleTask`, `ScheduleTaskColor`, `ScheduleViewMode`, `default_schedule_tasks` |
| AI Response | `ai-response` | `src/ai_response.rs` | `AIResponse`, `AIResponseHeader`, `AIResponseContent`, `AIResponseSources`, `AIResponseToolsSummary`, `AIResponseActions`, `AIResponsePart`, `AIResponseSource`, `AIResponseStatus`, `AIResponseTool`, `ToolStatus`, `Feedback`, `CodeBlock`, `safe_href` |

The crate root (`pub use` in `src/lib.rs`) exposes `DataTable`, `DataTableColumn`, `DataTableRow`, `DeltaPill`, `Sparkline`, `AdvancedDataTable`, `AdvancedDataTableRow`, `ColumnDef`, `SchedulePlanner`, `ScheduleTask`, `ScheduleTaskColor`, `ScheduleViewMode`, `AIResponse`, `AIResponseSource` and `AIResponseStatus`. The other types are under their modules. Data Table and Advanced Data Table each have a `ColumnAlign` and a `SortDirection` (separate types in EasyUI too), so these are not exposed at the root.

What only this group shares is in `src/data.rs` (not exposed outside the crate). It now contains the following.

- `PathIcon`, `paint_round_stroke`, `paint_fill`: draw the icons EasyUI draws itself, with round line ends and joins (the SVG paths are read by `svg_path`)
- `tab_button`, `button`, `ButtonLook`, `Ground`, `focus_rings`, `focus_ring_color`: buttons that Tab stops at and that take the focus when pressed, and the rings of EasyUI's `focus` classes, shown when the focus arrives by key. Tab does not stop at a disabled button. `ButtonLook` draws the border only on the background's box and does not count it in the button's size, so a button sized by its padding adds the border's 1px to the padding
- `over`, `child_id`, `EASE_OUT`: a translucent color laid over the color under it, the ids of children made from the component's id, and the ease curve the group's components use
- `NativeSelect`: the browser's `<select>`. Pressing the field shows a list of the options below it. `native_arrow` gives it Chrome's arrow and makes the field as wide as the longest option

When the shared parts were merged (`docs/porting/merge.md`), the following functions of the group moved to shared modules: `transition_color` (`motion`), `parse_path` and `partial` (`svg_path`), `tab_focus` (`focus::keyed_focus`), `clicked_by` and `scroll_by_key` (`focus`), `tabular_nums` (`tailwind`), `TwShadow` (`tailwind::ShadowSize`), `hex` (`canvas_2d`), `Scrollbar` and `watch_overflow` (`scrollbar`), and `truncated` (`truncate::TruncatedText`).

## "Differences from EasyUI" by component

### Data Table

- Cell text does not wrap and is cut with "…", because the rows are drawn with GPUI's `uniform_list` and every row is laid out as tall as the first. Cells you draw yourself must keep to that height too.
- `toolbar`, `emptyState` and `bulkActions` are taken as functions that build the element every frame, because a GPUI element can be drawn only once and the table draws every frame.
- `getRowLabel`, `ariaLabel` and the announcements to screen readers are left out (GPUI has no accessibility tree). So is `className`: size and space the table with an element that wraps it.
- `onRowClick` is not called for a click that a checkbox or another of the table's buttons took. EasyUI also does not call it for clicks on a `<button>`, `<a>`, `<input>`, `<select>` or `<label>` in a cell; in a cell you draw yourself, that click's propagation has to be stopped.
- The table's rounded corners do not clip the rows (GPUI can only clip to rectangles). Rows have a background only when hovered or selected, and the header and the last row round their own corners. A row cut at the bottom edge of the scrolled area keeps square corners.
- Rows do not go under the header but scroll in the area below it. So rows never show through the header's 90% background and `backdrop-blur`. The header's shadow while scrolled is drawn below the header, as in EasyUI.
- The rows' scrollbar is drawn by the table in the form easyui.site gives with `::-webkit-scrollbar`: in the 6px at the right edge (the rows are 6px narrower while it shows), a round thumb in the color of `border` (`border-hover` over the thumb) and a track in the color of `bg`, cut by the card's rounded corners. Dragging the thumb or pressing the track moves the rows. The OS's overlay scrollbars and its setting to hide them are not followed.
- `min-w-[560px]`, and the sideways scrolling it gives a narrow table, are left out: narrower than the width at which it switches to cards (640px by default), the rows become cards.
- The `<select>` for sorting in card mode shows a list of the options below the field.
- `active:scale-[…]` shrinks only the button's background and does not change the text size (GPUI has no `transform`).
- Text colors that change on hover change at once (`transition-colors` moves only the background colors).
- A row that leaves the visible area while it is moving because of a sort is drawn until it is out. `Sparkline` draws its line again when its row comes back into the visible area (GPUI builds only the visible rows).
- Dates are shown as `M/D/YYYY` in UTC (`toLocaleDateString()` uses the browser's locale and time zone). Sort and search are the same as in EasyUI. Text sorts in the same order as `localeCompare(…, { numeric: true, sensitivity: "base" })` for Latin letters, digits, spaces and symbols, and in character code order for other characters.
- Moving the table's scrolling box with the arrow keys, PageDown and so on moves it at once (not smoothly as in Chrome). The amounts are the same as in Chrome: 40px for the arrows, 87.5% of the box's height for PageUp and PageDown.
- The letter spacing texts inherit from easyui.site's `body` (-0.011em) is not applied, so texts are about 2% longer. `tracking-[-0.02em]` of the title in the gallery's demo is applied with `text::TrackedText`.
- `useReducedMotion` is not followed (GPUI does not read the system's setting).

### Advanced Data Table

- Only the arrangement of EasyUI's `AdvancedDataTable` was built (toolbar, filter chips, table, pagination). `DataTableToolbar`, `DataTableFilters`, `DataTableContent` and `DataTablePagination` cannot be put together in another order, and there is no `useDataTable`. Their props became the table's builder methods (`empty_title`, `empty_description`, `page_size_options`).
- All the rows of a page are drawn, without `uniform_list`: a page has at most 50 rows (EasyUI's largest page size), the table has no scrolling of its own, and the rows differ in height (an opened detail, the "New" mark).
- Column widths are decided as the browser lays out a table (each column as wide as its widest cell, the width left over shared in proportion to those widths) from the widths measured in the previous frame. The first frame after the content changes may be drawn with the widths of the previous content.
- The checkboxes and the `<select>` for the rows per page are drawn in the shape and colors of Chrome's controls on macOS, following the color scheme easyui.site gives its page (`color-scheme: dark` in the dark colors). The checkbox is white with a gray edge (dark gray with a light gray edge in the dark colors); its edge gets darker (lighter) under the pointer, and when checked it is filled with `accent-color` (the text color). The `<select>` is as wide as its longest option and has Chrome's arrow. Other browsers and OSes give them a different shape. The `<select>` shows a list of the options below the field.
- The column menu is drawn on top of everything and is not cut by the table's rounded corners. GPUI puts an element drawn on top at the end of the Tab order, so `overlay::popover_tab` makes the menu's checkboxes come after the column button. However, Shift+Tab from the element after the menu goes back to the column button, not to the last checkbox.
- `whileTap={{ scale: 0.96 }}` shrinks only the button's background and edge; the sizes of the icon and the text do not change.
- `title` tooltips, `aria-*`, `accentColor` (EasyUI puts it in a CSS variable that nothing reads), `priority` (EasyUI reads it nowhere) and `className` are left out.
- The title's `tracking-tight` is drawn with `truncate` of `text::TrackedText`, which applies letter spacing and cuts with "…". The letter spacing texts inherit from `body` (-0.011em) is not applied, so texts are about 2% longer.
- `useReducedMotion` is not followed.

### Schedule Planner

- The day headers of the time grid are a separate row above the hours instead of `sticky top-0` inside the scrolled area. It looks the same. The time grid draws easyui.site's 6px scrollbar (`::-webkit-scrollbar`) at its right edge, extending up alongside the day headers. When the agenda is beside the calendar (`xl`), no scrollbar is drawn for the agenda's scrolling.
- Titles cut with "…" are cut at the width their box had in the previous frame. In the first frame after the width changes, they are cut at the old width.
- The weeks of the month view are all as tall as the day with the most tasks (at least 96px) instead of `grid-rows-6`, because taffy gives no height to `minmax(0, 1fr)` rows in a grid whose height is not set.
- The dialog's Date, Start and Duration fields are text fields where `YYYY-MM-DD`, `HH:MM` and a number are typed (GPUI has no components for picking a date or a time). Duration changes by 15 with ↑ and ↓, as the number field does. When a value cannot be read, the task's value is not changed.
- `scale` is drawn on backgrounds only. A pressed button, a row of the agenda (`agenda`) being dragged (1.02 of `whileDrag`) and the chosen color swatch change the size of their background and edge, not of their text. The dialog's `scale` of 0.96 is not drawn (its fading in and its rise of 8px are). The `layoutId` highlight of the Day, Week and Month switch moves to the tab's position measured in the previous frame.
- `ring-inset` of the time blocks is a 1px edge laid over the block. What is behind the dialog is not blurred (`backdrop-blur-xs`).
- The stripes of the bar in the week's overview (`week_overview`) are drawn as polygons clipped to each rounded segment.
- `tracking-*` is applied with `text::TrackedText` to the one-line texts that have it (the month's title, the days of the week, ALL DAY, the agenda's date, the overview's heading). The letter spacing the other texts inherit from `body` (-0.011em) is not applied, so texts are about 2% longer.
- The `title` and `aria-*` attributes, `className` and `reducedMotion` of `MotionConfig` are left out.
- In framer-motion's `Reorder.Item`, a row that is let go settles with the velocity of the drag; here it settles from a velocity of 0.

### AI Response

- Text is laid out as one box per word, and lines wrap between the boxes, so that inline code, links and bold can each have their own typeface, size and background (one GPUI text element has only one size). As a result, a space at the start of a wrapped line does not disappear, a word longer than the line overflows it, and the words in a line are aligned to the vertical center of the line instead of to one baseline.
- A link's underline appears where GPUI draws it (`underline-offset` cannot be set). The dotted underline of a link that is not allowed is solid.
- Table cells do not wrap. A table wider than the answer scrolls sideways. Column widths are shared in proportion to the widest cells, and those widths are measured in the previous frame.
- A list's numbers are drawn as text before each item, aligned to the right inside the list's left padding. The discs of `list-disc` are circles of the size Chrome draws. Both are placed at the vertical middle of the item's first line.
- When a table or code overflows sideways and scrolls, easyui.site's 6px scrollbar is not drawn.
- Letter spacing is applied to each word's box with `text::TrackedText` (the headings' `tracking-[-0.02em]`, the -0.011em easyui.site gives `p`, and the content's `tracking-[-0.003em]` as inherited by quotes, lists, tables and inline code). `tracking-[-0.01em]` of the header's title is applied with `truncate` of `TrackedText`. Links (`TrackedText` does not draw underlines), the code block, the sources and the buttons have no letter spacing and are a little longer than on easyui.site.
- The conic gradient of the round mark is drawn as 120 wedges. The ring inside it is a 1px edge.
- The shimmering "Thinking" text changes color character by character. Each character takes the color of the moving gradient at that character's middle (GPUI has no `background-clip: text`).
- `active:scale` shrinks a button's background, and the icon of an icon-only button. It does not change the text size.
- Of the code's `:focus-visible` outline, only the top side is left by the code block's `overflow-hidden`, so it is drawn as that side. Moving the code with ← and → moves it 40px at a time, at once (not smoothly as in Chrome).
- Tab does not stop at a table that scrolls sideways. Since Chrome 130, Tab also stops at a scrolling box with no focusable element inside, but EasyUI's table has no `tabIndex`, and the behavior differs by browser.
- Links open with `cx.open_url`. `title` tooltips, `aria-*`, `sourceType` (EasyUI shows it nowhere) and `className` are left out.
- `useReducedMotion` is not followed.

## Visual comparison with the demo

This section is the comparison in the build made before the shared parts were merged. The present state is in "Comparison after merging the shared parts".

How it was compared: the gallery's window was captured with `EGPUI_SHOT` and `EGPUI_SCRIPT`, easyui.site was opened in Chrome with the demo's panel widened to 916px, the same as in the gallery, and the numbers from `getBoundingClientRect()` and `getComputedStyle()` and the positions of the images' pixels were compared. Both the dark and the light colors were compared. For the motion, easyui.site was opened in a tab where `prefers-reduced-motion` had been replaced, the values of every frame after a press were recorded, and they were compared with the values of the spring formulas in the gallery's `motion`. An image of the gallery captured within 150ms of a press can show the shape from before the press, so a shape partway through was compared by image in only one place, and elsewhere the final shapes were compared by image.

### Data Table

- What was the same: the search field, the heights of the header row and the rows, the footer row, the text of "Show more", the colors of selected rows and of hover, Sparkline's colors, and the light theme.
- What was fixed:
  - With `index.css`, easyui.site shows a 6px scrollbar on every scrolling box (the track is `bg`, the thumb is `border` with round ends, `border-hover` over the thumb). This scrollbar is now drawn at the right edge of the rows, and the rows are 6px narrower while it shows. The thumb is about 338px long, the same as in the demo.
  - The column widths were not in the proportions of the grid's `minmax(0, 1.8fr)` (the 24px of the cells' left and right padding was added to the flex basis of 0). The cells were put in column boxes with no padding. The right edges of the Revenue and Orders columns now match the demo within 1px (before the fix they were 8px and 4.6px to the left).
- Motion: the rows' motion in a sort was measured at every frame in the demo. The gallery's `Spring::from_duration(0.55, 0.04)` (the same values as in the source) matches the demo within 0.03, allowing for an offset of about 8ms.
- Remaining differences: none (apart from those written in "Differences from EasyUI").

### Advanced Data Table

- What was the same: the toolbar, the filter row, the rows' height, the columns' positions, the opened detail area's height of 192px, and the light theme.
- What was fixed:
  - The gallery's page was centered with `mx-auto`, as in the demo.
  - The checkboxes and the select were given the colors Chrome uses with `color-scheme: dark`, which easyui.site puts on `<html>` in the dark colors (background #3b3b3b, edge #858585, #acacac under the pointer; in the light colors white, #767676, #4f4f4f). The select was made as wide as its longest option, with Chrome's arrow. Its size is the same as in the demo, 49.5 × 27.5px.
  - The table's checkboxes were placed at the top of a 20.5px line, as Chrome places them. The header row became 48.5px, the same as in the demo.
  - When "Reset" appeared, the gaps between the filter chips closed. When an auto margin takes the leftover width of a row, taffy 0.9 does not apply that row's `gap`. "Reset" was put in a box that takes the leftover width and aligns it to the right.
  - The rings of the checkboxes and the select, which have a border, are drawn outside the border with `focus::outline_with_border`.
- Motion: the detail area's height (0 → 192px) and the arrow's rotation (0 → 90°) were measured at every frame in the demo. The height matches with the same spring as in the source (stiffness 300, damping 32, mass 0.6), allowing for an offset of about 16ms. The arrow uses the same spring too, and in the demo it starts turning about 1 frame later than the height.
- Remaining differences: the title's `tracking-tight` (GPUI has no setting for letter spacing). The checkboxes and the select are drawn in the shape of Chrome on macOS, so they differ from how other browsers look.

### Schedule Planner

- What was the same: the week view's time grid, the colors and gradients of the task blocks, the day headers, the agenda, and the light theme.
- What was fixed:
  - A 6px scrollbar is drawn at the right edge of the time grid, extending up alongside the day headers, and the columns are 6px narrower.
  - Task titles had no "…". GPUI cuts text that does not wrap at the width it is given when it is first laid out, and does not add the "…" of `truncate` in a box whose width is set by flex. They were changed to `data::truncated`, which lays the text out at the previous frame's width (the week's blocks, the month's bars, the agenda). The text became "Tree qns c…", the same as in the demo.
  - The weeks overlapped in the month view. taffy 0.9 gives no height to `minmax(0, 1fr)` rows in a grid whose height is not set. The weeks were made as tall as the day with the most tasks (130.25px, the same as in the demo).
  - The toolbar's buttons were only 1px apart, and their right edge ended 48px inside (because of the heading's `mr-auto`, taffy does not apply the `gap`). The heading was made to take the leftover width, and the gap became 12px, the same as in the demo.
  - The rings of boxes with a border (the add button, the dialog's fields, Cancel, the completion circle, the previous-day button) are drawn outside the border.
- Motion: the motion of the selection mark of Day, Week and Month was measured at every frame in the demo. The gallery's `Spring::SNAPPY` (stiffness 380, damping 30, mass 0.5) matches within 0.03 when shifted by 1 frame (17ms).
- Remaining differences: the buttons' text has no letter spacing, so the positions of the toolbar's buttons differ by a few px.

### AI Response

- What was the same: the row that switches the state at the top, the sizes and colors of the headings and the body text, the quotes, the code block, the list of sources, the buttons at the bottom, and the light theme.
- What was fixed:
  - The gallery's page was centered (the demo is `max-w-2xl mx-auto`).
  - The "Used 3 tools" and "Sources" buttons stretched to the full width. The element outside them was made a flex, which gave them the width of their content (`inline-flex`).
  - Where `ring-1` was drawn with a spread shadow (inline code, the error box, the table, the code block, the tool buttons), it is now drawn as a border line, because GPUI's shadow also paints under a translucent background.
  - The bullets are now the circles Chrome draws (5.5px in diameter, at the vertical middle of the line). Before, they were the character `•` and smaller than in the demo.
- Motion: the height of the list that opens when "Used 3 tools" is pressed (0 → 92.3px) was measured at every frame in the demo. The gallery's `Spring::from_duration(0.4, 0.)` (`{ type: "spring", duration: 0.4, bounce: 0 }` in the source) matches within 0.02 when delayed by 16ms. In the gallery's images too, it was around 60px at 106ms (58.3px in the demo) and 92.5px at the end (92.3px in the demo).
- Remaining differences: there is no letter spacing (-0.011em of `p`, -0.02em of h3), so fewer characters fit in a line, and "motion" in the first paragraph goes to the next line. The "Used 3 tools" button is also 2px wider. The scrollbar for a table or code that overflows sideways is not drawn (in easyui.site's demo, they do not overflow).

## Comparison after merging the shared parts

They were compared again at 63deb53 of `feat/easyui-all` (after 4 sessions had merged the shared parts).

How it was compared: the gallery's panel (980px, with the content placed at its own width in the center of `min-h 440` and `p-8`) and easyui.site's Preview panel, set to 980px with JS, were compared by position from the panel's top left, in both the dark theme and the light theme. For the motion, easyui.site was opened in a tab where `prefers-reduced-motion` had been replaced and recorded at every frame; the gallery wrote out the time of the press and the values of each frame with temporary code (not committed), and these were compared with the spring formulas. This was because, during this time, the other groups' builds brought the load average to 50 to 77, the gallery's frames came 65 to 130ms apart, and an image meant for 120ms after a press showed the shape of about 260ms.

How letter spacing is handled: the original code's `tracking-*` was applied to one-line texts with `text::TrackedText`, and in AI Response's body the word boxes were made `TrackedText`, with the -0.011em of `p` applied too. The letter spacing the other texts inherit from `body` and `p` is not applied, as in merge-text (the doc of `src/lib.rs`). Texts with a strikethrough or an underline cannot have letter spacing, because `TrackedText` does not draw the lines. The 2 titles cut with "…" (Advanced Data Table's and that of AI Response's header) were given letter spacing after the integrator added `TrackedText::truncate` (`0d02144`).

### Data Table

- What was the same: the positions and sizes of the title, the description, the search field, the table, the columns and the footer row, the colors of the dark and light themes, and the scrollbar. The motion of sorting: when Orders is pressed while sorted by Revenue descending, in both the demo and the gallery the rows that leave disappear in place in 0.15 seconds, the rows that enter appear at the positions where they come to rest, and the rows present in both move. A moving row (Bamboo Shelf, 341 → 906.9px) was measured at every frame in the demo, and it matched the gallery's `Spring::from_duration(0.55, 0.04)` within 0.03, allowing for an offset of 8 to 16ms.
- What was fixed: `tracking-[-0.02em]` was applied to the title "Top products" of the gallery's page.
- Remaining differences and reasons: the description and the cells' text do not have the letter spacing inherited from `body` and `p`, and the description is about 10px longer than in the demo.

### Advanced Data Table

- What was the same: the card's position (56px from the top of the panel) and width of 896px, the positions of the title, the search field, the columns and the rows (within 2px), the rows' height of 51px, the colors of the dark and light themes, the look with rows selected, the column menu's position and size (718 to 908px, 117 to 302px), and the grid view. The detail area: the gallery's internal values were 0 at 8ms after the press, 0.48 at 88ms and 0.757 at 153ms, which match the spring formula (stiffness 300, damping 32, mass 0.6). The final height is also the same as before.
- What was fixed: `ButtonLook` draws the border only on the background's box, so buttons sized by their padding were smaller by the border. The border's 1px was added to the padding of Export and Delete (26px in the demo, 24px in the gallery), the pagination (28px in the demo, 26px in the gallery) and Clear filters. The bar shown while rows are selected became 48px, the same as in the demo (46px before), and the card's height became 486px, the same as in the demo. `tracking-tight` was applied to the title "Component Registry" with `TrackedText::truncate`, and the title's width became 128.03px against the demo's 128.02px (134.3px before).
- Remaining differences and reasons: texts do not have the letter spacing inherited from `body`.

### Schedule Planner

- What was the same: the week view's positions and colors (dark and light), the time grid's scrollbar, the titles cut with "…", the Month view (including the weeks' height), the agenda's rows (around 57px tall, 63px apart, within 0.5px), and the week's overview. The highlight of the view tabs (which had been switched to `layout::animate_bounds`): from the frame in which it starts to move, the gallery's internal values match the formula of `Spring::SNAPPY` within 0.0014.
- What was fixed: the one-line texts with `tracking-*` (the month's title -0.025em, the days of the week 0.06em, ALL DAY 0.05em, the agenda's date and the overview's heading -0.025em) are drawn with `TrackedText`. The month's title is now at 53.5 to 197px and "SUN" at 109 to 134px, the same as in the demo.
- Remaining differences and reasons: the toolbar's buttons are about 6px to the left of the demo's, because the buttons' text does not have the letter spacing inherited from `body` and the buttons are wider.

### AI Response

- What was the same: the positions of the row that switches the state, the card, the header, the headings, the quotes, the code block, the lists, the sources and the buttons at the bottom (dark and light). The look with the list of tools opened (30.6px between rows). The code of the motion (`motion::animate_from` and `Spring::from_duration(0.4, 0.)`) is the same as in the earlier comparison, and `motion::animate` has not changed either.
- What was fixed: the body's letter spacing was applied to each word's box in the same px as in the demo (headings -0.02em, paragraphs -0.1595px, quotes, lists, tables and inline code -0.0435px). The first paragraph now wraps as in the demo ("motion" fits in the first line), and the widths of the lines of the headings, quotes and lists match the demo. `tracking-[-0.01em]` was applied to the header's title "Assistant" with `TrackedText::truncate`; its width became 56.07px against the demo's 56.05px, and the distance to "Claude 3.7 Sonnet" on its right became 66.5px against the demo's 66.05px (the image was measured in steps of 0.5px).
- Remaining differences and reasons: the text of links (their underline is drawn by the parent element, so they cannot be `TrackedText`), the code block, the sources' titles and descriptions, and the buttons have no letter spacing, and the sources' descriptions are 14px longer than in the demo.

## Decisions and reasons

- **Data Table is drawn with `uniform_list`, and Advanced Data Table draws all the rows of a page**: in Data Table, "Show more" can add any number of rows, so it uses `uniform_list`, which builds only the visible rows. In exchange, the cells' text cannot wrap. Advanced Data Table is limited to 50 rows by its pages and its rows differ in height, so its rows are laid out as ordinary elements.
- **Tailwind's `sm:` and `xl:` are decided by the window's width**: GPUI has no media queries, so they are decided by the width of `window.viewport_size()` (`sm` is 640px, `xl` is 1280px). Only Data Table's switch to cards compares the table's width, not the window's, with `card_breakpoint` (640px by default).
- **A click on a time block of Schedule Planner is left behaving as on easyui.site**: on easyui.site, clicking a time block without moving it opens a dialog that has that task's values filled in but is titled "Schedule task" and has no Delete button. The block's `pointerup` opens the edit dialog, then the same click propagates to the day's column and turns it into the dialog for a new task, while the dialog that is already open keeps its fields' first values. This was checked by opening easyui.site in Chrome (with "Tree revn" at 12:30, the fields showed Start 12:30 and Duration 105). GPUI's click propagation gives the same order, so that result was copied. Saving adds a new task with the same values instead of editing. When a block is moved within the same day's column and let go, the click also propagates to the column and the dialog for a new task opens (this behavior was read from the code and not tried on the site).
- **Schedule Planner's operations were checked with temporary code**: temporary code that calls the functions behind the operations every 0.4 seconds right after the gallery opens was added, run for 25 seconds, and made to write out the results (because in some runs the gallery took a few seconds to draw its first frame). The output confirmed that the following change as the original code's values say: moving a block (it does not move for the first 4px, it can cross days, it moves in steps of 15 minutes), stretching it at its bottom edge, the dialog when it is only pressed, saving, saving with an empty title (nothing happens), editing, deleting, reordering the agenda (past the middle of a row the time slots are swapped, and when let go the row settles with a spring), switching between Day, Week and Month, and previous, next and Today. In doing so, the highlight of Day, Week and Month was found to be 9px out of place and was fixed (the same cause as suggestion 1 below). The checking code was removed before the commit.

- **A click by key is stopped by the group's `tab_button`**: GPUI runs the click handler of the focused element when Enter or Space is released. Before the release is handled, `tab_button` uses `focus::accepts_click` to see whether that key was pressed on this element, and stops the click if it was not (so that the Enter that closed a dialog does not press the button the focus returns to). All of the group's buttons go through `tab_button`.
- **`<select>` shows its ring also when the focus came from a press**: when the `<select>` of easyui.site's Data Table and Advanced Data Table was pressed in Chrome, `:focus-visible` became true and the ring showed. For checkboxes and buttons, `:focus-visible` stayed false when they were pressed. So the group's `NativeSelect` shows its ring whenever it has the focus, as text fields do.
- **Tab stops at Data Table's scrolling box, before the header**: in EasyUI, the scrolling box that holds the header and the rows has `tabIndex={0}`. So the element that wraps the header and the rows was made to hold the focus. The `overflow-hidden` outside the box leaves only the bottom side of the `:focus-visible` outline (when there is a footer row below), so only that side is drawn.

## Suggestions for the shared parts

These are the points the integrator is asked to fix. They were not fixed inside the group. Items 1 to 4 and 6 to 11 were done when the shared parts were merged (`docs/porting/merge.md`). Item 13 was done as `text::TrackedText::truncate` (`4650dfe`, `0d02144`). For item 5, it was decided not to add `test-support`. As for item 12, even after the changes to how the images are captured (up to `5673638`), an image captured right after a press shows a later shape when the load average is high.

1. **Add `top_0()` and `left_0()` to the canvas of `pressable::measure`**: in GPUI (taffy), a child with `absolute()` and no position is placed not at its parent's top left but at its place in the flow, inside the parent's padding. `size_full()` gives it the right size, but the measured `origin` is off by the parent's padding. `liquid_ripple_button` and `magnetic_button` use the measured position. Inside the group, the canvases whose measured position is used (Schedule Planner's and that of the group's `NativeSelect`) were fixed. Before the fix, pressing about the rightmost 12px of a `NativeSelect` field closed its list. Canvases of which only the size is used were left as they were.
2. **Move the CSS color transition to `motion`**: when a state changes, `data::transition_color` moves from the present color to the next, mixing them with `motion::mix_css`. `motion::animate` mixes with `motion::mix`, so other groups that copy CSS's `transition-colors` can use it too.
3. **Add arcs (`A`) to `vector::parse_path`**: `data::parse_path` reads every command, including `A`. If this is added to `vector`, there can be one way of reading the group's icons.
4. **Move Tailwind's `tabular-nums` and `shadow-*` to `tailwind` or `theme`**: `data::tabular_nums` (`tnum`, the font feature that makes digits the same width) and `data::TwShadow` (the values of `shadow-xs`, `shadow-sm` and `shadow-xl`) are values that other groups use too.
5. **Add `test-support` of `gpui` to test operations**: with GPUI's `TestAppContext`, operations such as pressing and dragging could be checked in tests. On this Mac, enabling `gpui/test-support` with `--offline` needed dependencies that are not in `Cargo.lock`, and the build failed. The integrator should decide whether to add it to dev-dependencies.
6. **Move the keys of links and checkboxes to `focus`**: in the browser, an `<a href>` is pressed only by Enter, and an `<input type="checkbox">` only by Space. GPUI runs the click handler for either key, so the group tells them apart with `data::clicked_by(event, KeyboardButton::Enter)`. The other groups' links and checkboxes need this too.
7. **Move the function that scrolls by key to `focus`**: `data::scroll_by_key` moves a scrolling box with `tabIndex={0}` by key, by the same amounts as Chrome (40px for the arrows, 87.5% of the box for PageUp and PageDown, to the ends for Home and End, one screen for Space). GPUI does not move a focused scrolling box by key, so the other groups' boxes with `tabIndex={0}` need this too.
8. **Move `overlay::popover_tab` to `focus`**: it is a function in group overlays' module, but group data's Advanced Data Table also uses it to correct the Tab order of a menu drawn on top. It would be good to put it in `focus` as shared handling for components that have a menu drawn with `deferred`.
9. **Move `data::Scrollbar` to the shared parts**: easyui.site shows a 6px scrollbar on every scrolling box with `::-webkit-scrollbar`. Combobox of group inputs draws one itself too. The colors of the track and the thumb, the thumb's length (the box's height² ÷ the content's height, at least 6px), dragging it and pressing the track, and cutting it by the rounded corners can be made one.
10. **Move `data::truncated` to the shared parts**: in GPUI 0.2.2, text that does not wrap is cut at the width it is given when it is first laid out, so in a box whose width is set by flex, the "…" of `truncate()` is not added. `truncated` lays the text out again at the width measured in the previous frame. The other groups' texts cut with "…" need this too.
11. **Add to the table "What GPUI 0.2.2 lacks" in `AGENTS.md`**: (a) when an auto margin (`mr-auto`, `ml-auto`) takes the leftover width of a row, taffy 0.9 lays the row out without its `gap`. Copy it with a `flex_grow` box that takes the leftover width. (b) In a grid whose height is not set, the rows of `grid_rows(n)` (`minmax(0, 1fr)`) get a height of 0 and their content overlaps. (c) When `minmax(0, fr)` columns are copied with a flex basis of 0, each column's left and right padding is added to the basis and the proportions are off. Put the cells in column boxes with no padding.
12. **The images of `examples/gallery/shot.rs`**: at 78742bb too, a captured image came out all white once, and once the whole image had a color as if a light gray were laid over it. Capturing again fixed it. Also, an image captured within 150ms of a `click` sometimes showed the shape from before the press.

13. **Add letter spacing to `truncate::TruncatedText`**: `tracking-*` cannot be applied to texts cut with "…". This is why Advanced Data Table's title (`tracking-tight`) and the title of AI Response's header (`tracking-[-0.01em]`) have no letter spacing. If `TruncatedText` could lay out and cut with `text::TrackedLine`, both could be applied.

## commit

- `ee07841` Build Data Table
- `9aa4834` Build Advanced Data Table
- `8cd63e1` Build AI Response
- `a8d0d7e` Build Schedule Planner (includes the change that added a shadow setting to the group's `ButtonLook`)
- `739a633` Make the group's select measure its field's bounds from the top left
- `f306c9a` Make the group's buttons show the focus ring only when the focus arrives by key
- `8b698ab` Match Data Table's keyboard operation and focus rings to EasyUI
- `1e187cf` Match Advanced Data Table's keyboard operation and focus rings to EasyUI
- `bf32c5f` Show Schedule Planner's focus rings only when the focus arrives by key
- `6f7086e` Match AI Response's keyboard operation and focus rings to EasyUI
- `b121b60` Draw easyui.site's scrollbar on Data Table's rows
- `533e1ba` Match Schedule Planner's look to easyui.site's demo
- `5d4186f` Match Advanced Data Table's look to easyui.site's demo
- `642b8de` Match AI Response's look to easyui.site's demo
- `f012448` Make the gap between Schedule Planner's toolbar buttons 12px, the same as in the demo
- `9642bbb` Keep the gaps in Advanced Data Table's filter row when Reset appears
- `58a72c4` Share Data Table's column widths in the same proportions as the grid's minmax(0, fr)
- `3081cf6` Apply tracking-[-0.02em] to the title of Data Table's demo
- `c41e391` Make Advanced Data Table's bordered buttons the same size as in the demo
- `a1616d1` Draw Schedule Planner's tracking-* with text::TrackedText
- `4636eed` Write in Advanced Data Table's doc why the title has no letter spacing
- `6693c3a` Apply the same letter spacing as the demo to AI Response's body
- `60562de` Write in Data Table's doc that body's letter spacing is not applied
- `b079c36` Add the comparison after merging the shared parts to the report of group data
- `8858e5b` Apply tracking-tight to Advanced Data Table's title
- `19beb0f` Apply tracking-[-0.01em] to the title of AI Response's header
