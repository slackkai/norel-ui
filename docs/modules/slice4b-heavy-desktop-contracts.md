# Slice 4B Frozen Contract — Heavy Desktop Kit Wrappers (Dock · Diff · Date/Time · Color · Accordion · Pagination · Rating · HoverCard), Registry `53 → 63`, Focus-Ring Gap Fix, Studio & 4th Example

> **Single Source of Truth.** Authored by `arch-s4b-opus` (Lead Architect & Aesthetic Director) after reading
> the real `gpui-component-0.12.0` / `gpui-base-0.12.0` sources in
> `%USERPROFILE%\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\`. Every upstream signature below was verified in source
> (file:line cited). Where a detail could not be verified statically it is marked **VERIFY** with a frozen fallback.
> Workers MUST NOT invent APIs outside this document; deviations need a board post to `@arch-s4b-opus` first.

---

## 0. Global red lines & budgets (non-negotiable)

| Rule | Limit |
|---|---|
| `unsafe` | **0** (`#![forbid(unsafe_code)]` stays in `norel-ui/src/lib.rs`) |
| `unwrap()` / `expect()` / `todo!` / `dbg!` in non-test code | **0** (use `let … else`, `if let`, `unwrap_or*`, `.ok()`) |
| `PresetId` in `foundation/norel-ui/src/**` non-test code | **0** — every visual decision derives from `StyleSpec` tokens (`border_style`, `card_style`, `card_shadow`, `overlay_shadow`, `use_mono_ui`, `use_serif_headings`, `specular_rim_alpha`, `radius.*`, `spacing.*`, `colors.*`) |
| `syntect` in `Cargo.lock` | **0** — never call `DiffState::with_syntax_highlighter`/`set_syntax_highlighter`; always `Diff::syntax_highlight(false)` |
| New crates / Cargo deps | **0** (no `jiff` dep: use inherent methods on inferred `civil::Date` values, see §1.3.4) |
| Permanent `.rounded(..)` + `.overflow_hidden()` on the same element (`FastRoundedClip`) | **0** — see §0.1 |
| `window.paint_path` | **0** new call sites |
| Idle CPU (settled, Release) | **0.00 %** — no timers, no looping animations; springs/transitions only while moving |
| File length | **≤ 450 physical lines** per `.rs` (target budgets per file below are tighter) |
| Function body | **≤ 100 lines** (clippy `too_many_lines`); aim ≤ 90 physical lines |
| Enum variant additions to the 8 differentiation enums (`ShellLayoutKind`, `NavStyle`, `CardStyle`, `ButtonStyle`, `InputStyle`, `SwitchStyle`, `BorderStyle`, `InteractionSignature`) | **0** |
| `cargo fmt`, `clippy -D warnings` (both backends), `tools/check_workspace.ps1 -RequireDualBackend` | **17/17 PASS** at the end of every wave |

### 0.1 The clip rule (verified, critical)

`gpui-base` applies `.overflow_hidden()` itself around **every** dock hook it renders:
`TabGroup::render` → `renderer.frame(..).flex().flex_col().size_full().overflow_hidden()` and the content frame
likewise (`gpui-base-0.12.0/src/dock/tab_group.rs:691-728`); the dock-area frame/center/split frames are clipped by base
(`gpui-component-0.12.0/src/dock/dock.rs:50-52` comment "the row, the fill and the clip are base's"). Therefore:

* **NEVER** call `.rounded(..)` on anything returned from `DockAreaRenderer::{frame, center_frame, split_frame}` or
  `TabGroupRenderer::{frame, content_frame}`. All tab groups inside a dock are **square**.
* Rounding lives only on the **outer** `NorelDockFrame` card, which is **not** `overflow_hidden`; the `DockArea` body is
  inset concentrically (§0.2).
* Same pattern for `Diff` (root is `v_flex().border_1()` + internal scrolling list, `diff/mod.rs:932-944`), `Accordion`
  (`bordered: true` default → `.border_1().rounded(radius_lg).overflow_hidden()`, `accordion.rs:38,109-114`) and
  `HoverCard` (content container gets `.overflow_hidden()`, `hover_card.rs:154-160`).

### 0.2 Concentric structural inset (shared formula, all frames)

```rust
/// Inset that keeps a square, clipped body fully inside a rounded card of radius `r`.
pub(crate) fn concentric_inset_px(radius_px: f32, border_px: f32) -> f32 {
    (radius_px * 0.3).ceil() + border_px   // 0.3 ≥ 1 - 1/√2 ≈ 0.293
}
```
Defined **once** in `dock_skin_style.rs` as `pub(crate)` and reused (via `crate::dock_skin_style::concentric_inset_px`)
by `diff_view.rs`. The datetime/extras worker defines a private copy in `extras_style.rs` (to keep Wave 1 files
independent); both must return identical values (unit-tested: Swiss `0→2`, Precision `6→3`, Tonal `20→6`,
Atmosphere `14→6`, Tactile `8→4`, Ceramic `16→6`, Terminal `2→2`, Paper `2→2` (TopBottomOnly counts as 1px)).

### 0.3 Shared card chrome (reuse, do not re-derive)

All new card-like frames (`NorelDockFrame`, `NorelDiffFrame`, `NorelCalendarFrame`, `NorelAccordion`) MUST build their
outer card through the existing crate-private pipeline used by `NorelSurface`:

```rust
use crate::surface_style::{SurfaceRequest, resolve_surface_visual};   // pub(crate)
use crate::surface::paint_surface_container;                          // pub(crate)
let visual = resolve_surface_visual(&preset.style, &preset.feedback, SurfaceRequest {
    level: SurfaceLevel::Default, is_card: true, card_style_override: None,
    specular_rim_override: None, scope: scope.unwrap_or_default(), backdrop,
});
// visual.radius / visual.border_kind give the concentric inset; paint_surface_container(visual, fg, false, style, children)
```
This guarantees identical `HardOffset` (Swiss), `SoftSculpted` (Ceramic), `SpecularGlass` rim (Atmosphere),
`BeveledChassis` lip (Tactile), `EditorialRule` top/bottom rules (Paper), `HairlineBox` (Precision/Terminal) and
`BorderlessTonal` (Tonal) behaviour, opaque-under-hard-offset invariant included.
Preset/backdrop resolution: `crate::scope::{resolve_scoped_preset, scoped_backdrop}` exactly like `picker.rs:206-207`.

---

## 1. Verified upstream findings (Step 1)

### 1.1 Dock (`gpui-component-0.12.0/src/dock/`, `gpui-base-0.12.0/src/dock/`)

* `gpui_kit::component::dock` re-exports **everything** from `gpui_base::dock` (`dock/mod.rs:50-57`), incl.
  `DockArea, DockAreaRenderer, DockContext, DockPlacement, DockLayout, DockState, DragPanel, AnyDrag, DropIndicator,
  NodeId, PanelId, PanelState, PanelRegistry, TabGroup, TabGroupContext, TabGroupRenderer, CLOSED_BOTTOM_STRIP,
  register_panel`, plus `BasePanel` (= base `Panel`), `BasePanelView`, and the presentation layer
  `Panel, PanelView, PanelHandle, panel_handle, PanelStyle, TitleStyle, PanelControl, DockSkin, DockToggleEvent,
  DragPanelPreview`.
* `DockArea::new(id: impl Into<SharedString>, version: Option<usize>, _window: &mut Window, cx: &mut Context<DockArea>) -> Self`
  and `DockArea::with_renderer(self, renderer: Rc<dyn DockAreaRenderer>) -> Self` (`dock_area.rs:126,154`). The renderer
  also supplies every group's `TabGroupRenderer`.
* `trait DockAreaRenderer: 'static` (`dock_area.rs:1911-2018`), all methods defaulted except `tab_group_renderer`:
  ```rust
  fn frame(&self, window: &mut Window, cx: &mut App) -> Stateful<Div>;
  fn split_frame(&self, node: NodeId, axis: Axis, window: &mut Window, cx: &mut App) -> Stateful<Div>;
  fn center_frame(&self, window: &mut Window, cx: &mut App) -> Stateful<Div>;
  fn render_split_handle(&self, handle: &ResizeHandleContext, window: &mut Window, cx: &mut App) -> Option<AnyElement>; // None = base 1px line
  fn closed_dock_extent(&self, placement: DockPlacement) -> Pixels;                        // default: Bottom=CLOSED_BOTTOM_STRIP(29px)
  fn render_dock(&self, dock: &DockContext, content: AnyElement, window: &mut Window, cx: &mut App) -> AnyElement;
  fn build_placeholder(&self, state: &PanelState, window: &mut Window, cx: &mut App) -> Option<Arc<dyn PanelView>>;
  fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer>;                                  // REQUIRED
  ```
* `trait TabGroupRenderer: 'static` (`tab_group.rs:902-963`), only `render_tab_bar` required:
  ```rust
  fn frame(&self, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> Stateful<Div>;
  fn content_frame(&self, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> Stateful<Div>;
  fn render_tab_bar(&self, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> AnyElement;   // REQUIRED
  fn render_active_panel(&self, panel: AnyView, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> AnyElement;
  fn render_drop_indicator(&self, indicator: DropIndicator, window: &mut Window, cx: &mut App) -> Option<AnyElement>;
  fn render_empty(&self, group: &TabGroupContext, window: &mut Window, cx: &mut App) -> Option<AnyElement>;
  ```
* `TabGroupContext` (Clone) public API (`tab_group.rs:786-893`): `node() -> NodeId`, `panels() -> &[Arc<dyn PanelView>]`,
  `active_ix()`, `active_panel() -> Option<&Arc<..>>`, `drop_indicator()`, `is_zoomed()`, `is_collapsed()`,
  `is_closable()`, `is_panel_closable(PanelId, &App)`, `is_locked()`, `is_draggable()`, `is_droppable()`,
  `select_tab(ix, window, cx)`, `close(PanelId, window, cx)`, `toggle_zoom(window, cx)`,
  `drag_panel(ix, &App) -> Option<DragPanel>`, `drop_panel(DragPanel, Option<usize>, bool, window, cx)`,
  `drop_item(AnyDrag, Option<Placement>, window, cx)`.
* `ResizeHandleContext` (`gpui_kit::base`, `resizable/resize_handle.rs`): `axis()`, `edge()`, `is_active()`,
  `state() -> ResizeHandleState { Idle, Hovered, Pressed, Dragging }`.
* `DropIndicator`: `bounds()`, `placement()`, `from()`, `to() -> DropPlaceholderBounds { origin(), size() }`.
* `DockSkin::new(cx: &mut Context<DockArea>) -> Rc<DockSkin>`; `DockSkin::dock_area(..)` uses `.expect(..)` internally
  (`dock/mod.rs:197-214`) — **we must not copy that pattern** (see §2.1.3). `DockSkin` implements
  `DockAreaRenderer` publicly, so a decorator can delegate `render_dock` (resize handles + window-level resize
  tracker) to it. Its `TabGroupSkin` is `pub(crate)`; its `DragPanelPreview { panel }` field is private → we define our
  own preview view.
