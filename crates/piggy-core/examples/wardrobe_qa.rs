//! Dump both production frames of each outfit for offline inspection, without a window.
use piggy_core::wardrobe::{WardrobeComposer, WardrobeSlot, load_wardrobe_catalog};
use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::args_os().nth(1).expect("supply a QA output directory"));
    fs::create_dir_all(&out).unwrap();
    let catalog = load_wardrobe_catalog(&out);
    let composer = WardrobeComposer::new(4);
    let mut labels = Vec::new();
    for (index, preset) in catalog.presets.iter().enumerate() {
        assert!(preset.slots.contains_key(&WardrobeSlot::Base));
        labels.push(&preset.label);
        for pose in ["idle", "blink"] {
            let png = composer
                .compose(&catalog, &preset.slots, pose == "blink")
                .unwrap_or_else(|| panic!("cannot render {} {pose}", preset.id));
            fs::write(out.join(format!("{:02}-{pose}.png", index + 1)), png).unwrap();
        }
    }
    fs::write(
        out.join("labels.json"),
        serde_json::to_vec(&labels).unwrap(),
    )
    .unwrap();
    println!("{} parts, {} pairs", catalog.parts.len(), labels.len());
}
