use super::*;

pub(super) fn layer(
    (image, rect, pivot, angle): (Arc<gpui::RenderImage>, Rect, (f32, f32), f32),
    layout: PetLayout,
) -> impl IntoElement {
    placed((0., 0., layout.host_width, layout.height)).child(
        gpui::canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let art = Bounds::new(
                    bounds.origin + point(px(rect.0), px(rect.1)),
                    size(px(rect.2), px(rect.3)),
                );
                let _ = window.paint_image_rotated(
                    art,
                    image,
                    art.origin + point(art.size.width * pivot.0, art.size.height * pivot.1),
                    gpui::Radians(angle.to_radians()),
                );
            },
        )
        .size_full(),
    )
}
