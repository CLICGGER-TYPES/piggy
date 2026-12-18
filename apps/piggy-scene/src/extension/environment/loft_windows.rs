//! Scenic windows on the rear walls of the house.
use super::super::{
    Mood,
    furniture::OAK,
    house,
    layout::SceneId,
    model::{Display, Flat, Glass, Matte, Model, Pearl},
    surface::Pattern,
};
use bevy::prelude::*;

/// Add two window banks to the wall segments beside the rear passage. The
/// passage location and opening width come from the shared portal geometry.
pub(super) fn draw(model: &mut Model, mood: Mood) {
    let bounds = house::room_bounds(SceneId::Loft);
    let (left, right, _, _) = bounds.world_edges();
    let Some((door_center, door_width, _)) =
        super::super::portals::wall_opening(SceneId::Loft, house::Surface::WallBack)
    else {
        return;
    };

    let door_left = door_center - door_width * 0.5;
    let door_right = door_center + door_width * 0.5;
    for (segment_left, segment_right) in [
        (left + 0.24, door_left - 0.24),
        (door_right + 0.24, right - 0.24),
    ] {
        let width = segment_right - segment_left;
        if width < 1.4 {
            continue;
        }
        let center_x = (segment_left + segment_right) * 0.5;

        bank(
            model,
            mood,
            SceneId::Loft,
            vec2(center_x, 1.96),
            vec2(width.min(3.35), 1.62),
        );
    }
}

/// Match the wall grid used by picture frames and shelves. Sills clear the
/// work surface in the kitchen and sit above eye level in the bathroom.
pub(super) fn room_window(model: &mut Model, mood: Mood, scene: SceneId) {
    let (start, cells, height, sill) = match scene {
        SceneId::ParlorOne => (1., 4., 0.88, 1.82),
        SceneId::ParlorTwo => (5., 5., 1.16, 1.54),
        SceneId::ParlorThree => (1., 6., 1.4, 1.34),
        SceneId::Upstairs => (5.5, 5.5, 1.56, 1.16),
        SceneId::Basement => (-3., 4., 0.65, 2.02),
        _ => return,
    };
    let center_x = -4. + (start + cells * 0.5) * super::super::layout::CELL;
    bank(
        model,
        mood,
        scene,
        vec2(center_x, sill + height * 0.5),
        vec2(cells * super::super::layout::CELL - 0.28, height),
    );
}

fn bank(model: &mut Model, mood: Mood, scene: SceneId, center: Vec2, size: Vec2) {
    let (center_x, center_y) = (center.x, center.y);
    let (window_width, window_height) = (size.x, size.y);
    let basement = scene == SceneId::Basement;
    let back = house::room_bounds(scene).world_edges().2;
    let pane_z = back + if basement { 0.14 } else { 0.082 };
    let frame_z = pane_z + 0.063;
    let pane = if basement && model.aero {
        Flat(Pattern::Mist)
    } else if model.aero {
        Display(Pattern::DreamWindow(mood), 1)
    } else if basement {
        Flat(Pattern::Dusk)
    } else if scene != SceneId::Loft {
        Display(Pattern::Panorama(mood), 1)
    } else {
        Flat(match mood {
            Mood::Day => Pattern::Sky,
            Mood::Sunset => Pattern::Dusk,
            Mood::Night => Pattern::Stars,
        })
    };
    let frame = if basement && !model.aero {
        Matte(0x523528)
    } else if model.aero {
        Pearl(0xf8ffff)
    } else {
        OAK
    };
    let trim = if basement && !model.aero {
        Matte(0xc48949)
    } else if model.aero {
        Pearl(0xc5d9dc)
    } else {
        Matte(0xb97a45)
    };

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
    let sill_color = if basement && !model.aero {
        0x975532
    } else if model.aero {
        0xdde8e5
    } else {
        0xcf9861
    };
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
