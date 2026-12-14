//! Localization bridge (`set_ui_locale` / `ui_locale`) and reusable translated copy tables
//! ([`NorelLocaleStrings`]) for Norel business & desktop components.

use gpui_kit::SharedString;

use crate::business::UnsavedDialogOptions;

/// Sets the active locale on upstream `gpui-component` (e.g. `"en"`, `"zh-CN"`, `"ja"`, `"de"`).
pub fn set_ui_locale(locale: &str) {
    gpui_kit::component::set_locale(locale);
}

/// Returns the active upstream `gpui-component` locale string.
#[must_use]
pub fn ui_locale() -> String {
    gpui_kit::component::locale().to_string()
}

/// Reusable localized UI copy for standard Norel dialogs, dirty bars, command palettes, and
/// master-detail empty states, resilient to CJK and expanded European text lengths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NorelLocaleStrings {
    pub unsaved_title: SharedString,
    pub unsaved_message: SharedString,
    pub save_and_continue: SharedString,
    pub discard: SharedString,
    pub cancel: SharedString,
    pub undo: SharedString,
    pub redo: SharedString,
    pub revert: SharedString,
    pub save: SharedString,
    pub saving: SharedString,
    pub retry_save: SharedString,
    pub back_to_list: SharedString,
    pub no_record_title: SharedString,
    pub no_record_description: SharedString,
    pub palette_placeholder: SharedString,
    pub palette_empty_title: SharedString,
    pub palette_nav_hint: SharedString,
    pub palette_run_hint: SharedString,
    pub palette_close_hint: SharedString,
}

impl Default for NorelLocaleStrings {
    fn default() -> Self {
        Self::english()
    }
}

impl NorelLocaleStrings {
    /// Default English strings.
    #[must_use]
    pub fn english() -> Self {
        Self {
            unsaved_title: "Unsaved Changes".into(),
            unsaved_message: "You have unsaved edits. Save before leaving?".into(),
            save_and_continue: "Save & Continue".into(),
            discard: "Discard".into(),
            cancel: "Cancel".into(),
            undo: "Undo".into(),
            redo: "Redo".into(),
            revert: "Revert".into(),
            save: "Save".into(),
            saving: "Saving...".into(),
            retry_save: "Retry Save".into(),
            back_to_list: "Back to List".into(),
            no_record_title: "No Record Selected".into(),
            no_record_description: "Select an item from the list to view or edit its details."
                .into(),
            palette_placeholder: "Type a command or search...".into(),
            palette_empty_title: "No matching commands".into(),
            palette_nav_hint: "Navigate".into(),
            palette_run_hint: "Run".into(),
            palette_close_hint: "Clear / Close".into(),
        }
    }

    /// Built-in Simplified Chinese (`zh-CN`) strings.
    #[must_use]
    pub fn zh_cn() -> Self {
        Self {
            unsaved_title: "未保存的更改".into(),
            unsaved_message: "当前有未保存的编辑内容，离开前是否保存？".into(),
            save_and_continue: "保存并继续".into(),
            discard: "放弃更改".into(),
            cancel: "取消".into(),
            undo: "撤销".into(),
            redo: "重做".into(),
            revert: "恢复".into(),
            save: "保存".into(),
            saving: "保存中...".into(),
            retry_save: "重试保存".into(),
            back_to_list: "返回列表".into(),
            no_record_title: "未选择记录".into(),
            no_record_description: "请从左侧列表中选择一条记录以查看或编辑详情。".into(),
            palette_placeholder: "输入命令或关键字搜索...".into(),
            palette_empty_title: "未找到匹配命令".into(),
            palette_nav_hint: "切换".into(),
            palette_run_hint: "执行".into(),
            palette_close_hint: "清除 / 关闭".into(),
        }
    }

    /// Resolves strings matching `locale` (`zh*` -> [`Self::zh_cn`], else [`Self::english`]).
    #[must_use]
    pub fn for_locale(locale: &str) -> Self {
        let lower = locale.trim().to_ascii_lowercase();
        if lower.starts_with("zh") {
            Self::zh_cn()
        } else {
            Self::english()
        }
    }

    /// Resolves strings matching the current [`ui_locale()`].
    #[must_use]
    pub fn current() -> Self {
        Self::for_locale(&ui_locale())
    }

    /// Builds localized [`UnsavedDialogOptions`] for [`crate::open_unsaved_changes_dialog`].
    #[must_use]
    pub fn unsaved_dialog_options(&self) -> UnsavedDialogOptions {
        UnsavedDialogOptions {
            title: self.unsaved_title.clone(),
            message: self.unsaved_message.clone(),
            save_label: self.save_and_continue.clone(),
            discard_label: self.discard.clone(),
            cancel_label: self.cancel.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_strings_switch_cleanly_between_en_and_zh() {
        let en = NorelLocaleStrings::for_locale("en-US");
        let zh = NorelLocaleStrings::for_locale("zh-CN");
        assert_eq!(en.save.as_ref(), "Save");
        assert_eq!(zh.save.as_ref(), "保存");
        assert_eq!(
            zh.unsaved_dialog_options().discard_label.as_ref(),
            "放弃更改"
        );
    }
}
