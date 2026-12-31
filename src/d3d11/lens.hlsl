// Direct3D 11 Liquid Glass renderer. The material is `src/glass.frag`, which
// build.rs restates in HLSL and pastes in below; this file only feeds it the
// melting shapes. `src/morph.rs` holds the same outline in Rust.

cbuffer C : register(b0) {
    float2 size;            // the desktop image, px: the canvas and a border
    float2 canvas;          // px
    float2 origin;          // the canvas's corner in the image
    float reach;            // px: where the shadow has faded out
    float dark;             // 1 = dark glass
    float4 valid;           // part of the image the desktop covers (uv)
    float4 bar;             // centre, half size
    float4 drops[4];        // centre, radius, union width
    float radius;           // the bar's corners
    float smoothing;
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
    float capsule;          // 1 = the bar is a capsule, 0 = a panel
    float stacked;          // 1 = lies on other glass
    float veil;             // how much it dims what is bright behind it
    float4 control_tone;
    float4 panel_tone;
    float4 tone_ends;       // and in w the share of detail that shows through
};
Texture2D t0 : register(t0); // the desktop
Texture2D t1 : register(t1); // the same, blurred
Texture2D t2 : register(t2); // the same, as softly as a panel shows its detail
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

float smooth_union(float a, float b, float k) {
    if (k < 1e-3) return min(a, b);
    float h = saturate(0.5 + 0.5 * (b - a) / k);
    return lerp(b, a, h) - k * h * (1 - h);
}

//@ glass.frag

float4 ps_glass(V i) : SV_Target {
    v_px = i.uv * canvas + origin;
    u_resolution = size;

    // glass.frag draws one shape at a time, sized by its own width and height.
    // Each pixel takes those of the shape it belongs to; where two are melting
    // together, a blend in step with the outline's.
    u_center = bar.xy;
    u_size = bar.zw * 2;
    u_radius = radius;
    u_smoothing = smoothing;
    u_merge = 0;
    float d = bar_shape(v_px - bar.xy);
    [unroll] for (int n = 0; n < 4; n++) {
        float r = drops[n].z, k = drops[n].w;
        float e = length(v_px - drops[n].xy) - r;
        float share = k < 1e-3 ? (e < d ? 1.0 : 0.0) : 1 - saturate(0.5 + 0.5 * (e - d) / k);
        u_center = lerp(u_center, drops[n].xy, share);
        u_size = lerp(u_size, (2 * r).xx, share);
        u_radius = lerp(u_radius, r, share);
        u_smoothing = lerp(u_smoothing, 0, share);
        // Leaves out the corner corrections made for a single shape.
        if (share > 0 && share < 1) u_merge = 1;
        d = smooth_union(d, e, k);
    }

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
    u_detail = tone_ends.w;
    u_inactive = 0;
    u_classic = 0;
    u_control_tone = control_tone;
    u_panel_tone = panel_tone;
    u_tone_ends = tone_ends;
    u_opacity = 1;
    u_merge_center = 0;
    u_merge_size = 0;
    u_merge_radius = 0;
    u_merge_smoothing = 0;

    glass_main();
    // Opaque on the glass and its ring; outside, black at the shadow's
    // strength. That fades out before `reach`, where a host may cut it.
    if (frag_color.a < 1) frag_color.a *= 1 - smoothstep(0.7 * reach, reach, d);
    return frag_color;
}
