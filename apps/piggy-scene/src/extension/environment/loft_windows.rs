//! Theme-specific scenic windows fitted into the expanded loft's rear wall.
use super::super::{
    Mood,
    furniture::OAK,
    house,
    layout::SceneId,
    model::{Display, Flat, Glass, Model, Pearl},
    surface::Pattern,
};

/// Add two window banks to the wall segments beside the rear passage. The
/// passage location and opening width come from the shared portal geometry.
pub(super) fn draw(model: &mut Model, mood: Mood) {
    let bounds = house::room_bounds(SceneId::Loft);
    let (left, right, back, _) = bounds.world_edges();
    let Some((door_center, door_width, _)) =
        super::super::portals::wall_opening(SceneId::Loft, house::Surface::WallBack)
    else {
        return;
    };

    let frame_z = back + 0.145;
    let pane_z = back + 0.082;
    let door_left = door_center - door_width * 0.5;
    let door_right = door_center + door_width * 0.5;
    let pane = if model.aero {
        Display(Pattern::Panorama(mood), 1)
    } else {
        Flat(
            match mood {
                Mood::Day => Pattern::Sky,
                Mood::Sunset => Pattern::Dusk,
                Mood::Night => Pattern::Stars,
            },
            1,
        )
    };
    let frame = if model.aero { Pearl(0xf4ffff) } else { OAK };
    let trim = if model.aero {
        Pearl(0x7fe8f0)
    } else {
        0xb97a45
    };

    for (segment_left, segment_right) in [
        (left + 0.24, door_left - 0.24),
        (door_right + 0.24, right - 0.24),
    ] {
        let width = segment_right - segment_left;
        if width < 1.4 {
            continue;
        }
        let center_x = (segment_left + segment_right) * 0.5;
        let center_y = 1.96;
        let window_width = width.min(3.35);
        let window_height = 1.62;

        // The scenic plane sits on the room-facing surface of the existing
        // wall, inset from the door jamb and below the crown trim.
        model.panel(
            vec3(center_x, center_y, pane_z),
            window_width,
            window_height,
            pane,
        );

        for y in [
            center_y - window_height * 0.5,
            center_y + window_height * 0.5,
        ] {
            model.block(
                vec3(center_x, y, frame_z),
                vec3(window_width + 0.12, 0.09, 0.12),
                0.024,
                frame,
            );
        }
        for x in [center_x - window_width * 0.5, center_x + window_width * 0.5] {
            model.block(
                vec3(x, center_y, frame_z),
                vec3(0.09, window_height + 0.12, 0.12),
                0.024,
                frame,
            );
        }
        // Narrow mullions keep the broad panorama legible as a real framed
        // window without crossing the door opening.
        for fraction in [-0.25, 0.25] {
            model.block(
                vec3(
                    center_x + window_width * fraction,
                    center_y,
                    frame_z + 0.015,
                ),
                vec3(0.045, window_height, 0.085),
                0.014,
                trim,
            );
        }
        let sill_color = if model.aero { 0x9fe7ec } else { 0xcf9861 };
        model.block(
            vec3(
                center_x,
                center_y - window_height * 0.5 - 0.09,
                frame_z + 0.035,
            ),
            vec3(window_width + 0.28, 0.12, 0.2),
            0.045,
            sill_color,
        );
        if !model.aero {
            model.block(
                vec3(
                    center_x,
                    center_y + window_height * 0.5 + 0.075,
                    frame_z + 0.025,
                ),
                vec3(window_width + 0.2, 0.08, 0.15),
                0.03,
                Glass(0xffdfad, 90),
            );
        }
    }
}