* **There is no `DockAreaRenderer`/`TabGroupRenderer` hook that needs `unsafe`.** A clean 8-language skin is possible.
* `DockState` is **not** a container: it is the persisted-schema struct
  `DockState::new(panel: PanelState, placement, size: Pixels, open: bool)` with getters `panel()/placement()/size()/open()`
  (`state.rs:27-58`). Live dock state is read from `DockArea::{is_dock_open, dock_size, has_dock, is_dock_collapsible}`
  and written via `toggle_dock / set_dock / set_center / set_dock_size / set_dock_collapsible / add_panel_view`.
* Panel traits: base `Panel: EventEmitter<PanelEvent> + Render + Focusable` with required `fn panel_name(&self) -> &'static str`
  and defaulted `visible/closable/zoomable/set_active/set_zoomed/on_added_to/on_removed/dump` (`gpui-base/dock/panel.rs:21-93`);
  presentation `Panel: BasePanel` with defaulted `tab_name/title/title_style/title_suffix/toolbar_buttons/dropdown_menu/
  zoom_control/inner_padding/title_bar` (`gpui-component/dock/panel.rs:71-149`). Wrap every panel with
  `panel_handle(entity) -> Arc<dyn BasePanelView>` so a skin can recover titles via `PanelHandle::of(&arc)`.
* Theme tokens consumed by upstream dock chrome are already projected by `theme_colors.rs`
  (`tab_bar`, `tab_active`, `drop_target`, `drag_border`, `border`).

### 1.2 Diff (`gpui-component-0.12.0/src/diff/`)

* `DiffFile::parse(patch: &str) -> Result<Vec<DiffFile>, DiffParseError>` and
  `DiffFile::parse_with(patch, DiffParseOptions::new().truncated_hunks(bool))` (`document.rs:437,444`).
  `DiffFile::{path(), status(), additions(), deletions(), is_binary(), language(), with_language(..)}`.
* `DiffState::new(files: impl IntoIterator<Item = DiffFile>, cx: &mut Context<DiffState>) -> Self` (`state.rs:273`),
  builders `with_mode(DiffMode)`, `with_context_lines(Option<usize>)`; live `set_mode(mode, cx)`, `mode()`,
  `files()`, `set_files(..)`, `next_change(cx)/previous_change(cx)`, `expand_unchanged/collapse_unchanged`.
* `#[non_exhaustive] enum DiffMode { Split, #[default] Unified }` (`mod.rs:103-111`) → matches need a `_` arm.
* `Diff::new(&Entity<DiffState>)` + `line_number(bool)`, `syntax_highlight(bool)` (**default true** → set false),
  `header_visible(bool)`, `sticky_header(bool)`, `hover_highlight(DiffHoverHighlight)`, `hunk_separator(DiffHunkSeparator)`,
  `change_indicator(DiffChangeIndicator)`, `change_background(bool)`, `soft_wrap(bool)`, `split_ratio(f32)`; `impl Styled`.
* Root chrome: `.bg(theme.background).text_sm().border_1().border_color(theme.border)` then `.refine_style(&props.style)`
  **last** (`mod.rs:932-944`) → caller `.border_0().bg(..)` wins. Root carries `Role::Document` + aria label. No rounding.
  Uses `theme.mono_font_family/mono_font_size` (projected by `theme_bridge.rs:183-185`).

### 1.3 Date & time (`gpui-component-0.12.0/src/time/`)

* `Calendar::new(&Entity<CalendarState>)`, `number_of_months(usize)`, `first_day_of_week(Weekday)`, `Sizable`, `Styled`
  (`calendar.rs:47-78`). Root: `.border_1().border_color(theme.border).rounded(theme.radius_lg).p_3().gap_0p5().w(248px×months)`
  then `.refine_style(&self.style)` **last** (`calendar.rs:199-209`) → caller style wins. **Calendar has no
  `.appearance()` and no `.refine_style()` builder** — styling is plain `Styled` on the wrapper. Day cells use
  `theme.radius`, `theme.tokens.primary`, `theme.accent`, `secondary_hover` (all projected).
* `CalendarState::new(window, cx)`, `set_date(impl Into<Date>, window, cx)`, `date() -> Date`, `today() -> civil::Date`,
  `select_date(civil::Date) -> bool`, `year_range(..)`, `disabled_matcher(..)` (`gpui-base/calendar.rs:186-390`).
  `Date::{Single(Option<civil::Date>), Range(..)}` with `format(&str) -> Option<SharedString>`, `is_some()`,
  `From<civil::Date>`, `From<(civil::Date, civil::Date)>`. `jiff` is **not** re-exported by `gpui_kit`.
* `DatePickerState::new(window, cx)` / `::range(window, cx)`, builders `date_format`, `time_precision`, `hour_cycle`,
  `number_of_months`, `first_day_of_week`, `disabled_matcher`; `date()`, `date_time()`, `set_date(..)`.
  `DatePicker::new(&state)` + `placeholder`, `cleanable`, `presets(Vec<DateRangePreset>)`, `number_of_months`,
  `appearance(bool)`; `impl Styled + Sizable + Disableable + Focusable + FocusableExt` (`date_picker.rs:541-671`).
  `appearance(false)` removes inner bg/border/rounded/focus ring; `.focus_ring(false)` disables the remaining ring;
  outer style is refined on the base element (`date_picker.rs:716`). Popup chrome = upstream `popover_style(cx)`
  (theme-projected; **no hook to restyle** — documented limitation).
* `TimeFieldState::new(window, cx).precision(TimePrecision::{Minute, Second}).hour_cycle(HourCycle::{H23, H12})`,
  `time()`, `set_time(..)`. `TimeField::new(&state)` + `invalid(bool)`, `Sizable`, `Disableable`, `Styled`; **no
  `appearance()`**. Root: `.bg(bg).border_1().border_color(theme.input).rounded(theme.radius).input_h(size)` +
  `focus_ring_style` when focused, then `.refine_style(&self.style)` **last** (`time_field.rs:102-141`) → a wrapper can
  null it with `.border_0().rounded(px(0.)).bg(transparent()).shadow(Vec::new())`.
* `FocusableExt` path: `gpui_kit::component::FocusableExt` (re-export of `gpui_base::FocusableExt`, `styled.rs:7`).

### 1.4 Color picker (`color_picker.rs`)

* `ColorPicker::new(&Entity<ColorPickerState>)` + `featured_colors(Vec<Hsla>)`, `icon(..)`, `label(..)`,
  `accessibility_label(..)`, `anchor(Anchor)`, `Sizable`, `Focusable`, `Styled` (`color_picker.rs:71-133,450-467`).
  **No `appearance()`**; the compact trigger is an internal `ColorPickerButton` swatch; popover is internal
  (`Popover::new("popover").w_72()`), theme-projected, not restylable. `ColorSelect::new(&state)` is the framed field
  variant (draws its own input border → **not used**).
* `ColorPickerState::new(window, cx)`, `default_value(impl Into<Hsla>)`, `value() -> Option<Hsla>`,
  `set_value(..)`, `is_open()` (`gpui-base/color_picker.rs:177-386`). Events: `ColorPickerEvent`.

### 1.5 Pagination / Accordion / HoverCard / Rating

* `Accordion::new(id)` with `bordered: true` **default** (`accordion.rs:38`) → `.border_1().rounded(radius_lg).overflow_hidden()`
  = FastRoundedClip. `.bordered(false)` removes it. `multiple(bool)`, `disabled(bool)`,
  `item(|AccordionItem| AccordionItem)`, `on_toggle_click(Fn(&[usize], &mut Window, &mut App))`, `Sizable`, `Styled`.
  `AccordionItem::new().title(impl IntoElement).icon(..).open(bool).disabled(bool).title_style(StyleRefinement)
  .hover(|s| s).content_style(StyleRefinement)`, `ParentElement`, `Styled`; item root `.bg(theme.tokens.accordion)
  .overflow_hidden()` + `border_b_1` when not last, then `.refine_style(&self.style)` last (`accordion.rs:343-388`).
  Keyboard/a11y from `gpui_base::AccordionTrigger` (button semantics) + spring `MotionReveal` (settles → unmounts).
* `Pagination` (component) = `gpui_base::Pagination` + upstream `Button`s (`pagination.rs:189-270`). The base layer is
  public: `gpui_kit::base::{Pagination, PaginationItem::{Page(usize), Ellipsis(Range<usize>)}, PaginationState}`;
  `PaginationState::new(current, total).visible_pages(n).disabled(b).on_change(Fn(usize,&mut Window,&mut App))`,
  `items()`, `previous_page()`, `next_page()`, `request_page(page, window, cx)`, `has_on_change()`;
  `BasePagination::new(id, state).accessibility_label(..)` renders `Role::Navigation` + `aria_label`
  (`gpui-base/pagination.rs:29-157`), is `Styled + ParentElement + InteractiveElement`.
* `HoverCard::new(id)` + `anchor`, `trigger(impl IntoElement)`, `trigger_style(StyleRefinement)`,
  `content(Fn(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> E)`, `open_delay(Duration)` (600 ms),
  `close_delay(Duration)` (300 ms), **`appearance(bool)`**, `on_open_change`, `Styled`, `ParentElement`
  (`hover_card.rs:40-121`). Content container: `Popover::render_popover_content(anchor, appearance, ..)
  .overflow_hidden().child(content).refine_style(&style)` (`hover_card.rs:153-161`).
* `Rating::new(id)` + `with_size`, `disabled`, `color(Hsla)` (default `theme.yellow`), `value(usize)`, `max(usize)`
  (default 5), `on_click(Fn(&usize, ..))`, `Styled` (`rating.rs:25-103`). Uses SVG `IconName::{Star, StarFill}` (no
  `paint_path`), keyed internal state reset when `value` prop changes. **No keyboard handling, no a11y role** → Norel adds both.

### 1.6 Current Norel line counts (Step 1.6)

| File | Lines |
|---|---|
| `foundation/norel-ui/src/lib.rs` | 231 |
| `foundation/norel-ui/src/picker_style.rs` | 186 |
| `foundation/norel-ui/src/upstream.rs` | 111 |
| `foundation/norel-ui/src/a11y_focus.rs` / `a11y_focus_tests.rs` | 280 / 167 |
| `foundation/norel-design/src/spec/focus.rs` | 144 |
| `foundation/norel-design/src/preset/tests_slice4.rs` | 403 |
| `foundation/norel-design/src/registry/{mod, core_entries, nav_shell_entries, overlay_data_entries, motion_pattern_entries, tests}.rs` | 281 / 309 / 169 / 373 / 266 / 279 |
| `apps/norel-studio/src/pages/components/{layout, layout_sections, lists, controls}.rs` | 407 / 391 / 392 / 386 |
| `apps/norel-studio/src/pages/components/overlays_kit.rs` | 240 |
| `apps/norel-studio/src/pages/{mod, demo_state}.rs` | 182 / 350 |
| `apps/norel-studio/src/studio_shell/{stage, actions}.rs` | 207 / 427 |
| `apps/norel-studio/src/inspector/code_contract.rs` | 388 |
| `foundation/norel-ui/tests/registry_snippets.rs` | 278 |

