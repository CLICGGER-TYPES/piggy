use super::*;
use crate::desktop_placement::ScreenAnchor;

pub(super) struct Anchor {
    pub layout: PetLayout,
    pub sprite_screen: Option<ScreenAnchor>,
    pub stable_x: f32,
    pub pig: f32,
    pub anchor_top: f32,
    pub speech_bottom: f32,
    pub resized: bool,
}

impl DesktopPet {
    pub(super) fn attach_panel(
        &mut self,
        anchor: Anchor,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Anchor {
            layout,
            sprite_screen,
            stable_x,
            pig,
            anchor_top,
            speech_bottom,
            resized,
        } = anchor;
        let anchor_bottom = speech_bottom;
        let screen = self
            .native
            .as_ref()
            .zip(self.native_origin)
            .map(|(native, origin)| {
                native.screen_anchor(
                    origin,
                    stable_x,
                    anchor_top,
                    pig,
                    anchor_bottom - anchor_top,
                )
            });
        if screen.is_some() || self.wayland {
            let (inset, height) = popup_geometry(anchor_top, anchor_bottom, layout.height);
            let (_, speech_height) = popup_geometry(anchor_top, speech_bottom, layout.height);
            // Use the resting sprite for the inset, independent of speech.
            let left_inset = layout
                .offset()
                .0
                .min(((layout.host_width - pig) / 2. - INPUT_MARGIN).max(0.))
                .floor();
            if self.wayland {
                window.set_transparent_insets(px(left_inset), px(inset));
                if resized {
                    window.resize(layout.size());
                }
            }
            let pet = desktop::PetAttachment {
                parent: window.window_handle(),
                anchor: Bounds::new(
                    point(px(stable_x.round() - left_inset), px(0.)),
                    size(px(pig.round()), px(height)),
                ),
                speech_anchor: Bounds::new(
                    point(px(stable_x.round() - left_inset), px(0.)),
                    size(px(pig.round()), px(speech_height)),
                ),
                screen,
                sprite_screen,
            };
            if self.last_attachment != Some(pet) || !desktop::panel_is_attached(cx) {
                self.last_attachment = Some(pet);
                if self.wayland {
                    // A positioner must be inside the *committed* parent
                    // geometry. Mutter dismisses the popup if we race the
                    // new buffer when growing the pet or its speech margins.
                    cx.on_next_frame(window, move |this, _, cx| {
                        if this.last_attachment == Some(pet) {
                            desktop::update_attachment(pet, cx);
                        }
                    });
                    window.request_animation_frame();
                } else {
                    cx.defer(move |cx| desktop::update_attachment(pet, cx));
                }
            }
        }
    }
}
