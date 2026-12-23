use super::*;

pub(super) fn set_pet_input(
    last_input: &mut Option<[Option<Rect>; 13]>,
    window: &Window,
    layout: PetLayout,
    moving: bool,
    mut input: [Option<Rect>; 13],
    visitor_frames: &[VisitorFrame<'_>],
) {
    let width = layout.width;
    // A move may be grabbed right at the edge of the sprite. Keep
    // pointer re-entry possible until the compositor gives it back.
    if moving {
        input[0] = Some((0., 0., layout.width, layout.height));
    }
    for (index, visitor) in visitor_frames.iter().enumerate() {
        input[5 + index] = Some(visitor.sprite);
    }
    if last_input
        .as_ref()
        .is_none_or(|last| input_changed(last, &input))
    {
        let region: Vec<_> = input
            .into_iter()
            .enumerate()
            .filter_map(|(index, rect)| {
                rect.map(|rect| {
                    input_bounds(
                        rect,
                        if index < 5 { layout.host_width } else { width },
                        layout.height,
                    )
                })
            })
            .collect();
        window.set_input_region(&region);
        *last_input = Some(input);
    }
}