**Consequence:** none of the four Studio page files can absorb a showcase → every showcase goes into a **new** sibling
file (§4.1). `actions.rs` (427) may only gain ≤ 8 lines (one delegating arm group).

---

## 2. Pillar 1 — Heavy desktop wrappers (`foundation/norel-ui/src/`)

### 2.1 Dock skin — `dock_skin_style.rs` (NEW ≤ 330 L), `dock_skin.rs` (NEW ≤ 430 L), `dock_tabs.rs` (NEW ≤ 420 L)

#### 2.1.1 Architecture

```mermaid
flowchart LR
  A["NorelDockSkin (DockAreaRenderer)"] -->|"frame / center / split / split handle / closed extent / empty"| B["own 8-language chrome"]
  A -->|"render_dock, build_placeholder"| C["inner upstream DockSkin (resize handles + tracker)"]
  A -->|"tab_group_renderer()"| D["NorelTabGroupSkin (TabGroupRenderer)"]
  D -->|"frame (inner frame + Norel paint), content_frame, render_active_panel"| E["inner upstream TabGroupRenderer (actions, padding, cached view)"]
  D -->|"render_tab_bar"| F["dock_tabs::render_norel_tab_strip (own tabs, drag/drop, keyboard)"]
  D -->|"render_drop_indicator, render_empty"| B
```

The skin **re-resolves the active preset on every hook call** (`resolve_scoped_preset(scope.as_ref(), cx)` is a cheap
`Copy` read), so the live 8-language switcher restyles the dock with zero cached state and zero `PresetId`.

#### 2.1.2 `dock_skin_style.rs` — pure resolver (crate-private, unit-tested)

```rust
pub(crate) fn concentric_inset_px(radius_px: f32, border_px: f32) -> f32;           // §0.2

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GroupBorder {
    None,
    All1(Hsla),                      // 1px box
    Rules(Hsla),                     // border_t_1 + border_b_1 only (editorial)
    Gap { px: f32, color: Hsla },    // painted gap: border width px in the gutter colour (no margin, no clip issue)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TabIndicator {
    Underline { thickness_px: f32, color: Hsla },     // Precision (2px primary), Paper (2px on_surface ink)
    InkBlock { bg: Hsla, fg: Hsla },                  // Swiss: ink-filled square block, inverse text
    ReverseVideo { bg: Hsla, fg: Hsla },              // Terminal: primary block / on_primary text, mono
    Keycap { bg: Hsla, lip: Hsla, rim: Hsla },        // Tactile: raised keycap, 2px bottom lip, 1px top rim
    GlassPill { bg: Hsla, rim: Hsla },                // Atmosphere: primary@0.18 fill + 1px primary@0.45 rim
    TonalPill { bg: Hsla, fg: Hsla },                 // Tonal / Ceramic: secondary_container pebble
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DockSkinVisual {
    pub gutter_bg: Hsla,                    // DockAreaRenderer::frame / split_frame background
    pub group_bg: Hsla,                     // TabGroupRenderer::frame background
    pub group_border: GroupBorder,
    pub strip_bg: Hsla,                     // tab strip background
    pub strip_rule: Option<(f32, Hsla)>,    // bottom rule under the strip
    pub strip_rim: Option<Hsla>,            // 1px top specular rim on the strip (glass / bevel / glaze)
    pub strip_height_px: f32,               // clamp(spacing.control_height - 4, 26, 34)
    pub tab: TabIndicator,
    pub tab_radius_px: f32,                 // NOT a clip: plain rounded tab background
    pub tab_fg: Hsla, pub tab_fg_muted: Hsla,
    pub mono: bool,                         // style.use_mono_ui
    pub serif_title: bool,                  // style.use_serif_headings (single-panel title bar only)
    pub handle_rest: Option<(f32, Hsla)>,   // None = paint nothing at rest (gap languages)
    pub handle_active: (f32, Hsla),         // Hovered | Pressed | Dragging
    pub drop_fill: Hsla,
    pub drop_border: Option<(f32, Hsla)>,
}

pub(crate) fn resolve_dock_skin_visual(style: &StyleSpec, backdrop: BackdropCapability) -> DockSkinVisual;
pub(crate) fn paint_split_handle(handle: &ResizeHandleContext, v: &DockSkinVisual) -> AnyElement;
```

**Resolution precedence (first match wins; tokens only — names in parentheses are for readers):**

| # | Token condition | Language | gutter / group | group_border | strip | tab indicator (active) | handle rest → active | drop |
|---|---|---|---|---|---|---|---|---|
| 1 | `border_style == BoldInk` | Swiss | gutter `surface`; group `surface` opaque | `All1(outline)` → with 1px ink handle = **3px brutalist grid** | `strip_bg = surface`, rule `(2, outline)` | `InkBlock{bg: outline, fg: surface}`, radius 0, semibold | `(1, outline)` → `(2, primary)` | fill `primary@0.16`, border `(2, primary)` |
| 2 | `use_mono_ui` | Terminal | gutter `surface`; group `surface` | `All1(outline_variant)` → with blank handle reads as **`║` double rule** (tmux) | `surface_container_low`, rule `(1, outline_variant)`, mono | `ReverseVideo{bg: primary, fg: on_primary}`, radius 0 | `None` (blank 1px) → `(1, primary)` | fill `primary@0.12`, border `(1, primary)` |
| 3 | `border_style == BeveledChassis` | Tactile | gutter `surface_container_lowest` (machined chassis); group `surface_container_low` | `All1(outline)` | `surface_container`, rim `specular_rim_color@specular_rim_alpha`, rule `(1, outline)` | `Keycap{bg: surface_container_highest, lip: outline, rim: specular}`, `rounded_t(radius.button)` | `(1, surface_container_lowest)` groove → `(2, primary)` | fill `primary@0.14`, border `(1, primary)` |
| 4 | `card_style == SpecularGlass` | Atmosphere | gutter `surface_bg_for_backdrop(Canvas, translucent)`; group `surface_bg_for_backdrop(Low, translucent)` | `Gap{3, gutter}` | `strip_bg = group_bg`, rim `specular_rim_color@specular_rim_alpha`, no rule | `GlassPill{bg: primary@0.18, rim: primary@0.45}`, radius `radius.md` | `None` → `(2, primary@0.80)` | fill `primary@0.20`, border `(1, primary@0.60)` |
| 5 | `border_style == EditorialRule` or `card_style == EditorialRule` | Paper | gutter `surface`; group `surface` (paper) | `Rules(outline)` (no side walls) | `surface`, rule `(1, outline_variant)` | `Underline{2, on_surface}` ink rule | `(1, outline_variant)` column rule → `(1, on_surface)` | fill `primary@0.10`, border `(1, on_surface)` |
| 6 | `card_shadow == SoftSculpted` | Ceramic | gutter `surface` (warm canvas); group `surface_container_low` opaque | `Gap{3, gutter}` | `strip_bg = group_bg`, rim `specular_rim_color@specular_rim_alpha` (glaze) | `TonalPill{bg: secondary_container, fg: on_secondary_container}`, radius `min(radius.button, h/2)` | `None` → `(2, primary)` | fill `primary@0.14`, no border |
| 7 | `border_style == None` or `card_style == BorderlessTonal` | Tonal | gutter `surface`; group `surface_container_low` | `Gap{3, gutter}` | `strip_bg = group_bg`, no rule | `TonalPill{bg: secondary_container, fg: on_secondary_container}`, radius `h/2` (full pill) | `None` → `(2, primary)` | fill `primary_container@0.60`, no border |
| 8 | otherwise (Hairline) | Precision | gutter `surface`; group `surface` | `None` (handle draws the 1px hairline grid) | `surface_container_low`, rule `(1, outline_variant)` | `Underline{2, primary}` + active bg `surface` (merges into content) | `(1, outline_variant)` → `(2, primary)` | fill `primary@0.12`, border `(1, primary)` |

Invariants (unit-tested in `dock_skin_style.rs`, all 8 presets × Light/Dark via `DesignPreset::resolve` with
`PlatformCapabilities::windows_runtime(26_100, false, true)` — test code may use `PresetId`):
* `group_bg` is opaque (`a == 1.0`) for every token set except `card_style == SpecularGlass` on a translucent backdrop;
* Swiss tab `InkBlock` fg/bg contrast ≥ 4.5; Terminal `ReverseVideo` contrast ≥ 4.5;
* `handle_active.0 ∈ {1.0, 2.0}`; `strip_height_px ∈ [26, 34]`; every precedence row reachable (8 distinct
  `(tab discriminant, group_border discriminant)` signatures across the 8 presets).

`paint_split_handle`: returns a non-shrinking bar filling the handle content area:
`Axis::Horizontal → div().flex_none().w(px(t)).h_full().bg(c)`, else `.h(px(t)).w_full()`; `t,c` = `handle_rest` when
`state() == Idle` (or a fully transparent 1px bar when `handle_rest == None`), `handle_active` otherwise. **No
transition/spring** (state swaps are event-driven → 0 % idle). **VERIFY** on Win11 that a 2px bar is not clipped
by the 1px content area; fallback: keep `t = 1.0` and convey state by colour only.

#### 2.1.3 `dock_skin.rs` — public API

```rust
/// Settings shared by the skin, its tab-group skins and the caller's handle.
#[derive(Default)]
pub struct NorelDockSettings {
    close_buttons: Cell<bool>,              // default false (mirrors upstream)
    panel_style: Cell<PanelStyle>,          // default PanelStyle::Auto
    area: OnceCell<WeakEntity<DockArea>>,   // std::cell::OnceCell, set inside the constructor closure
}

/// Cheap clonable handle returned to the app (no Option/unwrap dance).
#[derive(Clone)]
pub struct NorelDockHandle { settings: Rc<NorelDockSettings> }
impl NorelDockHandle {
    pub fn set_close_buttons(&self, visible: bool, cx: &mut App);    // sets cell, notifies area if alive
    pub fn set_panel_style(&self, style: PanelStyle, cx: &mut App);
    pub fn close_buttons(&self) -> bool;
    pub fn panel_style(&self) -> PanelStyle;
}

/// Eight-language DockAreaRenderer decorating the upstream `DockSkin`.
pub struct NorelDockSkin {
    inner: Rc<DockSkin>,                     // upstream, for render_dock (resize handles + tracker) & build_placeholder
    settings: Rc<NorelDockSettings>,
    scope: Option<NorelScope>,
}
impl NorelDockSkin {
    /// Builds an Entity<DockArea> wearing the Norel skin. No expect(): settings are created first and moved in.
    pub fn dock_area(
        id: impl Into<SharedString>, version: Option<usize>, scope: Option<NorelScope>,
        window: &mut Window, cx: &mut App,
    ) -> (Entity<DockArea>, NorelDockHandle);
    /// For callers building the area themselves inside `cx.new(|cx| DockArea::new(..).with_renderer(..))`.
    pub fn new(scope: Option<NorelScope>, settings: Rc<NorelDockSettings>, cx: &mut Context<DockArea>) -> Rc<Self>;
}
impl DockAreaRenderer for NorelDockSkin { /* see table below */ }
```

