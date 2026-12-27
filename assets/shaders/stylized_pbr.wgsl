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

    // Compute stylized 3-band lighting ramp (PEAK / RV There Yet? readable sunlit look)
    let raw_ndotl = dot(N, sun_dir);
    let soft = max(stylized.outline_params.y, 0.08);
    let band_mid = smoothstep(-0.18 - soft, -0.18 + soft, raw_ndotl);
    let band_lit = smoothstep(0.32 - soft, 0.32 + soft, raw_ndotl);
    let ramp = mix(0.46, 0.78, band_mid) + 0.30 * band_lit;

    // Vertical hemisphere lift prevents muddy flat undersides without ray tracing or SSAO
    let hemi_mix = smoothstep(-0.45, 0.85, N.y);
    let hemi_lift = mix(0.76, 1.12, hemi_mix);
    let hemi_strength = stylized.outline_params.z;
    let total_lift = mix(1.0, hemi_lift, hemi_strength);

    // Base albedo tinted slightly into cool shadows so shadowed areas stay luminous & readable
    let albedo = pbr_input.material.base_color.rgb;
    let shadow_col = albedo * mix(vec3<f32>(1.0), stylized.shadow_tint.rgb * 1.45, stylized.shadow_tint.a);
    let warm_lit = albedo * mix(vec3<f32>(1.0), vec3<f32>(1.08, 1.02, 0.94), stylized.outline_params.w);
    let stylized_base = mix(shadow_col, warm_lit, band_mid) * ramp * total_lift;

    // Preserve real shadows and emissive glow from Bevy's lighting pass
    let emissive = pbr_input.material.emissive.rgb;
    let lit_ratio = clamp(dot(out.color.rgb - emissive, vec3<f32>(0.299, 0.587, 0.114)) / max(dot(albedo, vec3<f32>(0.299, 0.587, 0.114)), 0.05), 0.32, 1.35);
    let shadow_mod = mix(0.68, 1.08, smoothstep(0.22, 0.88, lit_ratio));
    var final_rgb = stylized_base * shadow_mod + emissive;

    // Blend subtle PBR lighting back so point lights / saber glows still cast local color
    final_rgb = mix(final_rgb, out.color.rgb, 0.22);

    // Selective sun-facing Fresnel rim highlight for crisp figure-ground pop
    let rim_strength = stylized.rim_color.a;
    if (rim_strength > 0.001) {
        let fresnel = pow(1.0 - ndotv, 2.7);
        let sun_rim_mask = smoothstep(-0.25, 0.55, raw_ndotl) * 0.65 + 0.35;
        final_rgb += stylized.rim_color.rgb * fresnel * sun_rim_mask * rim_strength;
    }

    // Selective stylized ink contour on characters, droids, ships, and interactables only
    let outline_strength = stylized.outline_params.x;
    if (outline_strength > 0.001) {
        let edge = 1.0 - smoothstep(0.14, 0.27, ndotv);
        let ink_color = vec3<f32>(0.08, 0.075, 0.09);
        final_rgb = mix(final_rgb, ink_color, edge * outline_strength);
    }

    out.color = vec4<f32>(max(final_rgb, vec3<f32>(0.0)), pbr_input.material.base_color.a);

    // Apply Bevy fog & post-lighting processing
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
