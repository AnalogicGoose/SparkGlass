// Direct3D 11 Liquid Glass renderer. The material and multi-part morph SDF are
// `src/glass.frag`, which build.rs restates in HLSL and pastes in below.
// `src/morph.rs` holds the same outline in Rust.

cbuffer C : register(b0) {
    float2 size;            // the desktop image, px: the canvas and a border
    float2 canvas;          // px
    float2 origin;          // the canvas's corner in the image
    float reach;            // px: where the shadow has faded out
    float dark;             // 1 = dark glass
    float4 valid;           // part of the image the desktop covers (uv)
    float4 part_rect[8];    // centre xy, half size zw
    float4 part_style[8];   // radius, smoothing, capsule, melt
    float part_count;
    float tint;
    float refraction;
    float depth;
    float dispersion;
    float frost;
    float light_intensity;
    float light_angle;
    float splay;
    float shadow;
    float saturation;
    float brightness;
    float contrast;
    float clear_dimming;
    float adaptive_response;
    float ambient_reflection;
    float stacked;          // 1 = lies on other glass
    float veil;             // how much it dims what is bright behind it
    float2 _pad;
};
Texture2D t0 : register(t0); // the desktop
Texture2D t1 : register(t1); // the same, blurred
SamplerState smp : register(s0);
static float dimming = 0;   // `veil`, inside the glass

struct V { float4 pos : SV_Position; float2 uv : TEXCOORD; };

V vs(uint id : SV_VertexID) {
    V o;
    float2 uv = float2((id << 1) & 2, id & 2);
    o.uv = uv;
    o.pos = float4(uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}

// Never reads past the backdrop: the image may hang off the screen.
float4 read(Texture2D t, float2 uv, float level) {
    float4 c = t.SampleLevel(smp, clamp(uv, valid.xy, valid.zw), level);
    // Bright things most, dark ones hardly at all.
    float light = dot(c.rgb, float3(0.2126, 0.7152, 0.0722));
    return float4(c.rgb / (1 + dimming * light * light), c.a);
}

//@ glass.frag

float4 ps_glass(V i) : SV_Target {
    v_px = i.uv * canvas + origin;
    u_resolution = size;
    u_center = 0;
    u_size = 0;
    u_radius = 0;
    u_smoothing = 0;
    u_part_count = part_count;
    [unroll] for (int n = 0; n < 8; n++) {
        u_part_rect[n] = part_rect[n];
        u_part_style[n] = part_style[n];
    }

    float d = eval_parts_sd(v_px);
    dimming = veil * saturate(0.5 - d);

    u_refraction = refraction;
    u_depth = depth;
    u_dispersion = dispersion;
    u_frost = frost;
    u_light_intensity = light_intensity;
    u_light_angle = light_angle;
    u_splay = splay;
    u_tint_mode = dark;
    u_tint = tint;
    u_shadow = shadow;
    u_saturation = saturation;
    u_brightness = brightness;
    u_contrast = contrast;
    u_clear_dimming = clear_dimming;
    u_adaptive_response = adaptive_response;
    u_ambient_reflection = ambient_reflection;
    u_interaction = 0;
    u_detail = 1;
    u_opacity = 1;

    glass_main();
    // Opaque on the glass and its ring; outside, black at the shadow's
    // strength. That fades out before `reach`, where a host may cut it.
    if (frag_color.a < 1) frag_color.a *= 1 - smoothstep(0.7 * reach, reach, d);
    return frag_color;
}