`dock_area` body (frozen shape):
```rust
let settings = Rc::new(NorelDockSettings::default());
let moved = settings.clone();
let id = id.into();
let area = cx.new(move |cx| {
    let skin = NorelDockSkin::new(scope, moved, cx);
    DockArea::new(id, version, window, cx).with_renderer(skin)
});
(area, NorelDockHandle { settings })
```
`new` sets `settings.area` (`let _ = settings.area.set(cx.weak_entity());`) and builds `inner = DockSkin::new(cx)`
then `inner.set_collapsed_tab_bar_visible(false, cx)` (a closed dock takes no space; `NorelDockFrame` offers toggles).

| `DockAreaRenderer` hook | Behaviour |
|---|---|
| `frame` | `div().id("norel-dock-area").bg(v.gutter_bg).text_color(on_surface).font_family(scoped_ui_font)` — **no rounded** |
| `center_frame` | `div().id("norel-dock-center").bg(v.gutter_bg)` |
| `split_frame(node, ..)` | `div().id(("norel-dock-split", node.as_u64())).bg(v.gutter_bg)` |
| `render_split_handle` | `Some(paint_split_handle(handle, &v))` |
| `closed_dock_extent` | `px(0.)` for every placement |
| `render_dock` | **delegate** `self.inner.render_dock(dock, content, window, cx)` |
| `build_placeholder` | **delegate** to `inner` |
| `tab_group_renderer` | `Rc::new(NorelTabGroupSkin { inner: self.inner.tab_group_renderer(), settings, scope })` |

`NorelTabGroupSkin` (private struct in `dock_skin.rs`, `impl TabGroupRenderer`):

| hook | Behaviour |
|---|---|
| `frame` | `self.inner.frame(group, window, cx)` (keeps upstream `ToggleZoom`/`ClosePanel` actions) then `.bg(v.group_bg)` + `GroupBorder` paint: `All1 → .border_1().border_color(c)`, `Rules → .border_t_1().border_b_1().border_color(c)`, `Gap{px,c} → .border(px(px)).border_color(c)`. **No rounded.** |
| `content_frame` | delegate `inner.content_frame` (multi-tab top padding) |
| `render_tab_bar` | `crate::dock_tabs::render_norel_tab_strip(group, &v, &self.settings, window, cx)` |
| `render_active_panel` | delegate `inner.render_active_panel` (cached view, `size_full`, scroll) |
| `render_drop_indicator` | own: absolute div at `indicator.to()` origin/size, `bg(v.drop_fill)` + optional `border_1/border_2` `drop_border`; glide with `gpui_kit::base::spring((id, "left"/"top"/"width"/"height"), value, cx.theme().motion_tokens().spring_move.with_epsilon(0.5), window, cx)` exactly as upstream `tab_panel.rs:847-874` (moves only during drags) |
| `render_empty` | `Some(..)` centered caption "Drop a panel here" in `on_surface_muted`, `caption_px` |

`NorelDockFrame` (also in `dock_skin.rs`):
```rust
#[derive(IntoElement)]
pub struct NorelDockFrame {
    area: Entity<DockArea>, title: Option<SharedString>, toolbar: Option<AnyElement>,
    dock_toggles: bool /* default true */, body_height: Pixels /* default px(420.) */,
    scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelDockFrame {
    pub fn new(area: &Entity<DockArea>) -> Self;
    pub fn title(self, t: impl Into<SharedString>) -> Self;
    pub fn toolbar(self, el: impl IntoElement) -> Self;
    pub fn dock_toggles(self, on: bool) -> Self;
    pub fn body_height(self, h: Pixels) -> Self;
    pub fn scope(self, s: NorelScope) -> Self;
}
impl Styled for NorelDockFrame { .. }   impl RenderOnce for NorelDockFrame { .. }
```
Render: card via §0.3 (`paint_surface_container`), header row (title in `scoped_heading_font`, serif on Paper via
token; trailing `toolbar`; when `dock_toggles`, three `NorelButton::new(..).xsmall().ghost().icon(IconName::PanelLeft |
PanelBottom | PanelRight).selected(area.read(cx).is_dock_open(p)).aria_label("Toggle left dock" …)` calling
`area.update(cx, |a, cx| a.toggle_dock(p, window, cx))`, rendered only when `area.read(cx).has_dock(p)`; **VERIFY**
the three `IconName` variants exist, fallback `.label("L"/"B"/"R")`), header divider = `visual.border_color` 1px
(2px on BoldInk), body = `div().h(body_height).min_w(px(0.)).p(px(concentric_inset_px(visual.radius, border_px)))
.child(self.area.clone())`. The body is never `overflow_hidden` + rounded together.

#### 2.1.4 `dock_tabs.rs` — Norel tab strip

```rust
pub(crate) fn render_norel_tab_strip(
    group: &TabGroupContext, v: &DockSkinVisual, settings: &NorelDockSettings,
    window: &mut Window, cx: &mut App,
) -> AnyElement;

struct NorelDragPreview { title: SharedString, v: DockSkinVisual }   // impl Render: tab-shaped chip, opacity 0.85
```
Rules:
* Visible tabs = `group.panels()` filtered by `panel.visible(cx)`. Zero visible → `Empty`.
* Exactly one visible and `settings.panel_style == PanelStyle::Auto`: if `PanelHandle::of(panel).is_some_and(|h| !h.title_bar(cx))`
  → `Empty`; else a **title bar** (label left, `strip_bg`, `strip_rule`, serif when `v.serif_title`, mono when `v.mono`).
* Otherwise a tab strip: `div().id(("norel-dock-tabs", group.node().as_u64()))` with
  `.role(Role::TabList).aria_label("Panels")`, `.track_focus(&use_keyed_focus_handle(("norel-dock-tabs", node), true, window, cx))`,
  keyboard `on_key_down`: `roving_move_for_key(&event.keystroke, RovingAxis::Horizontal)` →
  `Prev/Next/First/Last` over visible indices → `group.select_tab(ix, window, cx)`; keyboard-only ring via
  `.norel_focus_ring(Vec::new(), focus_ring_box_shadows(style, feedback, FocusRingPlacement::Inset))` (Inset: the group clips).
* Each tab: `div().id(("norel-dock-tab", ix))`, `.role(Role::Tab).aria_selected(ix == active).aria_position_in_set(pos+1)
  .aria_size_of_set(n).aria_label(label)`, `h(v.strip_height_px)`, `px(spacing.sm)`, label = `PanelHandle::of(p)
  .and_then(|h| h.tab_name(cx))` → else `h.title(window, cx)` element → else `p.panel_name(cx)`; active painting per
  `TabIndicator` (Underline = absolute bottom bar; InkBlock/ReverseVideo/TonalPill/GlassPill = bg fill;
  Keycap = bg + `border_b_2(lip)` + `border_t_1(rim)`), inactive = `tab_fg_muted` + hover `bg(on_surface@0.06)`.
  `.on_click(move |_, w, cx| group.select_tab(ix, w, cx))`.
* Close button when `settings.close_buttons` && `!group.is_collapsed()` && `group.is_panel_closable(id, cx)`:
  `NorelButton::new(("norel-dock-close", ix)).xsmall().ghost().icon(IconName::Close).tab_stop(false)
  .aria_label("Close panel")` with `cx.stop_propagation(); group.close(id, w, cx)`.
* Drag source when `group.drag_panel(ix, cx)` is `Some(drag)`: `.on_drag(drag, move |drag, offset, _, cx| {
  cx.stop_propagation(); drag.set_drag_offset(offset); drag.set_preview_size(size(px(120.), px(28.)));
  cx.new(|_| NorelDragPreview { title, v }) })`.
* Drop targets when `group.is_droppable()`: per tab `.drag_over::<DragPanel>(|s, ..| s.border_l_2().border_color(primary))
  .on_drop(move |d: &DragPanel, w, cx| group.drop_panel(d.clone(), Some(ix), true, w, cx))` and
  `.on_drop(move |i: &AnyDrag, w, cx| group.drop_item(i.clone(), None, w, cx))`; trailing flex-1 empty space drops with
  `ix = (d.source() == node).then(|| visible_count - 1)` and `drop_panel(.., ix, false, ..)`.
* Strip chrome: `bg(strip_bg)`, `strip_rule` as `border_b_1/2`, `strip_rim` as 1px absolute top line; trailing area shows
  the active panel's `title_suffix` if any (via `PanelHandle::of(..)?.title_suffix(window, cx)`).

### 2.2 Diff frame — `diff_view.rs` (NEW ≤ 400 L)

```rust
pub const DEFAULT_DIFF_BODY_HEIGHT_PX: f32 = 360.0;

#[derive(IntoElement)]
pub struct NorelDiffFrame {
    state: Entity<DiffState>, title: Option<SharedString>, mode_switch: bool /* true */,
    line_numbers: bool /* true */, soft_wrap: bool /* false */, change_bars: bool /* false: signs */,
    toolbar: Option<AnyElement>, body_height: Pixels, scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelDiffFrame {
    pub fn new(state: &Entity<DiffState>) -> Self;
    /// Convenience: parse raw unified diff text into a new DiffState entity; returns Err on parse failure.
    pub fn state_from_patch(patch: &str, mode: DiffMode, cx: &mut App) -> Result<Entity<DiffState>, DiffParseError>;
    pub fn title(self, t: impl Into<SharedString>) -> Self;   // default: single file path, or "{n} files"
    pub fn mode_switch(self, on: bool) -> Self;
    pub fn line_numbers(self, on: bool) -> Self;
    pub fn soft_wrap(self, on: bool) -> Self;
    pub fn change_bars(self, on: bool) -> Self;                // DiffChangeIndicator::Bars instead of Signs
    pub fn toolbar(self, el: impl IntoElement) -> Self;
    pub fn body_height(self, h: Pixels) -> Self;
    pub fn scope(self, s: NorelScope) -> Self;
}
impl Styled for NorelDiffFrame { .. }   impl RenderOnce for NorelDiffFrame { .. }
```
`state_from_patch`: `let files = DiffFile::parse(patch)?; Ok(cx.new(|cx| DiffState::new(files, cx).with_mode(mode)))`.

