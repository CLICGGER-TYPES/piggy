//! The character is a single two-sided, alpha-blended rectangle.
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};

macro_rules! pig {
    ($folder:literal) => {
        include_bytes!(concat!(
            "../../../piggy-gpui/assets/pigs/",
            $folder,
            "/idle.png"
        ))
    };
}

fn png(skin: &str) -> &'static [u8] {
    match skin {
        "mint" => pig!("skins/skin-mint"),
        "chef" => pig!("skins/career-chef"),
        "astronaut" => pig!("skins/career-astronaut"),
        "detective" => pig!("skins/skin-detective"),
        "angel" => pig!("skins/skin-angel"),
        "pirate" => pig!("skins/skin-pirate"),
        "wizard" => pig!("skins/skin-wizard"),
        "postman" => pig!("skins/skin-postman"),
        "gardener" => pig!("skins/skin-gardener"),
        "raincoat" => pig!("skins/skin-raincoat"),
        "painter" => pig!("skins/skin-painter"),
        "firefighter" => pig!("skins/skin-firefighter"),
        "musician" => pig!("skins/skin-musician"),
        "king" => pig!("forms/pig-king"),
        "devil" => pig!("forms/pig-devil"),
        "round" => pig!("forms/pig-round"),
        "fat" => pig!("forms/pig-fat"),
        _ => pig!("base/piglet"),
    }
}

pub fn card(skin: &str, images: &mut Assets<Image>, aero: bool) -> StandardMaterial {
    let mut image = Image::from_buffer(
        png(skin),
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        default(),
    )
    .expect("embedded pig PNG");
    if skin == "gamer" {
        // The desktop pack has no gamer costume. Paint headphones directly
        // into the piglet's transparent sprite so they flip with the card.
        for y in 0..160 {
            for x in 0..220 {
                let p = Vec2::new(x as f32, y as f32);
                let band = (p - Vec2::new(106., 97.)).length();
                let cup = ((p - Vec2::new(174., 98.)) * Vec2::new(1.25, 1.)).length();
                let color = if cup < 13. {
                    0x55ebd6
                } else if cup < 19. {
                    0x6854bb
                } else if cup < 25. || (y < 89 && (63.0..76.0).contains(&band)) {
                    0x372e60
                } else {
                    continue;
                };
                image
                    .set_color_at(
                        x,
                        y,
                        Color::srgb_u8((color >> 16) as u8, (color >> 8) as u8, color as u8),
                    )
                    .unwrap();
            }
        }
    }
    StandardMaterial {
        base_color: if aero {
            Color::linear_rgb(1.82, 1.46, 1.72)
        } else {
            Color::WHITE
        },
        base_color_texture: Some(images.add(image)),
        alpha_mode: AlphaMode::Blend,
        double_sided: true,
        cull_mode: None,
        unlit: true,
        ..default()
    }
}
