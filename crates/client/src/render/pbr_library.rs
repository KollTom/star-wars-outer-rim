use bevy::image::{ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::prelude::*;
use std::collections::HashMap;

use crate::render::stylized_material::{StylizedExtension, StylizedMaterial};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PbrKind {
    Sand,
    Plaster,
    Metal,
    Grate,
    Rock,
    Cobble,
    Snow,
    Forest,
}

impl PbrKind {
    pub const ALL: [PbrKind; 8] = [
        Self::Sand,
        Self::Plaster,
        Self::Metal,
        Self::Grate,
        Self::Rock,
        Self::Cobble,
        Self::Snow,
        Self::Forest,
    ];

    pub fn prefix(self) -> &'static str {
        match self {
            Self::Sand => "sand",
            Self::Plaster => "plaster",
            Self::Metal => "metal",
            Self::Grate => "grate",
            Self::Rock => "rock",
            Self::Cobble => "cobble",
            Self::Snow => "snow",
            Self::Forest => "forest",
        }
    }
}

#[derive(Clone)]
pub struct PbrTextureSet {
    pub diff: Handle<Image>,
    pub nor: Handle<Image>,
    pub rough: Handle<Image>,
}

#[derive(Resource, Default)]
pub struct PbrLibrary {
    pub sets: HashMap<PbrKind, PbrTextureSet>,
}

fn load_repeating(asset_server: &AssetServer, path: String, is_srgb: bool) -> Handle<Image> {
    asset_server.load_with_settings(path, move |settings: &mut ImageLoaderSettings| {
        settings.is_srgb = is_srgb;
        settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            address_mode_w: ImageAddressMode::Repeat,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: 8,
            ..default()
        });
    })
}

pub fn init_pbr_library(mut commands: Commands, asset_server: Res<AssetServer>) {
    let mut lib = PbrLibrary::default();
    for kind in PbrKind::ALL {
        let p = kind.prefix();
        lib.sets.insert(
            kind,
            PbrTextureSet {
                diff: load_repeating(&asset_server, format!("textures/pbr/{p}_diff.jpg"), true),
                nor: load_repeating(&asset_server, format!("textures/pbr/{p}_nor.jpg"), false),
                rough: load_repeating(&asset_server, format!("textures/pbr/{p}_rough.jpg"), false),
            },
        );
    }
    commands.insert_resource(lib);
}

pub fn pbr_stylized_material(
    sty_mats: &mut Assets<StylizedMaterial>,
    lib: &PbrLibrary,
    kind: PbrKind,
    tint: Color,
    uv_scale: f32,
    roughness: f32,
    metallic: f32,
    ext: StylizedExtension,
) -> Handle<StylizedMaterial> {
    let (base_tex, nor_tex, rough_tex) = if let Some(s) = lib.sets.get(&kind) {
        (Some(s.diff.clone()), Some(s.nor.clone()), Some(s.rough.clone()))
    } else {
        (None, None, None)
    };
    sty_mats.add(StylizedMaterial {
        base: StandardMaterial {
            base_color: tint,
            base_color_texture: base_tex,
            normal_map_texture: nor_tex,
            metallic_roughness_texture: rough_tex,
            perceptual_roughness: roughness,
            metallic,
            uv_transform: Affine2::from_scale(Vec2::splat(uv_scale)),
            ..default()
        },
        extension: ext,
    })
}