Render (frozen layout):
1. Card = §0.3 `paint_surface_container`, level `Default`.
2. **Header** (`h_flex`, `gap(spacing.sm)`, `px/py(spacing.sm)`): file glyph (`IconName::FileDiff` **VERIFY**, fallback
   none) · title in **mono** (`norel_mono_font(cx)`, `caption_px`, `truncate`, `min_w(0)`) · `NorelBadge::new(format!("+{added}")).small().success()`
   · `NorelBadge::new(format!("−{removed}")).small().danger()` (sums over `state.read(cx).files()`) · flex spacer ·
   optional `toolbar` · when `mode_switch`: `NorelSegmentedControl::new(("norel-diff-mode", state.entity_id()),
   vec![NorelSegmentItem::new("split", "Split"), NorelSegmentItem::new("unified", "Unified")], current)
   .xsmall().full_width(false).on_change(move |v, _, cx| state.update(cx, |s, cx| s.set_mode(if v.as_ref() == "split"
   { DiffMode::Split } else { DiffMode::Unified }, cx)))` where `current = match mode { DiffMode::Split => "split", _ => "unified" }`
   (gliding indicator is the segmented control's own).
3. Header divider: 1px `visual.border_color` (2px when `BorderStyle::BoldInk`, absent on `BorderlessTonal` → tonal step instead).
4. **Body**: `div().h(body_height).min_w(px(0.)).min_h(px(0.)).px(inset).pb(inset)` containing
   `Diff::new(&state).syntax_highlight(false).line_number(line_numbers).soft_wrap(soft_wrap)
   .header_visible(files.len() > 1).sticky_header(files.len() > 1).hunk_separator(DiffHunkSeparator::Simple when
   style.use_mono_ui is false else Metadata).change_indicator(if change_bars {Bars} else {Signs})
   .hover_highlight(DiffHoverHighlight::Line).border_0().bg(code_bg)` where `code_bg = surface_container_lowest`
   (opaque; `surface` on Paper/Terminal via `use_mono_ui || card_style == EditorialRule`). Inner Diff gets
   **square corners** (rule §0.1); Swiss adds `border_1().border_color(outline)` on the body wrapper (inner ink frame).
5. Zero `FastRoundedClip`, zero `syntect`, zero idle work (Diff's own canvas notifies only on size change).

Unit tests (in `diff_view.rs`): parse of a 2-file patch → title `"2 files"`, `+/-` sums; `DiffMode → slug` mapping
round-trips; inset matches §0.2 for all 8 presets.

### 2.3 Date & time — `datetime_style.rs` (NEW ≤ 220 L), `datetime.rs` (NEW ≤ 400 L)

#### 2.3.1 `datetime_style.rs`
```rust
pub(crate) struct CalendarFrameVisual { pub surface: SurfaceVisual, pub inset_px: f32, pub mono: bool,
                                        pub caption_fg: Hsla, pub title_serif: bool }
pub(crate) fn resolve_calendar_frame_visual(style: &StyleSpec, feedback: &FeedbackSpec,
                                            scope: NorelScope, backdrop: BackdropCapability) -> CalendarFrameVisual;
pub(crate) fn time_field_null_style() -> StyleRefinement;  // border_0, rounded 0, bg transparent, shadow empty
```
Tests: all 8 presets resolve; Swiss → `BorderKind::Full2` + 1 hard-offset shadow + opaque bg; Ceramic → SoftSculpted
shadows (≥ 2 layers); Paper → `TopBottomOnly`; Terminal → `mono == true`.

#### 2.3.2 `datetime.rs` public API
```rust
#[derive(IntoElement)]
pub struct NorelCalendarFrame {
    state: Entity<CalendarState>, months: usize /* 1 */, title: Option<SharedString>,
    show_selection: bool /* true: mono footer "Selected · 2026-12-08" via Date::format("%Y-%m-%d") */,
    size: Size /* Medium */, scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelCalendarFrame {
    pub fn new(state: &Entity<CalendarState>) -> Self;
    pub fn number_of_months(self, n: usize) -> Self;
    pub fn title(self, t: impl Into<SharedString>) -> Self;
    pub fn show_selection(self, on: bool) -> Self;
    pub fn size(self, s: Size) -> Self;
    pub fn scope(self, s: NorelScope) -> Self;
}

#[derive(IntoElement)]
pub struct NorelDatePicker {
    state: Entity<DatePickerState>, placeholder: Option<SharedString>, cleanable: bool, months: usize,
    presets: Option<Vec<DateRangePreset>>, size: Option<Size>, disabled: bool,
    input_style_override: Option<InputStyle>, scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelDatePicker {
    pub fn new(state: &Entity<DatePickerState>) -> Self;
    pub fn placeholder(self, p: impl Into<SharedString>) -> Self;
    pub fn cleanable(self, on: bool) -> Self;
    pub fn number_of_months(self, n: usize) -> Self;
    pub fn presets(self, p: Vec<DateRangePreset>) -> Self;
    pub fn size(self, s: Size) -> Self;     pub fn disabled(self, d: bool) -> Self;
    pub fn input_style(self, s: InputStyle) -> Self;   pub fn scope(self, s: NorelScope) -> Self;
}

#[derive(IntoElement)]
pub struct NorelTimeField {
    state: Entity<TimeFieldState>, invalid: bool, size: Option<Size>, disabled: bool,
    input_style_override: Option<InputStyle>, scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelTimeField {
    pub fn new(state: &Entity<TimeFieldState>) -> Self;
    pub fn invalid(self, on: bool) -> Self;  pub fn size(self, s: Size) -> Self;  pub fn disabled(self, d: bool) -> Self;
    pub fn input_style(self, s: InputStyle) -> Self;   pub fn scope(self, s: NorelScope) -> Self;
}
// All three: impl Styled (+ Sizable for picker/field via size()).
```
Render rules:
* **Calendar:** card per §0.3 (via `resolve_calendar_frame_visual`) with padding `inset_px`; optional title row
  (`scoped_heading_font`, serif on Paper by token); body `Calendar::new(&state).number_of_months(n).with_size(size)
  .border_0().rounded(px(0.)).p(px(0.)).bg(transparent_black())` — chained **after** construction so `refine_style`
  ordering (§1.3) lets them win; footer in mono `caption_px` muted. Typography is inherited from the theme (Terminal is
  mono through `theme.font_family`). Zero clip.
* **DatePicker / TimeField** mirror `picker.rs:204-241` exactly: resolve `size` (density), `input_style`,
  `focused = !disabled && (fh.is_focused(window) || fh.contains_focused(window, cx))` with
  `fh = state.read(cx).focus_handle(cx)`; `visual = picker_style::resolve_picker_visual(..)`; inner =
  `DatePicker::new(&state).appearance(false).border_0().focus_ring(false).with_size(size)...` /
  `TimeField::new(&state).with_size(size).disabled(d).invalid(i)` + `time_field_null_style()` refined in (TimeField has
  no `appearance`); then `picker_style::render_picker_frame(visual, fg, disabled, style, inner)` → **all 6 `InputStyle`s**
  (`CrispBox`, `FilledPill`, `UnderlineRule`, `GlassField`, `RecessedWell`, `BoldGridBox`) for free. Invalid time →
  frame border colour `colors.danger` (override `visual.border` colour before painting).
* `picker_style.rs` is **read-only** for this slice (reuse its `pub(crate)` fns unchanged).

#### 2.3.3 Keyboard / a11y
Inherited from upstream: DatePicker `Enter/Space` opens, `Escape` closes, `Delete` clears (key context
`DatePicker`), `aria_value` = formatted date; TimeField segment arrows/typing (`TimeFieldState` keyboard model);
Calendar day grid from `gpui_base::Calendar`. Norel adds only the frame; **no** extra tab stops.

#### 2.3.4 Dates without a `jiff` dependency (frozen idiom)
```rust
cal.update(cx, |s, cx| { let today = s.today(); s.set_date(today, window, cx); });       // civil::Date inferred
// offsets: inherent methods on the inferred value, e.g. `today.tomorrow().ok()`, `today.yesterday().ok()` (VERIFY names);
// never `use jiff::...`.
```

### 2.4 Color picker — `color_picker.rs` (NEW ≤ 330 L)

```rust
#[derive(IntoElement)]
pub struct NorelColorPicker {
    state: Entity<ColorPickerState>, label: Option<SharedString>, featured: Option<Vec<Hsla>>,
    show_hex: bool /* true */, contrast_against_surface: bool /* false */, anchor: Anchor /* TopLeft */,
    size: Option<Size>, input_style_override: Option<InputStyle>, scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelColorPicker {
    pub fn new(state: &Entity<ColorPickerState>) -> Self;
    pub fn label(self, l: impl Into<SharedString>) -> Self;              // visible label + accessibility_label
    pub fn featured_colors(self, c: Vec<Hsla>) -> Self;
    pub fn show_hex(self, on: bool) -> Self;
    pub fn contrast_pill(self, on: bool) -> Self;                        // WCAG pill vs active surface
    pub fn anchor(self, a: Anchor) -> Self;
    pub fn size(self, s: Size) -> Self;  pub fn input_style(self, s: InputStyle) -> Self;  pub fn scope(self, s: NorelScope) -> Self;
}
pub(crate) fn hsla_to_rgba(c: Hsla) -> RgbaColor;   // c.to_rgb(); channels clamped 0..=1, *255, round, `as u8`
pub(crate) fn contrast_grade(ratio: f64) -> (&'static str, NorelBadgeVariant);
// ≥7.0 ("AAA", Success) · ≥4.5 ("AA", Success) · ≥3.0 ("AA Large", Warning) · else ("Fail", Danger)
```
Render: optional label above (caption, semibold); row inside `picker_style::render_picker_frame(resolve_picker_visual(..))`:
`ColorPicker::new(&state).with_size(size).anchor(anchor).accessibility_label(label or "Color")` (compact swatch trigger)
· when `show_hex`: hex `hsla_to_rgba(v).to_hex_rgb()` uppercase in **mono** (`norel_mono_font`), `on_surface`
(placeholder "—" muted when `value()` is `None`) · when `contrast_pill`: `NorelBadge::new(format!("{grade} {ratio:.1}:1"))
.small().variant(variant)` with `ratio = hsla_to_rgba(v).contrast_ratio(preset.style.colors.surfaces.surface)`.
Popover chrome is upstream/theme-projected (documented limitation, §1.4). Tests: `contrast_grade` thresholds,
`hsla_to_rgba` round-trip for black/white/`#3366CC` within ±1.

### 2.5 Extras — `extras_style.rs` (NEW ≤ 300 L), `extras.rs` (NEW ≤ 440 L), `extras_hover.rs` (NEW ≤ 200 L)

#### 2.5.1 `extras_style.rs`
```rust
fn concentric_inset_px(radius_px: f32, border_px: f32) -> f32;            // private copy of §0.2 (tested equal)
pub(crate) struct AccordionVisual { pub surface: SurfaceVisual, pub inset_px: f32, pub inner_radius_px: f32,
    pub divider: (f32, Hsla) /* 2px outline on BoldInk, 1px outline_variant else, (0, _) on BorderlessTonal */,
    pub item_hover_bg: Hsla, pub title_mono: bool }
pub(crate) fn resolve_accordion_visual(style: &StyleSpec, feedback: &FeedbackSpec, scope: NorelScope,
                                       backdrop: BackdropCapability) -> AccordionVisual;
pub(crate) fn rating_color(style: &StyleSpec) -> Hsla;
//   use_mono_ui || border_style == BoldInk → primary ; else colors.named yellow (VERIFY field name used by theme_colors.rs:269)
pub(crate) fn page_label(page: usize, total: usize, mono: bool) -> SharedString;
//   mono → zero-padded to total's digit count ("03" of 12); else plain ("3")
```

#### 2.5.2 `extras.rs`
```rust
// ---- Accordion ----
pub struct NorelAccordionItem { title: SharedString, icon: Option<IconName>, open: bool, disabled: bool, children: Vec<AnyElement> }
impl NorelAccordionItem {
    pub fn new(title: impl Into<SharedString>) -> Self;
    pub fn icon(self, i: IconName) -> Self; pub fn open(self, o: bool) -> Self; pub fn disabled(self, d: bool) -> Self;
}
impl ParentElement for NorelAccordionItem { .. }

#[derive(IntoElement)]
pub struct NorelAccordion {
    id: ElementId, items: Vec<NorelAccordionItem>, multiple: bool, disabled: bool,
    on_toggle: Option<Rc<dyn Fn(&[usize], &mut Window, &mut App)>>, scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelAccordion {
    pub fn new(id: impl Into<ElementId>) -> Self;
    pub fn item(self, item: NorelAccordionItem) -> Self;
    pub fn multiple(self, m: bool) -> Self;  pub fn disabled(self, d: bool) -> Self;
    pub fn on_toggle(self, f: impl Fn(&[usize], &mut Window, &mut App) + 'static) -> Self;
    pub fn scope(self, s: NorelScope) -> Self;
}
```
Render: card per §0.3 with padding `inset_px`; child = `Accordion::new(id).bordered(false)` (**ALWAYS**, no setter to
re-enable) `.multiple(m).disabled(d).on_toggle_click(..)`; for each item `ix`: `.item(|it| it.title(..).icon(..).open(..)
.disabled(..).bg(transparent_black()).when(!last, |it| divider paint: border_b_1/2 + border_color)
.when(last, |it| it.border_b_0())` and `.title_style(StyleRefinement::default().rounded(px(inner_radius_px))
.font_family(mono? norel_mono_font : ui font))` and `.hover(|s| s.bg(item_hover_bg))`, children moved in.
The title row (`AccordionTrigger`) is **not** clipped, so its hover background may be rounded to `inner_radius_px`.
The item root **is** clipped upstream (`.overflow_hidden()`, `accordion.rs:382`) → item roots never get a radius or
a filled background. Frozen per-token divider: `BoldInk` → 2px `outline`; `BorderlessTonal` card (Tonal/Ceramic) → 1px
`outline_variant@0.5`; all others → 1px `outline_variant`. No rounded item backgrounds anywhere.

```rust
// ---- Pagination ----
#[derive(IntoElement)]
pub struct NorelPagination {
    id: ElementId, current: usize, total: usize, visible_pages: usize /* 5 */, compact: bool, disabled: bool,
    on_change: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>, aria_label: SharedString /* "Pagination" */,
    scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelPagination {
    pub fn new(id: impl Into<ElementId>) -> Self;
    pub fn current_page(self, p: usize) -> Self;   // 1-based, clamped like upstream
    pub fn total_pages(self, t: usize) -> Self;
    pub fn visible_pages(self, n: usize) -> Self;
    pub fn compact(self, c: bool) -> Self;          // prev/next icons + mono "3 / 12" counter
    pub fn disabled(self, d: bool) -> Self;
    pub fn aria_label(self, l: impl Into<SharedString>) -> Self;
    pub fn on_change(self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self;
    pub fn scope(self, s: NorelScope) -> Self;
}
```
Render: `PaginationState::new(current, total).visible_pages(n).disabled(d)` (+ `.on_change` wired from `on_change`);
root `gpui_kit::base::Pagination::new(id, state.clone()).accessibility_label(aria)` (→ `Role::Navigation`) `.h_flex()
.items_center().gap(spacing.xs)`; children: prev `NorelButton::new("prev").xsmall().ghost().icon(IconName::ChevronLeft)
.aria_label("Previous page").disabled(state.previous_page().is_none())`, then for `PaginationItem::Page(p)` →
`NorelButton::new(("page", p)).xsmall().label(page_label(p, total, mono))` with **current = `.primary().selected(true)`**
(Terminal = reverse-video block, Swiss = ink block + hard offset, Tonal = pill, Tactile = keycap … all via the
button's own 8-language `ButtonStyle`), others `.ghost()`, `.aria_label(format!("Page {p}"))`; `Ellipsis(_)` → muted
non-interactive `"…"` text; next mirrors prev (`IconName::ChevronRight`, "Next page"). Clicks call
`state.request_page(target, window, cx)`. Keyboard: every cell is a native NorelButton tab stop (Enter/Space); RTL
inherited from icons only (no flip logic added). Compact: prev · mono counter · next.

```rust
// ---- Rating ----
#[derive(IntoElement)]
pub struct NorelRating {
    id: ElementId, value: usize, max: usize /* 5 */, label: Option<SharedString>, disabled: bool, size: Size,
    on_change: Option<Rc<dyn Fn(usize, &mut Window, &mut App)>>, scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelRating {
    pub fn new(id: impl Into<ElementId>) -> Self;
    pub fn value(self, v: usize) -> Self;  pub fn max(self, m: usize) -> Self;   // clamp value ≤ max
    pub fn label(self, l: impl Into<SharedString>) -> Self;
    pub fn disabled(self, d: bool) -> Self;  pub fn size(self, s: Size) -> Self;
    pub fn on_change(self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self;
    pub fn scope(self, s: NorelScope) -> Self;
}
```
Render: optional label (caption) + focusable wrapper `div().id(id.clone()).track_focus(&use_keyed_focus_handle(<child id
derived from id>, !disabled, window, cx)).role(Role::Slider).aria_label(label or "Rating")` + **VERIFY** `aria_value(format!("{v} of {max}"))`
(used by upstream DatePicker on its base element; fallback: put the value into `aria_label` text);
`on_key_down`: `left|down → v-1`, `right|up → v+1`, `home → 0`, `end → max`, digits `0..=max` → that value; no-op with
modifiers; each change calls `on_change(new)`. Child: `Rating::new(<child id derived from id; VERIFY the ElementId From impl, e.g. a (SharedString, usize) tuple>).value(v).max(max).with_size(size)
.disabled(d).color(rating_color(style))` with `.on_click` forwarding to `on_change`. Keyboard-only ring (Outset) via
`norel_focus_ring`. Zero `paint_path` (SVG stars).

#### 2.5.3 `extras_hover.rs`
```rust
#[derive(IntoElement)]
pub struct NorelHoverCard {
    id: ElementId, trigger: Option<AnyElement>, anchor: Anchor /* TopCenter */,
    open_delay: Duration /* 600ms */, close_delay: Duration /* 300ms */,
    content: Option<Rc<dyn Fn(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> AnyElement>>,
    scope: Option<NorelScope>, style: StyleRefinement,
}
impl NorelHoverCard {
    pub fn new(id: impl Into<ElementId>) -> Self;
    pub fn trigger(self, el: impl IntoElement) -> Self;
    pub fn anchor(self, a: impl Into<Anchor>) -> Self;
    pub fn open_delay(self, d: Duration) -> Self;  pub fn close_delay(self, d: Duration) -> Self;
    pub fn content<F, E>(self, f: F) -> Self
    where E: IntoElement, F: Fn(&mut HoverCardState, &mut Window, &mut Context<HoverCardState>) -> E + 'static;
    pub fn scope(self, s: NorelScope) -> Self;
}
```
Render — **identical chrome to `NorelPopover`**: `let c = overlays_style::resolve_overlay_chrome(&p.style, backdrop,
OverlayKind::Popover)`; `HoverCard::new(id).appearance(false).anchor(..).open_delay(..).close_delay(..).trigger(..)
.content(move |st, w, cx| overlays_style::paint_popover_surface(&c, font.clone(), &style, body).into_any_element())`.
**Clip fix (mandatory):** the upstream content container is `overflow_hidden`; reset it through the card's own
`StyleRefinement` (refined after `.overflow_hidden()`, §1.5): `hc.style().overflow.x = Some(Overflow::Visible);
hc.style().overflow.y = Some(Overflow::Visible);` so shadows/glaze/hard-offset are not cut. **VERIFY** compile;
fallback: wrap the painted surface in `div().p(px(8.))` (shadow bleed margin inside the rectangular clip).
Reduce-motion: no entrance animation in this wrapper (upstream delay only).

### 2.6 `lib.rs` / `upstream.rs` hunks (hunk-partitioned; use targeted `edit_file`, never rewrite these files)

Each hunk names its **anchor line** (the exact `Target` text); A and B never share an anchor. Before editing
`lib.rs`, post `lib.rs: editing (A|B)` on the board and `lib.rs: released` right after (a one-minute mutex that
prevents interleaved read-modify-write).

**Hunk A (owner `opus-dock-diff-s4b`)** — `lib.rs`:
* anchor `pub mod data_views;` → append `pub mod diff_view;`
* anchor `pub mod drawer_reveal;` → prepend `pub mod dock_skin;` `mod dock_skin_style;` `mod dock_tabs;`
* anchor `pub use data_views::{NorelTableFrame, NorelTreeFrame};` → append
  `pub use diff_view::{DEFAULT_DIFF_BODY_HEIGHT_PX, NorelDiffFrame};`
  `pub use dock_skin::{NorelDockFrame, NorelDockHandle, NorelDockSettings, NorelDockSkin};`
* doc header line 12: "Complete 6-language" → "Complete 8-language" (A owns lines 1–17 doc block; add the 4B names).

`upstream.rs` (A only): add `DiffChangeIndicator, DiffHunkSeparator` to the diff `pub use`; add `AnyDrag, DragPanel,
DockContext, NodeId, TabGroupContext, panel_handle` to the dock `pub use`.

**Hunk B (owner `opus-datetime-extras-s4b`)** — `lib.rs`:
* anchor `pub mod chart_card;` → append `pub mod color_picker;`
* anchor `pub mod divider;` → prepend `pub mod datetime;` `mod datetime_style;`
* anchor `pub mod expand;` → append `pub mod extras;` `pub mod extras_hover;` `mod extras_style;`
* anchor `pub use chart_card::{NorelChartCard, NorelChartLegendItem};` → append `pub use color_picker::NorelColorPicker;`
* anchor `pub use divider::{DividerOrientation, DividerStyle, NorelDivider};` → prepend
  `pub use datetime::{NorelCalendarFrame, NorelDatePicker, NorelTimeField};`
* anchor `pub use expand::NorelExpand;` → append
  `pub use extras::{NorelAccordion, NorelAccordionItem, NorelPagination, NorelRating};`
  `pub use extras_hover::NorelHoverCard;`

`cargo fmt` may reorder `pub use` lines; that is fine — only the **last** worker to land runs `cargo fmt --all` on
`lib.rs` (coordinator confirms order on the board).

---

## 3. Pillar 2 — Registry `53 → 63` + focus-ring gap fix (`#174` obs #2)

### 3.1 Registry (`foundation/norel-design/src/registry/`)

* NEW `desktop_entries.rs` (≤ 300 L): `pub(super) const DESKTOP_HEAVY: &[ComponentEntry] = &[ … 10 entries … ];`
  in **exactly this slice order** (stable category sort then yields the frozen order below).
* `mod.rs`: `mod desktop_entries;`, add `+ desktop_entries::DESKTOP_HEAVY.len()` and
  `components.extend_from_slice(desktop_entries::DESKTOP_HEAVY);` **after** the motion/pattern line; update the three
  doc comments `53 → 63`.
* Entry constraints (existing tests): `summary.len() ≤ 140`, `props.len() ≤ 6`, `module_path` starts with `norel_ui::`,
  compositions reference existing ids, no self/duplicate, **no `name` containing `"tab"`** (keeps
  `search("tab")[..3] == ["tabs","table-frame","stable-slot"]`), no id/summary containing `app_shell`.

| # | id | name | category | studio slug | keyboard_nav | a11y_role | supports_scope | reduce_motion | compositions |
|---|---|---|---|---|---|---|---|---|---|
| 1 | `rating` | `NorelRating` | Controls | `controls` | `"Left/Right/Up/Down, Home/End, 0-9"` | `Slider` | true | false | `["field","badge"]` |
| 2 | `calendar-frame` | `NorelCalendarFrame` | Inputs | `controls` | `"Arrow keys move day, Enter selects"` | `Grid` | true | false | `["date-picker","surface"]` |
| 3 | `date-picker` | `NorelDatePicker` | Inputs | `controls` | `"Enter/Space open, Escape close, Delete clear"` | `ComboBox` | true | false | `["calendar-frame","time-field","field"]` |
| 4 | `time-field` | `NorelTimeField` | Inputs | `controls` | `"Left/Right segment, Up/Down adjust, digits type"` | `SpinButton` | true | false | `["date-picker","field"]` |
| 5 | `color-picker` | `NorelColorPicker` | Inputs | `controls` | `"Enter/Space open, arrows move swatch, Escape close"` | `ComboBox` | true | false | `["badge","field"]` |
| 6 | `pagination` | `NorelPagination` | Navigation | `lists` | `"Tab between pages, Enter/Space activate"` | `Navigation` | true | false | `["table-frame","button"]` |
| 7 | `diff-frame` | `NorelDiffFrame` | DataDisplay | `lists` | `"Tab into diff, arrows scroll, Ctrl+C copy"` | `Document` | true | false | `["segmented-control","badge","surface"]` |
| 8 | `accordion` | `NorelAccordion` | DataDisplay | `lists` | `"Tab to header, Enter/Space toggle"` | `Button` | true | true | `["surface","expand"]` |
| 9 | `hover-card` | `NorelHoverCard` | Overlays | `overlays` | `"none (pointer hover; supplementary content only)"` | `Dialog` | true | false | `["popover","tooltip"]` |
| 10 | `dock-skin` | `NorelDockSkin` | MotionLayout | `layout` | `"Left/Right/Home/End switch tabs, drag tabs to dock"` | `TabList` | true | true | `["split-layout","inset-frame","diff-frame"]` |

Frozen `example_rust` strings (registry text == compile-checked snippet text after whitespace normalisation):
```text
rating:         NorelRating::new("quality")\n    .label("Rate this build")\n    .value(4)\n    .on_change(|_value, _, _| {})
calendar-frame: NorelCalendarFrame::new(&calendar)\n    .title("Release window")\n    .number_of_months(1)
date-picker:    NorelDatePicker::new(&date)\n    .placeholder("Pick a date")\n    .cleanable(true)
time-field:     NorelTimeField::new(&time)\n    .invalid(false)
color-picker:   NorelColorPicker::new(&color)\n    .label("Accent")\n    .contrast_pill(true)
pagination:     NorelPagination::new("pages")\n    .current_page(3)\n    .total_pages(12)\n    .on_change(|_page, _, _| {})
diff-frame:     NorelDiffFrame::new(&diff)\n    .title("src/lib.rs")\n    .body_height(px(320.0))
accordion:      NorelAccordion::new("faq")\n    .item(NorelAccordionItem::new("What is Norel?").open(true).child("A design system."))\n    .item(NorelAccordionItem::new("Is it fast?").child("0% idle CPU."))
hover-card:     NorelHoverCard::new("user-card")\n    .trigger(NorelButton::new("user").label("@kai").ghost())\n    .content(|_, _, _| "Lead maintainer")
dock-skin:      NorelDockFrame::new(&area)\n    .title("Workspace")\n    .body_height(px(420.0))
```
(Rust string literals in `desktop_entries.rs` use `\n` exactly as above; `&calendar`, `&date`, `&time`, `&color`,
`&diff`, `&area` are the snippet function parameters.)

Props (≤ 6 each) mirror §2 setters. `tests.rs` updates: total `63` (5 asserts), category counts
`Controls 9, Inputs 10, Navigation 7, DataDisplay 13, Overlays 8, MotionLayout 9, Patterns 5, AppShell 2`,
`for_studio_page("controls") == 19`, and the frozen id order (insertions in **bold**):
`button, switch, checkbox, radio-group, segmented-control, badge, chip, kbd, **rating**, field, input-frame,
textarea-frame, stepper, select, combobox, **calendar-frame, date-picker, time-field, color-picker**, tabs, nav-rail,
titlebar, toolbar, status-bar, breadcrumb, **pagination**, surface, callout, divider, progress, skeleton, empty-state,
avatar, list-row, table-frame, tree-frame, chart-card, **diff-frame, accordion**, dialog, sheet, popover, tooltip,
dropdown-menu, command-palette, toast, **hover-card**, feedback-layer, expand, drawer-reveal, smooth-scroll,
stable-slot, scope-box, inset-frame, split-layout, **dock-skin**, mini-workbench, settings-pattern,
file-browser-pattern, chat-agent-pattern, knowledge-pattern, app, root`.

Also: `foundation/norel-ui/tests/registry_snippets.rs` — **Wave 1 owner changes only the two `53` literals (lines
195, 248) to `63`**; `docs/agent/norel-ui-skill.md` `53 → 63` + a "Heavy desktop (Slice 4B)" row listing the 10 ids.

### 3.2 Focus-ring gap fix (`spec/focus.rs`)

Frozen change (single arm):
```rust
FocusRingKind::CrispPerimeter => (c.primary, 1.0, Some(surface), None, 0.0, 0.0),   // was (c.primary, 0.0, None, ..)
```
Doc comment of the variant becomes "Tight 1px-gap perimeter outline (`Precision`, `Terminal`) — the surface gap keeps
the ring visible on `Primary`-filled buttons and checked switches." Projection (`a11y_focus.rs:79-96`) already paints
the gap when `offset_px > 0` → **no logic change** in `a11y_focus.rs` (doc line 45 only).
* `a11y_focus_tests.rs`: Precision/Terminal expected Outset layers `1 → 2`; delete the `K::CrispPerimeter` special
  branch (falls into the generic `ring(spread = offset + width) → gap(spread = offset)` assertions).
* `preset/tests_slice4.rs` (≤ 445 L): new `#[test] fn crisp_perimeter_gap_separates_ring_from_primary_fill()` over all
  192 combos: for `kind == CrispPerimeter` assert `offset_px == 1.0`, `gap_color == Some(surfaces.surface)` and
  `gap.contrast_ratio(primary) ≥ 3.0`; the existing `all_192_combos_pass_wcag_oled_and_focus_ring_contrast_gates`
  must stay green unchanged (ring vs gap/surface and vs surface_container ≥ 3.0 → **192/192**).
* `docs/modules/slice4-agent-a11y-styles-contracts.md` §2.1: append one amendment line referencing this section.

---

## 4. Pillar 3 — Studio integration, narrow drawer, 4th example

### 4.1 Studio showcase plan (no new `StudioPage`; `StudioPage::ALL.len()` stays **14**)

| New/edited file | Budget | Content |
|---|---|---|
| NEW `apps/norel-studio/src/pages/desktop_state.rs` | ≤ 260 | `#[derive(Clone)] pub struct DesktopEntities { dock: Entity<DockArea>, dock_handle: NorelDockHandle, diff: Entity<DiffState>, calendar: Entity<CalendarState>, date: Entity<DatePickerState>, time: Entity<TimeFieldState>, color: Entity<ColorPickerState> }` + `DesktopEntities::new(window, cx)` (diff from a frozen 2-file `const STUDIO_DIFF_PATCH: &str` via `DiffFile::parse(..).unwrap_or_default()`, Split mode; calendar set to today via §2.3.4; time `Minute/H23`; color default `#3366CC`); dock seeded with left Explorer, center Editor (hosts a `NorelDiffFrame` of the same diff entity) + Preview tabs, right Inspector, bottom Output |
| NEW `pages/components/desktop_dock_panels.rs` | ≤ 300 | `pub struct StudioDockPanel { kind: DockDemoKind, focus: FocusHandle, diff: Option<Entity<DiffState>> }` implementing `EventEmitter<PanelEvent> + Focusable + Render + BasePanel (panel_name "studio-dock-…") + Panel (tab_name/title)`; `pub fn seed_studio_dock(area: &Entity<DockArea>, diff: &Entity<DiffState>, window, cx)` using `DockLayout::{h_split, v_split, tabs}` + `.panel_view(panel_handle(entity), cx)` and `DockArea::{set_center, set_dock}` |
| NEW `pages/components/layout_desktop.rs` | ≤ 260 | "Desktop Workspace — NorelDockSkin" section: `NorelDockFrame::new(&dock).title("Workspace").body_height(px(440.))` + a "Close buttons" `NorelSwitch` bound to `dock_handle.set_close_buttons` |
| NEW `pages/components/lists_desktop.rs` | ≤ 330 | `NorelDiffFrame` (Split/Unified) card · `NorelPagination` (live, `lists_desktop_page`) under the existing table area · `NorelAccordion` FAQ (3 items, `layout_accordion_open` reuse not required) |
| NEW `pages/components/controls_desktop.rs` | ≤ 330 | "Date, Time & Color" card: `NorelCalendarFrame` · `NorelDatePicker` · `NorelTimeField` · `NorelColorPicker` (`contrast_pill(true)`) · `NorelRating` (live value) |
| EDIT `pages/components/overlays_kit.rs` | ≤ 300 | add a `NorelHoverCard` demo (trigger = `NorelButton` "@norel", content = avatar + 2 lines) |
| EDIT `pages/components/{mod.rs, layout.rs, lists.rs, controls.rs}` | each ≤ 430 | `mod` lines + one `.child(render_…_desktop_section(..))` call each; page fns gain `desktop: &DesktopEntities` param |
| EDIT `pages/components/layout_sections.rs` | ≤ 400 | replace the upstream `Accordion` demo with `NorelAccordion` (keeps `ToggleLayoutAccordion`) |
| EDIT `pages/mod.rs` | ≤ 200 | `mod desktop_state; pub use desktop_state::DesktopEntities;` + `DemoAction::{SetDesktopPage(usize), SetDesktopRating(usize), ToggleDockCloseButtons(bool)}` |
| EDIT `pages/demo_state.rs` | ≤ 380 | fields `desktop: Option<DesktopEntities>`, `lists_desktop_page: usize (=3)`, `controls_rating: usize (=4)`, `dock_close_buttons: bool`; `ensure_desktop(window, cx) -> (DesktopEntities, bool)` (lazy, like `ensure_lists`) |
| NEW `studio_shell/actions_slice4b.rs` | ≤ 120 | `impl StudioShell { pub(super) fn handle_slice4b_demo_action(..) }` |
| EDIT `studio_shell/actions.rs` | ≤ 435 | one arm group `DemoAction::SetDesktopPage(_) \| SetDesktopRating(_) \| ToggleDockCloseButtons(_) => self.handle_slice4b_demo_action(action, window, cx)` |
| EDIT `studio_shell/stage.rs` | ≤ 240 | call `self.demo.ensure_desktop(window, cx)` for Controls / Lists / Layout / Overlays pages and pass `&desktop` |
| EDIT `inspector/code_contract.rs` | ≤ 420 | narrow fix §4.2 + doc comments `53 → 63` |
| EDIT `pages/components/controls*.rs` (micro-polish, `#174` obs #4) | — | "Adaptive 6-language" → "Adaptive 8-language"; `controls-kit-stepper` gets `.aria_label("Quantity")` |
| EDIT `pages/foundations/materials_matrix.rs` (`#174` obs #1) | ≤ 430 | split `render_live_host_card` so no fn exceeds 100 **physical** lines |

Idle: all entities are created lazily on first visit; nothing ticks when settled (dock/diff/calendar have no timers).

### 4.2 Narrow `720×520` drawer fix (`#174` obs #3) — `inspector/code_contract.rs`

`let narrow = props.width <= px(CODE_WIDTH_NARROW_PX + 0.5);` (`drawer_tabs::CODE_WIDTH_NARROW_PX = 276.0`).
* Body: narrow `.px(px(10.)).py(px(8.)).gap(px(8.))`, wide unchanged (`12/10/10`).
* Chip host (when `visible.len() > 8`): height narrow **`px(68.)`** (2.5 rows → visible "peek" affordance), wide
  **`px(96.)`**; the inner `chips` row gets `.pb(px(8.)).pr(px(6.))` so the last visible row never touches the
  scroll clip and the slim scrollbar has a gutter.
* View tabs: `render_view_tabs(active, narrow, on_action)`; when `narrow` labels use a private
  `fn view_tab_label(v: CodeView, narrow: bool) -> &'static str` → `Rust | A11y | TOML | JSON` (wide keeps
  `Rust | Props & A11y | norel.toml | JSON`), so all four tabs fit one row at 276 px (no `JSON` wrap).
* Studio test (in `code_contract.rs` `#[cfg(test)]` or `drawer_tabs.rs` tests): `view_tab_label` narrow labels are each
  ≤ 4 chars.

### 4.3 4th standalone example — `foundation/norel-ui/examples/desktop_workspace.rs` (NEW ≤ 330 L)

`NorelApp` boot (same pattern as `hello_norel.rs`) → root view with: header row (title + `NorelSegmentedControl` of
all 8 presets calling `apply_design_preset(DesignPreset::resolve(DesignConfig::for_preset(id), caps), Some(window), cx)`
— **examples may name `PresetId`**) · `NorelDockFrame` + `NorelDockSkin::dock_area(..)` with 3 example panels
(`ExamplePanel` implementing the panel traits, center hosts `NorelDiffFrame`) · side column with `NorelDatePicker` and
`NorelColorPicker`. Must compile on both backends (`cargo check -p norel-ui --examples` ±`backend-gpui-pre`).

`tools/check_workspace.ps1`: every `>= 3` / `(>= 3)` in the examples check (lines 15, 491–518) → `>= 4`.

`foundation/norel-ui/tests/registry_snippets.rs` (Wave 2): append the 10 new ids to `SNIPPET_VERIFIED_IDS`, raise the
floor assertion `>= 17 → >= 27`, add 10 snippet fns whose bodies contain the §3.1 `example_rust` text verbatim
(parameters: `calendar: &Entity<CalendarState>`, `date: &Entity<DatePickerState>`, `time: &Entity<TimeFieldState>`,
`color: &Entity<ColorPickerState>`, `diff: &Entity<DiffState>`, `area: &Entity<DockArea>`), ≤ 400 L total.

---

## 5. Pillar 4 — Zero-overlap waves & verification matrix

### 5.1 File ownership (exclusive; touching anything else requires a board post first)

| Wave | Worker | Owns (NEW unless marked EDIT) |
|---|---|---|
| 1 | `opus-dock-diff-s4b` | `foundation/norel-ui/src/dock_skin_style.rs`, `dock_skin.rs`, `dock_tabs.rs`, `diff_view.rs`; EDIT `foundation/norel-ui/src/lib.rs` **Hunk A only**; EDIT `foundation/norel-ui/src/upstream.rs` |
| 1 | `opus-datetime-extras-s4b` | `foundation/norel-ui/src/datetime_style.rs`, `datetime.rs`, `color_picker.rs`, `extras_style.rs`, `extras.rs`, `extras_hover.rs`; EDIT `foundation/norel-ui/src/lib.rs` **Hunk B only** |
| 1 | `opus-registry-focus-s4b` | `foundation/norel-design/src/registry/desktop_entries.rs`; EDIT `registry/mod.rs`, `registry/tests.rs`, `foundation/norel-design/src/spec/focus.rs`, `foundation/norel-design/src/preset/tests_slice4.rs`, `foundation/norel-ui/src/a11y_focus.rs` (doc line only), `foundation/norel-ui/src/a11y_focus_tests.rs`, `foundation/norel-ui/tests/registry_snippets.rs` (**only** the two `53` literals), `docs/agent/norel-ui-skill.md`, `docs/modules/slice4-agent-a11y-styles-contracts.md` (§2.1 amendment line) |
| 2 | `opus-studio-s4b` | everything under `apps/norel-studio/src/` listed in §4.1 + §4.2 |
| 2 | `opus-examples-tests-s4b` | `foundation/norel-ui/examples/desktop_workspace.rs`; EDIT `foundation/norel-ui/tests/registry_snippets.rs`, `tools/check_workspace.ps1` |
| 3 | `opus-visual-verifier` | verification only; micro-polish fixes need the owning file's author or a board post; docs archive `docs/modules/09-slice4b-heavy-desktop.md` + `docs/modules/README.md` index line; local git commit |

Read-only for everyone in this slice: `picker_style.rs`, `surface_style.rs`, `surface.rs`, `overlays_style.rs`,
`theme_*.rs`, `scope.rs`, `button*.rs`, `segmented*.rs`, `badge*.rs`, all `Cargo.toml`.

Shared workspace protocol: Wave 1 workers edit `lib.rs` only with anchored `edit_file` calls (§2.6). Each Wave 1 worker
must keep `cargo check -p norel-ui` green **for its own modules** before posting `[done]`; the coordinator runs the
full gate after all three land.

### 5.2 Per-worker definition of done

* **dock-diff:** both backends `cargo clippy -p norel-ui --all-targets -D warnings` clean; unit tests for
  `resolve_dock_skin_visual` (8 presets × 2 modes, the §2.1.2 invariants), `concentric_inset_px` table, diff title/sum
  and mode-slug tests; grep shows 0 `.rounded(` inside `DockAreaRenderer`/`TabGroupRenderer` frame hooks.
* **datetime-extras:** clippy clean both backends; tests for calendar visual (8 presets), `contrast_grade`,
  `hsla_to_rgba`, `page_label`, `rating_color`, accordion visual (Swiss 2px divider, Tonal no rounded item bg),
  `concentric_inset_px` private copy == table; grep: every `Accordion::new` in `norel-ui/src` is followed by
  `.bordered(false)`.
* **registry-focus:** `cargo test -p norel-design` green (registry 63, frozen order, **192/192** focus combos + new gap
  test); `cargo test -p norel-ui --lib a11y_focus` green; skill doc updated.
* **studio:** `cargo test -p norel-studio` green both backends; Studio launches; all four pages render the new sections;
  narrow drawer rules applied.
* **examples-tests:** `cargo check -p norel-ui --examples` both backends; `cargo test -p norel-ui --test
  registry_snippets` green (≥ 27 verified snippets); `check_workspace.ps1` reports `examples >= 4`.

### 5.3 Wave 3 verification matrix (`opus-visual-verifier`, all must PASS)

| Gate | Check |
|---|---|
| G1 static | `tools/check_workspace.ps1 -RequireDualBackend` **17/17**; 0 `unsafe`; 0 non-test `unwrap/expect`; 0 non-test `PresetId` in `norel-ui/src`; 0 `syntect` in `Cargo.lock`; 0 files > 450 L; `clippy::too_many_lines` 0; no new deps; 0 new enum variants |
| G2 tests | `norel-design` (registry 63, 192/192 focus), `norel-ui` lib + `reference_contract` + `registry_snippets`, `norel-studio` — default **and** `backend-gpui-pre` |
| G3 runtime | Release build; `--export-registry` → **63** components, `schema_version 1`; `tools/stress_phase2.ps1` **4/4**; settled idle CPU **0.00 %** on `controls`, `lists`, `layout` pages for `terminal/dark` and `ceramic/light` |
| G4 visual (real Win11 captures, all 8 languages) | Dock (tab indicator per §2.1.2 table, split-handle hover accent, drag drop-tint, square groups, rounded outer frame with concentric inset), Diff Split + Unified (badges, mono path, segmented glide), Calendar frame, DatePicker open popup, TimeField focused, ColorPicker + contrast pill, Accordion (no clip, Swiss 2px dividers), Pagination current-page per ButtonStyle, Rating keyboard, HoverCard chrome = Popover chrome, **Terminal & Precision focus ring on a Primary button and a checked switch now shows the 1px surface gap**, narrow **720×520** drawer (no row-3 clip, single-row view tabs) |
| G5 a11y | UIA spot-check: dock tabs expose `TabItem` + selected; Pagination `Group/Navigation` with named buttons; Rating `Slider` with name; Diff `Document`; keyboard Left/Right on dock strip switches tabs |
| G6 closeout | docs archive, `git status` clean of temp files, 0 orphan processes, one local commit (no push) |
