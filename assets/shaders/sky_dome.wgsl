#import bevy_pbr::forward_io::VertexOutput

struct SkyParams {
    zenith: vec4<f32>,
    mid: vec4<f32>,
    horizon: vec4<f32>,
    sun_dir: vec4<f32>,     // xyz = sun direction, w = time
    sun_color: vec4<f32>,   // rgb = color, w = twin_suns (1.0 or 0.0)
    extra: vec4<f32>,       // x = gas_giant (1.0 or 0.0), y = star_intensity, z = cloud_amount
};

@group(2) @binding(0)
var<uniform> sky: SkyParams;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn value_noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash21(i + vec2<f32>(0.0, 0.0)), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

fn fbm(p: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var q = p;
    for (var i = 0; i < 4; i++) {
        v += a * value_noise(q);
        q *= 2.04;
        a *= 0.5;
    }
    return v;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_position.xyz);
    let h = clamp(dir.y, -0.25, 1.0);
    let t = sky.sun_dir.w;

    // 3-stop smooth atmospheric gradient
    let upper = smoothstep(0.18, 0.85, max(h, 0.0));
    let lower = smoothstep(-0.04, 0.24, h);
    var col = mix(sky.horizon.rgb, sky.mid.rgb, lower);
    col = mix(col, sky.zenith.rgb, upper);

    // Subtle warm horizon haze band
    let haze = exp(-abs(h - 0.02) * 8.5);
    col = mix(col, sky.horizon.rgb * 1.12, haze * 0.35);

    // Stylized drifting cloud bands (soft flat painterly bands)
    if (h > 0.03 && sky.extra.z > 0.01) {
        let uv = dir.xz / (h + 0.22) * 1.35 + vec2<f32>(t * 0.008, t * 0.003);
        let n = fbm(uv);
        let cloud_mask = smoothstep(0.50, 0.68, n) * smoothstep(0.03, 0.22, h) * (1.0 - smoothstep(0.75, 0.98, h));
        let cloud_col = mix(sky.horizon.rgb * 1.08, vec3<f32>(0.97, 0.95, 0.90), 0.55);
        col = mix(col, cloud_col, cloud_mask * sky.extra.z * 0.55);
    }

    // Crisp stars near zenith / twilight worlds
    if (sky.extra.y > 0.01 && h > 0.08) {
        let star_uv = dir.xz / (h + 0.15) * 65.0;
        let cell = floor(star_uv);
        let f = fract(star_uv) - 0.5;
        let r = hash21(cell);
        if (r > 0.982) {
            let d = length(f);
            let twinkle = 0.72 + 0.28 * sin(t * 1.8 + r * 60.0);
            let s = smoothstep(0.16, 0.02, d) * twinkle * smoothstep(0.08, 0.42, h);
            col += vec3<f32>(0.96, 0.92, 0.84) * s * sky.extra.y;
        }
    }

    // Primary stylized sun disk + soft halo
    let s1_dir = normalize(sky.sun_dir.xyz);
    let d1 = dot(dir, s1_dir);
    let halo1 = pow(max(d1, 0.0), 10.0) * 0.34;
    let disk1 = smoothstep(0.9962, 0.9974, d1);
    col += sky.sun_color.rgb * halo1;
    col = mix(col, sky.sun_color.rgb * 1.8, disk1);

    // Tatooine twin sun
    if (sky.sun_color.w > 0.5) {
        let s2_dir = normalize(s1_dir + vec3<f32>(0.18, -0.09, 0.06));
        let d2 = dot(dir, s2_dir);
        let halo2 = pow(max(d2, 0.0), 14.0) * 0.26;
        let disk2 = smoothstep(0.9976, 0.9985, d2);
        let red_sun = vec3<f32>(1.0, 0.68, 0.40);
        col += red_sun * halo2;
        col = mix(col, red_sun * 1.65, disk2);
    }

    // Endor giant crescent moon/gas giant
    if (sky.extra.x > 0.5) {
        let g_dir = normalize(vec3<f32>(0.55, 0.38, -0.74));
        let dg = dot(dir, g_dir);
        let planet_mask = smoothstep(0.968, 0.971, dg);
        if (planet_mask > 0.01) {
            let local = dir - g_dir * dg;
            let lit = smoothstep(-0.08, 0.14, dot(normalize(local + vec3<f32>(0.0001)), s1_dir));
            let bands = 0.85 + 0.15 * sin(dir.y * 95.0);
            let gas_col = vec3<f32>(0.84, 0.78, 0.66) * bands * lit;
            col = mix(col, mix(sky.zenith.rgb * 1.15, gas_col, lit), planet_mask * 0.86);
        }
    }

    return vec4<f32>(col, 1.0);
}
