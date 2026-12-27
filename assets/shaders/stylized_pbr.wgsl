#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
    pbr_functions::apply_pbr_lighting,
    pbr_functions::main_pass_post_lighting_processing,
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::lights,
}

struct StylizedParams {
    shadow_tint: vec4<f32>,      // rgb = cool shadow tint, a = tint mix
    rim_color: vec4<f32>,        // rgb = rim highlight color, a = rim strength
    outline_params: vec4<f32>,   // x = ink outline strength, y = cel band softness, z = hemisphere strength, w = highlight warmth
};

@group(2) @binding(100)
var<uniform> stylized: StylizedParams;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

    let N = normalize(pbr_input.N);
    let V = normalize(pbr_input.V);
    let ndotv = clamp(dot(N, V), 0.0, 1.0);

    // Sample primary directional light direction if present, else warm diagonal sun
    var sun_dir = normalize(vec3<f32>(-0.48, 0.54, -0.68));
    if (lights.n_directional_lights > 0u) {
        sun_dir = normalize(lights.directional_lights[0].direction_to_light);
    }

    // Standard Bevy PBR evaluation keeps shadows, lights, emissives, textures, and skinning
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);

    // Compute gentle 3-band lighting ramp keeping full PBR normal-map & roughness surface relief
    let raw_ndotl = dot(N, sun_dir);
    let soft = max(stylized.outline_params.y, 0.14);
    let band_mid = smoothstep(-0.22 - soft, -0.22 + soft, raw_ndotl);
    let band_lit = smoothstep(0.30 - soft, 0.30 + soft, raw_ndotl);
    let ramp = mix(0.56, 0.86, band_mid) + 0.24 * band_lit;

    // Vertical hemisphere lift keeps undersides luminous & readable without flat washout
    let hemi_mix = smoothstep(-0.45, 0.85, N.y);
    let hemi_lift = mix(0.80, 1.10, hemi_mix);
    let hemi_strength = stylized.outline_params.z;
    let total_lift = mix(1.0, hemi_lift, hemi_strength);

    // Subtle cool shadows + warm sunlit albedo
    let albedo = pbr_input.material.base_color.rgb;
    let shadow_col = albedo * mix(vec3<f32>(1.0), stylized.shadow_tint.rgb * 1.48, stylized.shadow_tint.a);
    let warm_lit = albedo * mix(vec3<f32>(1.0), vec3<f32>(1.06, 1.01, 0.94), stylized.outline_params.w);
    let stylized_base = mix(shadow_col, warm_lit, band_mid) * ramp * total_lift;

    let emissive = pbr_input.material.emissive.rgb;
    let lit_ratio = clamp(dot(out.color.rgb - emissive, vec3<f32>(0.299, 0.587, 0.114)) / max(dot(albedo, vec3<f32>(0.299, 0.587, 0.114)), 0.05), 0.30, 1.40);
    let shadow_mod = mix(0.66, 1.12, smoothstep(0.20, 0.90, lit_ratio));
    var final_rgb = stylized_base * shadow_mod + emissive;

    // Keep 45% full PBR response so normal maps, metal reflections, and point lights shine richly!
    final_rgb = mix(final_rgb, out.color.rgb, 0.45);

    // Selective sun-facing Fresnel rim highlight for crisp figure-ground pop
    let rim_strength = stylized.rim_color.a;
    if (rim_strength > 0.001) {
        let fresnel = pow(1.0 - ndotv, 3.0);
        let sun_rim_mask = smoothstep(-0.25, 0.55, raw_ndotl) * 0.65 + 0.35;
        final_rgb += stylized.rim_color.rgb * fresnel * sun_rim_mask * rim_strength * 0.85;
    }

    // Subtle grazing contour only on characters / hero ships when requested
    let outline_strength = stylized.outline_params.x;
    if (outline_strength > 0.001) {
        let edge = 1.0 - smoothstep(0.11, 0.22, ndotv);
        let ink_color = vec3<f32>(0.09, 0.08, 0.10);
        final_rgb = mix(final_rgb, ink_color, edge * outline_strength * 0.42);
    }

    out.color = vec4<f32>(max(final_rgb, vec3<f32>(0.0)), pbr_input.material.base_color.a);

    // Apply Bevy fog & post-lighting processing
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
