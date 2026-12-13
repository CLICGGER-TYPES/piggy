use gpui::px;
use piggy_ui::components::{
    NoticeKind, app_header, button, card_dots, card_field, mini_button, notice, panel_shell,
    panel_shell_width, switch, tile, tile_grid,
};
use piggy_ui::theme::{self, TileColor};

#[test]
fn theme_tokens_stay_frozen() {
    assert_eq!(theme::PANEL_WIDTH, 292.0);
    assert_eq!(theme::CONTENT_PAD_X, 15.0);
    assert_eq!(theme::PRIMARY, 0x18a89a);
    assert_eq!(theme::BG, 0xfffbf2);
    assert_eq!(theme::TEXT, 0x4e3b2b);
    assert_eq!(theme::BORDER_LIGHT, 0xe4d8c1);
    assert_eq!(theme::CORAL, 0xff7e6b);
    assert_eq!(theme::RADIUS_CARD, 20.0);
    assert_eq!(theme::tile_shadow(3.0).offset.y, px(3.0));
    assert_eq!(theme::panel_shadow().blur_radius, px(24.0));
}

#[test]
fn base_components_construct_without_panicking() {
    let _ = panel_shell();
    let _ = panel_shell_width(110.0);
    let _ = tile_grid();
    let _ = tile("status", "📋", "状态", TileColor::Green);
    let _ = button("test-button", "▶", "按钮");
    let _ = mini_button("test-mini", "小", true);
    let _ = switch("test-switch", true);
    let _ = notice(NoticeKind::Info, Some("提示"), "正文");
    let _ = card_field("名字", "团子".to_string(), false);
    let _ = card_dots();
}

#[test]
fn app_header_constructs_with_callback() {
    let _ = app_header("📖", "图鉴", Some("已收录".into()), |_, _, _| {});
}
