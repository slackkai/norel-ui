//! Curated re-exports of upstream `gpui-component` and `gpui-base` primitives.
//!
//! Apps consume these directly while `norel-ui::apply_design_preset` keeps their colors,
//! geometry, typography, and `Theme::motion` synchronized with the active `DesignPreset`.

pub use gpui_kit::assets::Assets;
pub use gpui_kit::base::{
    Easing, ReduceMotionPreference, Root, RoundedFrameCover, Spring, set_reduce_motion_preference,
    spring,
};
pub use gpui_kit::component::badge::Badge;
pub use gpui_kit::component::button::{Button, ButtonVariant, ButtonVariants};
pub use gpui_kit::component::checkbox::Checkbox;
pub use gpui_kit::component::dialog::{Dialog, DialogButtonProps};
pub use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
pub use gpui_kit::component::notification::{Notification, NotificationType};
pub use gpui_kit::component::popover::Popover;
pub use gpui_kit::component::scroll::{ScrollableElement, Scrollbar, ScrollbarAxis};
pub use gpui_kit::component::sheet::Sheet;
pub use gpui_kit::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
pub use gpui_kit::component::switch::Switch;
pub use gpui_kit::component::tab::{Tab, TabBar, TabVariant};
pub use gpui_kit::component::tag::{Tag, TagVariant};
pub use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, IconName, MotionTokens, Placement, ResizablePanel,
    ResizablePanelGroup, ResizableState, Sizable, Size, StyledExt, Theme, ThemeColor,
    ThemeMode as ComponentThemeMode, VirtualList, VirtualListScrollHandle, WindowExt, h_resizable,
    h_virtual_list, resizable_panel, v_resizable, v_virtual_list,
};
