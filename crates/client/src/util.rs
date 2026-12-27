use bevy::prelude::Color;
use bevy_egui::egui;
use std::path::PathBuf;

pub fn parse_hex_rgb(hex: &str) -> [f32; 3] {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(180) as f32 / 255.0;
        let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(180) as f32 / 255.0;
        let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(180) as f32 / 255.0;
        [r, g, b]
    } else {
        [0.72, 0.72, 0.72]
    }
}

pub fn hex_to_color(hex: &str) -> Color {
    let [r, g, b] = parse_hex_rgb(hex);
    Color::srgb(r, g, b)
}

pub fn hex_to_rgba(hex: &str, a: f32) -> Color {
    let [r, g, b] = parse_hex_rgb(hex);
    Color::srgba(r, g, b, a)
}

pub fn hex_to_egui(hex: &str, a: u8) -> egui::Color32 {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(200);
        let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(200);
        let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(200);
        egui::Color32::from_rgba_unmultiplied(r, g, b, a)
    } else {
        egui::Color32::from_rgba_unmultiplied(200, 200, 200, a)
    }
}

/// Resolves the `assets/` folder beside the running binary, falling back to CWD.
pub fn resolve_assets_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let candidate = parent.join("assets");
            if candidate.is_dir() {
                return candidate;
            }
            if let Some(grand) = parent.parent().and_then(|p| p.parent()) {
                let dev_candidate = grand.join("assets");
                if dev_candidate.is_dir() {
                    return dev_candidate;
                }
            }
        }
    }
    PathBuf::from("assets")
}

pub fn save_file_path() -> PathBuf {
    let base = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("starwars-outer-rim");
    let _ = std::fs::create_dir_all(&base);
    base.join("save.json")
}
