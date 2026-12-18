use super::*;

pub(in crate::desktop_pet) fn blink_swap(
    previous: &Arc<gpui::RenderImage>,
    current: &Arc<gpui::RenderImage>,
    idle: &SkinMask,
    blink: &SkinMask,
) -> bool {
    // Replace the eye-only pair without a whole-sprite cross-fade. Both frames
    // share the body silhouette, so opacity blending dims the body for one frame.
    (Arc::ptr_eq(previous, &idle.image) && Arc::ptr_eq(current, &blink.image))
        || (Arc::ptr_eq(previous, &blink.image) && Arc::ptr_eq(current, &idle.image))
}

pub(super) fn sprite_blend(
    previous_sprite: &mut Option<(Arc<gpui::RenderImage>, Instant)>,
) -> (f32, Option<Arc<gpui::RenderImage>>) {
    let mut blend = 1.;
    let mut outgoing = None;
    if let Some((previous, started)) = previous_sprite {
        blend = pose_blend(started.elapsed());
        if blend < 1. {
            outgoing = Some(previous.clone());
        } else {
            *previous_sprite = None;
        }
    }
    (blend, outgoing)
}
