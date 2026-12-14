use super::*;

#[test]
fn overlay_builders_preserve_configuration_and_defaults() {
    let d = NorelDialog::new("Confirm")
        .subtitle("Final")
        .width(px(520.0));
    assert!(d.on_close.is_none());
    let d = d
        .close_button(false)
        .overlay_closable(false)
        .on_close(|_, _| {});
    let d = d
        .body(|_, _| div())
        .footer(|_, _| norel_dialog_footer([div().into_any_element()]));
    assert!(d.m.title == "Confirm" && d.subtitle.as_deref() == Some("Final"));
    assert!(d.width == Some(px(520.0)) && d.hide_close && d.m.non_closable);
    assert!(d.m.body.is_some() && d.m.footer.is_some() && d.on_close.is_some());
    let s = NorelSheet::new("Inspector").placement(Placement::Left);
    let s = s.size(px(360.0)).resizable(false);
    let s = s.body(|_, _| div()).footer(|_, _| div());
    assert!(s.placement == Some(Placement::Left) && s.size == Some(px(360.0)));
    assert!(s.non_resizable && s.m.body.is_some() && s.m.footer.is_some());
    let p = NorelPopover::new("p").anchor(Anchor::BottomRight);
    let p = p.offset(px(8.0)).overlay_closable(false);
    let p = p.trigger(div()).scope(NorelScope::new());
    let p = p.content(|_, _, _| div());
    assert!(p.anchor == Anchor::BottomRight && p.offset == Some(px(8.0)));
    assert!(p.non_closable && p.trigger.is_some() && p.content.is_some());
    let t = NorelTooltip::new("Copy").scope(NorelScope::new());
    assert!(t.text.as_deref() == Some("Copy") && t.scope.is_some());
    let (e, sl) = (ease_out_cubic, popover_slide_origin_px);
    assert!(e(0.0) == 0.0 && e(1.0) == 1.0 && e(0.5) > 0.85);
    assert!(
        sl(Anchor::TopLeft) == -POPOVER_SLIDE_PX && sl(Anchor::BottomRight) == POPOVER_SLIDE_PX
    );
    let sh = tb::hard_offset_box_shadow(3.0, gpui_kit::black().alpha(0.8));
    assert!((scale_shadows_alpha(&[sh], 0.5)[0].color.a - 0.4).abs() < 1e-5);
}
