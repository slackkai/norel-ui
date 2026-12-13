use super::super::palette::readable_on;
use super::super::toolbar::shortcut;
use super::Panel;
use crate::{NorelButton, NorelInputFrame, NorelTooltip, active_design_preset, rgba_to_hsla as hs};
use gpui_kit::component::{
    IconName, h_flex,
    input::{Enter, IndentInline, OutdentInline},
    v_flex,
};
use gpui_kit::{
    Animation, AnimationExt as _, Context, Empty, Focusable as _, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window,
    div, prelude::FluentBuilder as _, px,
};
use norel_design::spec::BorderStyle;

type Run = fn(&mut Panel, &mut Window, &mut Context<Panel>);

impl Panel {
    fn button(
        name: &'static str,
        glyph: IconName,
        selected: bool,
        disabled: bool,
        run: Run,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        div()
            .id(name)
            .flex_none()
            .tooltip(move |w, cx| NorelTooltip::new(shortcut(name)).build(w, cx))
            .child(
                NorelButton::new(name)
                    .xsmall()
                    .ghost()
                    .icon(glyph)
                    .aria_label(shortcut(name))
                    .selected(selected)
                    .disabled(disabled)
                    .on_click(cx.listener(move |this, _, w, cx| {
                        run(this, w, cx);
                        if this.open
                            && !this.focus
                            && let Some(fields) = &this.fields
                        {
                            w.focus(&fields.query.focus_handle(cx), cx);
                        }
                    })),
            )
    }

    fn query_row(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let st = active_design_preset(cx).style;
        let c = &st.colors;
        let s = self.input.read(cx);
        let session = s.search_session();
        let empty = self.pending.is_some() || session.matcher.is_empty();
        let missing = empty && !session.query.is_empty() && self.pending.is_none();
        let missing_ink = readable_on(c.danger, c.surfaces.surface_container_low, c.on_surface);
        let count = div()
            .flex_none()
            .text_size(px(st.typography.caption_px.max(11.)))
            .text_color(hs(if missing {
                missing_ink
            } else {
                c.on_surface_muted
            }))
            .whitespace_nowrap()
            .child(if self.pending.is_some() {
                "…".into()
            } else {
                session.matcher.label()
            });
        let case = Self::button(
            "Match case",
            IconName::CaseSensitive,
            !session.case_insensitive,
            false,
            |p, _, cx| {
                if p.composing(cx) {
                    return;
                }
                p.flush(cx);
                let search = p.input.read(cx).search_session();
                p.update_query(search.query.clone(), !search.case_insensitive, cx);
            },
            cx,
        );
        let mut row = h_flex().w_full().min_w(px(0.)).flex_wrap().gap(px(4.));
        if s.is_replaceable() {
            row = row.child(Self::button(
                "Toggle replace   Ctrl+H",
                if self.replace {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                },
                self.replace,
                false,
                |p, _, cx| p.show(!p.replace, cx),
                cx,
            ));
        }
        row.when_some(self.fields.as_ref(), |row, fields| {
            row.child(
                div().flex_1().min_w(px(120.)).child(
                    NorelInputFrame::new(&fields.query)
                        .small()
                        .w_full()
                        .aria_label("Find in document")
                        .suffix(h_flex().gap(px(4.)).child(count).child(case)),
                ),
            )
        })
        .child(
            h_flex()
                .flex_none()
                .gap(px(2.))
                .child(Self::button(
                    "Previous   Shift+Enter",
                    IconName::ArrowUp,
                    false,
                    empty,
                    |p, _, cx| p.step(true, cx),
                    cx,
                ))
                .child(Self::button(
                    "Next   Enter",
                    IconName::ArrowDown,
                    false,
                    empty,
                    |p, _, cx| p.step(false, cx),
                    cx,
                ))
                .child(Self::button(
                    "Close   Esc",
                    IconName::Close,
                    false,
                    false,
                    Self::close,
                    cx,
                )),
        )
    }

