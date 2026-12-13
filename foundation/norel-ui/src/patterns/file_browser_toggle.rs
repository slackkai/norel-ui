use super::*;
impl FileBrowserPattern {
    pub(super) fn render_preview_toggle(
        &self,
        narrow: bool,
        ctrl_size: Size,
        cx: &mut Context<Self>,
    ) -> Button {
        if narrow {
            Button::new("fb-open-sheet-preview")
                .with_size(ctrl_size)
                .outline()
                .icon(IconName::PanelRightOpen)
                .label("Preview")
                .on_click(cx.listener(|this, _, window, cx| {
                    open_file_preview_sheet(this.model.selected_node().cloned(), window, cx);
                }))
        } else {
            let open = self.preview_open;
            Button::new("fb-toggle-preview")
                .with_size(ctrl_size)
                .outline()
                .icon(if open {
                    IconName::PanelRightClose
                } else {
                    IconName::PanelRightOpen
                })
                .child(NorelStableSlot::label(
                    if open { "Hide Preview" } else { "Show Preview" },
                    ["Hide Preview", "Show Preview"],
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.preview_open = !this.preview_open;
                    cx.notify();
                }))
        }
    }
}
