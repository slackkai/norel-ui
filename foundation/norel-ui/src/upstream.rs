//! Curated re-exports of verified upstream `gpui-component` and `gpui-base` primitives.
//!
//! Apps consume these directly while `norel-ui::apply_design_preset` keeps their colors,
//! geometry, typography, and `Theme::motion` synchronized with the active `DesignPreset`.
//!
//! Safety invariants enforced by this facade:
//! - Upstream `ProgressCircle` and raw looping `Skeleton` are intentionally excluded because they
//!   rely on vector path caches or unguarded animation loops; use [`crate::NorelProgress`]
//!   (linear + zero-path GPU-SDF circular ring + opt-in active-window/reduce-motion gated
//!   indeterminate mode) and [`crate::NorelSkeleton`] for full engine-safe equivalents.
//! - Always pass `.bordered(false)` when mounting `Command` or `Accordion`. For solid, dashed, or
//!   labeled horizontal/vertical dividers without vector `paint_path`, prefer [`crate::NorelDivider`]
//!   (upstream `Separator` should remain solid-only).
//! - Prefer [`crate::NorelTabs`] and [`crate::NorelSegmentedControl`] for wrapping, multi-style
//!   tab bars and segmented selectors free of permanent rounded overflow clipping.
//! - Do not chain `.rounded(...)` directly onto a stateless `Table` container.

pub use gpui_kit::assets::Assets;
pub use gpui_kit::base::{
    Easing, ReduceMotionPreference, Root, RoundedFrameCover, Spring, set_reduce_motion_preference,
    spring,
};
pub use gpui_kit::component::IndexPath;
pub use gpui_kit::component::accordion::{Accordion, AccordionItem};
pub use gpui_kit::component::alert::{Alert, AlertVariant};
pub use gpui_kit::component::badge::Badge;
pub use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants};
pub use gpui_kit::component::calendar::{Calendar, CalendarEvent, CalendarState, Date, Matcher};
pub use gpui_kit::component::carousel::{
    Carousel, CarouselContent, CarouselEvent, CarouselItem, CarouselNext, CarouselPagination,
    CarouselPaginationItem, CarouselPrevious, CarouselState,
};
pub use gpui_kit::component::chart::{
    AreaChart, BarChart, CandlestickChart, LineChart, PieChart, RadarChart, RadarLabel,
    SankeyChart, SankeyLabel,
};
pub use gpui_kit::component::checkbox::Checkbox;
pub use gpui_kit::component::clipboard::Clipboard;
pub use gpui_kit::component::collapsible::Collapsible;
pub use gpui_kit::component::color_picker::{
    ColorPicker, ColorPickerEvent, ColorPickerState, ColorSelect,
};
pub use gpui_kit::component::combobox::{
    Combobox, ComboboxEvent, ComboboxState, ComboboxTriggerContext,
};
pub use gpui_kit::component::command::{
    Command, CommandEntry, CommandGroup, CommandItem, CommandState,
};
pub use gpui_kit::component::date_picker::{
    DatePicker, DatePickerEvent, DatePickerState, DateRangePreset, DateRangePresetValue, DateTime,
};
pub use gpui_kit::component::description_list::{
    DescriptionItem, DescriptionList, DescriptionText,
};
pub use gpui_kit::component::dialog::{Dialog, DialogButtonProps};
pub use gpui_kit::component::diff::{
    Diff, DiffChangeIndicator, DiffEvent, DiffFile, DiffFileStatus, DiffHoverHighlight,
    DiffHunkSeparator, DiffMode, DiffParseError, DiffParseOptions, DiffSide, DiffState,
};
pub use gpui_kit::component::dock::{
    AnyDrag, BasePanel, BasePanelView, DockArea, DockAreaRenderer, DockAreaState, DockContext,
    DockEvent, DockLayout, DockPlacement, DockSkin, DockState, DockToggleEvent, DragPanel, NodeId,
    Panel, PanelBuilder, PanelEvent, PanelHandle, PanelId, PanelInfo, PanelRegistry, PanelState,
    PanelStyle, PanelView, TabGroup, TabGroupContext, TabGroupEvent, TabGroupRenderer, TitleStyle,
    panel_handle, register_panel,
};
pub use gpui_kit::component::empty::{
    Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle,
};
pub use gpui_kit::component::hover_card::{HoverCard, HoverCardState};
pub use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
pub use gpui_kit::component::kbd::Kbd;
pub use gpui_kit::component::list::{
    List, ListDelegate, ListEvent, ListItem, ListSeparatorItem, ListSettings, ListState,
};
pub use gpui_kit::component::menu::{
    ContextMenu, ContextMenuExt, ContextMenuState, DropdownMenu, PopupMenu, PopupMenuItem,
    ShowContextMenu,
};
pub use gpui_kit::component::notification::{Notification, NotificationType};
pub use gpui_kit::component::pagination::Pagination;
pub use gpui_kit::component::plot;
pub use gpui_kit::component::popover::{Popover, PopoverState};
pub use gpui_kit::component::progress::Progress;
pub use gpui_kit::component::rating::Rating;
pub use gpui_kit::component::scroll::{ScrollableElement, Scrollbar, ScrollbarAxis};
pub use gpui_kit::component::searchable_list::{SearchableListDelegate, SearchableListItem};
pub use gpui_kit::component::select::{
    Caret, SearchableVec, Select, SelectDelegate, SelectEvent, SelectGroup, SelectItem,
    SelectListItem, SelectState,
};
pub use gpui_kit::component::separator::{Separator, SeparatorStyle};
pub use gpui_kit::component::sheet::Sheet;
pub use gpui_kit::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
pub use gpui_kit::component::switch::Switch;
pub use gpui_kit::component::tab::{Tab, TabBar, TabVariant};
pub use gpui_kit::component::table::{
    Column, ColumnSort, DataTable, Table, TableBody, TableCaption, TableCell, TableDelegate,
    TableEvent, TableFooter, TableHead, TableHeader, TableRow, TableSelection, TableState,
};
pub use gpui_kit::component::tag::{Tag, TagVariant};
pub use gpui_kit::component::time_field::{
    HourCycle, TimeField, TimeFieldEvent, TimeFieldState, TimePrecision, TimeSegment,
};
pub use gpui_kit::component::tooltip::{Tooltip, TooltipDefaults};
pub use gpui_kit::component::tree::{Tree, TreeEntry, TreeEvent, TreeItem, TreeState, tree};
pub use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, MotionTokens, Placement, ResizablePanel,
    ResizablePanelGroup, ResizableState, Selectable, Sizable, Size, StyledExt, Theme, ThemeColor,
    ThemeMode as ComponentThemeMode, VirtualList, VirtualListScrollHandle, WindowExt, h_resizable,
    h_virtual_list, resizable_panel, v_resizable, v_virtual_list,
};