    fn replace_row(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let empty =
            self.pending.is_some() || self.input.read(cx).search_session().matcher.is_empty();
        h_flex()
            .w_full()
            .min_w(px(0.))
            .flex_wrap()
            .gap(px(4.))
            .when_some(self.fields.as_ref(), |row, fields| {
                row.child(
                    div().flex_1().min_w(px(120.)).child(
                        NorelInputFrame::new(&fields.replacement)
                            .small()
                            .w_full()
                            .aria_label("Replace with"),
                    ),
                )
            })
            .child(
                h_flex()
                    .flex_none()
                    .gap(px(4.))
                    .child(
                        div()
                            .id("replace-one-hint")
                            .tooltip(|w, cx| {
                                NorelTooltip::new(shortcut("Replace   Enter")).build(w, cx)
                            })
                            .child(
                                NorelButton::new("replace-one")
                                    .xsmall()
                                    .label("Replace")
                                    .aria_label(shortcut("Replace   Enter"))
                                    .disabled(empty)
                                    .on_click(
                                        cx.listener(|p, _, w, cx| p.substitute(false, w, cx)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("replace-all-hint")
                            .tooltip(|w, cx| {
                                NorelTooltip::new(shortcut("Replace all   Ctrl+Enter")).build(w, cx)
                            })
                            .child(
                                NorelButton::new("replace-all")
                                    .xsmall()
                                    .label("Replace all")
                                    .aria_label(shortcut("Replace all   Ctrl+Enter"))
                                    .disabled(empty)
                                    .on_click(cx.listener(|p, _, w, cx| p.substitute(true, w, cx))),
                            ),
                    ),
            )
    }

    fn enter(&mut self, action: &Enter, w: &mut Window, cx: &mut Context<Self>) {
        if self.composing(cx) {
            return;
        }
        if self.replace
            && self
                .fields
                .as_ref()
                .is_some_and(|f| f.replacement.focus_handle(cx).is_focused(w))
        {
            self.substitute(action.secondary, w, cx);
        } else {
            self.step(action.shift, cx);
        }
        cx.stop_propagation();
    }
}

impl Render for Panel {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.open {
            return Empty.into_any_element();
        }
        self.prepare(w, cx);
        let st = active_design_preset(cx).style;
        let c = &st.colors;
        let bold = st.border_style == BorderStyle::BoldInk;
        let border_w = match st.border_style {
            BorderStyle::None => 0.,
            BorderStyle::BoldInk => 2.,
            _ => 1.,
        };
        let top_radius = if self.framed {
            (st.radius.sm - border_w).max(0.)
        } else {
            0.
        };
        let panel = v_flex()
            .id("code-search")
            .flex_none()
            .w_full()
            .min_w(px(0.))
            .px(px(st.spacing.sm))
            .py(px(if bold { 7. } else { 5. }))
            .gap(px(if bold { 6. } else { 4. }))
            .bg(hs(c.surfaces.surface_container_low))
            .when(top_radius > 0., |el| el.rounded_t(px(top_radius)))
            .when(bold, |el| el.border_b_2().border_color(hs(c.outline)))
            .when(!bold && st.border_style != BorderStyle::None, |el| {
                el.border_b_1().border_color(hs(
                    if st.border_style == BorderStyle::BeveledChassis {
                        c.outline
                    } else {
                        c.outline_variant
                    },
                ))
            })
            .capture_action(cx.listener(Self::enter))
            .capture_action(cx.listener(|p, _: &IndentInline, w, cx| {
                if !p.composing(cx) && p.tab(false, w, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|p, _: &OutdentInline, w, cx| {
                if !p.composing(cx) && p.tab(true, w, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(self.query_row(cx))
            .when(self.replace, |panel| panel.child(self.replace_row(cx)));
        let ms = active_design_preset(cx).motion.duration_fast_ms.min(140);
        if ms == 0 || cx.reduce_motion() || !w.is_window_active() {
            return panel.into_any_element();
        }
        // Fade the contents into their final bounds. Never animate the text viewport height.
        panel
            .with_animation(
                "find-enter",
                Animation::new(std::time::Duration::from_millis(ms.into())),
                |p, t| p.opacity(1. - 0.55 * (1. - t) * (1. - t)),
            )
            .into_any_element()
    }
}
