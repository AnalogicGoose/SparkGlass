#version 450
layout(set = 0, binding = 0, std140) uniform Params {
    vec4 u_rect;
    vec2 u_ndc_size;
    vec2 u_resolution;
    vec2 u_center;
    vec2 u_size;
    float u_radius;
    float u_smoothing;
    float u_refraction;
    float u_depth;
    float u_dispersion;
    float u_frost;
    float u_light_intensity;
    float u_light_angle;
    float u_splay;
    float u_tint_mode;
    float u_tint;
    float u_shadow;
    float u_saturation;
    float u_brightness;
    float u_contrast;
    float u_clear_dimming;
    float u_adaptive_response;
    float u_ambient_reflection;
    float u_interaction;
    float u_detail;
    float u_opacity;
    float u_part_count;
    vec4 u_part_rect[8];
    vec4 u_part_style[8];
};
layout(set = 0, binding = 1) uniform texture2D u_scene;
layout(set = 0, binding = 2) uniform texture2D u_scene_blur;
layout(set = 0, binding = 3) uniform texture2D u_stack_mask;
layout(set = 0, binding = 4) uniform sampler goosic_sampler;
layout(location = 0) out vec4 goosic_frag_color;

// Réplica del componente de Figma "Liquid Glass - Regular - Large", que está
// dividido en dos capas apiladas:
//
//   1. "Fill + Shadow" (abajo): sombra proyectada, contorno fino y el tinte,
//      blanco (variante "Regular") o negro (variante "Dark").
//   2. "Glass Effect" (arriba): efecto GLASS de Figma (refracción, profundidad,
//      dispersión, frost, luz) y dos inner shadows que iluminan los bordes
//      superior e inferior. Su relleno blanco en Multiply no altera el color.

layout(location = 0) in vec2 v_px;


// Forma

// Capa "Glass Effect"

// Capa "Fill + Shadow"

// Phase 8.5/8.8 (docs/SparkGlass_ROADMAP.md): color grade + adaptive knobs.
// All four are no-ops at their `preset()` defaults (1, 0, 1, 0, 0), so a
// surface that never sets them renders exactly as before this stage existed.

// Phase 9.5 (docs/SparkGlass_ROADMAP.md): "Interaction Illumination" — a
// surface's edge glows while it's being touched/dragged/pressed. 0 (Idle,
// see glass.rs's interaction_energy()) is a no-op.

// GOOSIC-SPIKE: scales the share of the softened backdrop kept under the frost, which is what
// the clear half of macOS's Liquid Glass slider changes. 1 = SparkGlass's own share.

// Phase 9.3 (docs/SparkGlass_ROADMAP.md): "Shared/Merged SDF" — blends
// this surface's SDF with a nearby GlassGroup member's (glass.rs's
// GlassScene::merge_partner picks which one and how strongly) so two
// close glass surfaces become one continuous shape instead of two
// overlapping ones with a visible seam. u_merge = 0 (every surface's
// default when it has no close-enough group neighbor) is a true no-op —
// merged_sd_shape() below returns exactly sd_shape() unchanged, and none
// of the other u_merge_* uniforms are read.

const vec3 INTERACTION_GLOW_COLOR = vec3(1.0, 0.98, 0.9); // warm white — reads as "lit", not "tinted"

// Calibrated directly against shipping macOS 27.3 Native Apple Liquid Glass
// (SwiftUI `.glassEffect(.regular)` and `.glassEffect(.clear)` in Light & Dark).
// Drop shadow fitted to native captures: the shape pushed 16 px down and
// blurred by about 6.5% of its short side. Large Regular panels cast a broad
// shadow, compact controls a faint one; Clear casts none.
const float PANEL_LIGHT_SHADOW_OPACITY = 0.121;
const float PANEL_DARK_SHADOW_OPACITY = 0.181;
const float CONTROL_SHADOW_OPACITY = 0.0126;
const float PANEL_SHADOW_SIGMA = 33.5;
const float CONTROL_SHADOW_SIGMA = 5.3;
const float SHADOW_OFFSET = 16.0;

// Rim light fitted to native captures of a 380x88 capsule at 2x. All three
// materials share one shape: a crisp line in the outer ~1.5 px that fades
// around the rounded ends as |ny|^2, and an inner glow held to the top and
// bottom edges. Lengths are device px at u_depth = 30 and scale with depth.
const float RIM_LINE = 0.1494;
const float RIM_LINE_WIDTH = 1.49;
const float RIM_LINE_SOFT = 0.89;
const float RIM_LINE_FALLOFF = 1.34;
const float RIM_LINE_BROAD = 0.581;
const float RIM_GLOW = 0.0962;
const float RIM_GLOW_SPAN = 3.31;
const float RIM_TAIL = 0.0083;
const float RIM_TAIL_SPAN = 5.8;
const float RIM_GLOW_FALLOFF = 4.73;
const float RIM_GLOW_BROAD = 0.711;
const float RIM_NARROW_FALLOFF = 133.0;

// Regular controls are shaded inside, relative to their core: darker in a
// band under the lit edge and toward the ends, a touch brighter across the
// lower half. Distances are in px at the calibration scale; the lower band
// is placed in half-heights so it has no seam on the medial axis.
const float BODY_TOP = 0.0130;
const float BODY_TOP_AT = 21.9;
const float BODY_TOP_WIDTH = 10.6;
const float BODY_ENDS = 0.0164;
const float BODY_ENDS_AT = 20.4;
const float BODY_ENDS_SOFT = 16.3;
const float BODY_ENDS_FALLOFF = 1.83;
const float BODY_LOWER = -0.0078;
const float BODY_LOWER_AT = 0.39;
const float BODY_LOWER_WIDTH = 0.44;
const float BODY_DARK_SCALE = 1.09;
// Regular adds the rim light at a fixed strength, tinted toward the colour
// underneath (each P3 channel scaled by 1 + 1.8 x its chroma); Clear scales
// it with the brightness of each channel (see clear_rim_gain).
const float REGULAR_RIM_GAIN = 0.97;
// Regular rim light takes on colour: Light from the glass itself, Dark from
// the frosted backdrop just outside the edge (a reflection), sampled
// RIM_REFLECT_REACH px beyond the edge along the normal.
const vec2 REGULAR_RIM_CHROMA = vec2(1.8, 1.95);   // (Light, Dark)
const float RIM_REFLECT_REACH = 32.0;
// Native Regular bends the frosted layer less than the fine detail: across
// the control it sits at FROST_LENS_SCALE of the detail's displacement and
// fades to none over the outer FROST_LENS_EDGE px.
const float FROST_LENS_SCALE = 0.4;
const float FROST_LENS_EDGE = 4.0;
const float FROST_LENS_FOLD = 0.5;
const float CLEAR_RIM_CHROMA = 0.2;

// Dark ring just outside the edge, strongest at the rounded ends, fitted per
// material: (Clear, Regular Light, Regular Dark). Its strength depends on the
// backdrop brightness t: a + b t.
// The ring is a one-pixel stroke just outside the edge, a tent profile
// about half a pixel out. Controls (compact) and panels were fitted apart;
// vectors are (Clear, Regular Light, Regular Dark).
const vec3 RING_A_CONTROL = vec3(0.652, 0.579, 0.471);
const vec3 RING_B_CONTROL = vec3(-0.450, -0.353, -0.025);
const vec3 RING_FALLOFF_CONTROL = vec3(3.82, 2.08, 2.72);
const vec3 RING_A_PANEL = vec3(0.720, 0.694, 0.522);
const vec3 RING_B_PANEL = vec3(-0.470, -0.416, 0.163);
const vec3 RING_FALLOFF_PANEL = vec3(3.69, 2.22, 1.51);
const vec2 RING_CENTER = vec2(0.500, 0.535);      // (panel, control)
const vec2 RING_HALF_WIDTH = vec2(0.757, 1.050);
// Regular Light also draws a faint hairline along the straight edges.
const vec2 LIGHT_HAIRLINE_A = vec2(0.282, 0.294);  // (panel, control)
const vec2 LIGHT_HAIRLINE_B = vec2(-0.184, -0.189);
const vec2 LIGHT_HAIRLINE_CENTER = vec2(0.417, 0.654);
const vec2 LIGHT_HAIRLINE_HALF_WIDTH = vec2(1.084, 0.609);
const vec2 LIGHT_HAIRLINE_FALLOFF = vec2(4.0, 15.8);
const float RING_REACH = 2.4;

// Share of the softened backdrop kept under the frost, fitted to native
// captures: compact Regular controls keep about a quarter, large Regular
// panels almost none, and Clear about a third at any size.
const float SOFT_TAP = 0.65;
const float PILL_SOFT_LIGHT = 0.29;
const float PILL_SOFT_DARK = 0.31;
const float PANEL_SOFT_SHARE = 0.05;
const float CLEAR_SOFT_SHARE = 0.37;

// ---------------------------------------------------------------------------
// Utilidades
// ---------------------------------------------------------------------------

// Rectángulo redondeado con esquinas continuas. El corner smoothing de Figma
// empieza la curva antes (radio * (1 + smoothing)) y la aplana en la diagonal;
// una superelipse con ese radio y exponente 2 + 2.4 * smoothing conserva el
// mismo punto medio de la esquina que el arco circular original.
// Capsule join: the circular cap eases into the straight rail over
// JOIN_WIDTH * r, starting JOIN_EASE * JOIN_WIDTH * r from the rail.
const float JOIN_WIDTH = 0.56;
// Share of the flattened-path chord the fill follows; measured with the edge
// light separated from coverage on five grey backdrops.
const float JOIN_CHORD_DEPTH = 0.5;
const float JOIN_EASE = 0.31;

float sd_shape_ex(vec2 p, vec2 half_size, float radius, float smoothing) {
    float r = clamp(radius * (1.0 + smoothing), 0.0, min(half_size.x, half_size.y));
    float n = 2.0 + 2.4 * smoothing;
    vec2 q = abs(p) - half_size + r;
    // Ease the join between the straight rail and the circular cap.
    // A hard max creates a sudden kink in the reflected image.
    if (r > 0.0 && radius >= min(half_size.x, half_size.y)) {
        float join = min(JOIN_WIDTH * r, abs(half_size.x - half_size.y));
        if (join > 0.0) {
            bool horizontal = half_size.x > half_size.y;
            float along = horizontal ? q.x : q.y;
            float h = max(join - abs(along), 0.0);
            float cap = max(along, 0.0) + JOIN_EASE * h * h / join;
            return length(vec2(cap, horizontal ? q.y : q.x)) - r;
        }
    }
    vec2 c = max(q, 0.0) / max(r, 1e-3);
    float corner = pow(pow(c.x, n) + pow(c.y, n), 1.0 / n) * r;
    return min(max(q.x, q.y), 0.0) + corner - r;
}

// Multi-part morph SDF globals populated in main() for the current pixel.
vec2 g_center = vec2(0.0);
vec2 g_size = vec2(0.0);
float g_radius = 0.0;
float g_smoothing = 0.0;
float g_capsule = 0.0;
float g_merging = 0.0;

float smooth_union_sd(float a, float b, float k) {
    if (k < 1e-3) {
        return min(a, b);
    }
    float h = clamp(0.5 + 0.5 * (b - a) / k, 0.0, 1.0);
    return mix(b, a, h) - k * h * (1.0 - h);
}

float sd_part(vec2 q, vec4 rect, vec4 style) {
    vec2 p = q - rect.xy;
    float short_side = min(rect.z, rect.w);
    if (abs(rect.z - rect.w) < 1e-4 && style.x >= short_side && style.y <= 1e-4) {
        return length(p) - short_side;
    }
    float d = sd_shape_ex(p, rect.zw, style.x, style.y);
    if (style.z > 0.0) {
        d = mix(d, sd_shape_ex(p, rect.zw, short_side, 0.0), style.z);
    }
    return d;
}

float eval_parts_sd(vec2 q) {
    float d = sd_part(q, u_part_rect[0], u_part_style[0]);
    int count = int(u_part_count + 0.5);
    for (int i = 1; i < 8; i++) {
        if (i >= count) {
            break;
        }
        d = smooth_union_sd(d, sd_part(q, u_part_rect[i], u_part_style[i]), u_part_style[i].w);
    }
    return d;
}

// This surface's own shape, using the active g_smoothing.
float sd_shape(vec2 p, vec2 half_size, float radius) {
    return sd_shape_ex(p, half_size, radius, g_smoothing);
}

// Unified SDF entry point: evaluates the multi-part morph field when
// u_part_count >= 0.5, otherwise falls back to the single surface shape.
float merged_sd_shape(vec2 p, vec2 half_size, float radius) {
    if (u_part_count >= 0.5) {
        return eval_parts_sd(p + g_center);
    }
    return sd_shape(p, half_size, radius);
}

// Native draws the capsule from a flattened path. Where the eased join
// leaves the rail, its edge is a straight chord, up to 0.3 px inside our
// curve. Returns the distance to add to the SDF so coverage and the outline
// ring follow that chord; refraction, normals and the rim light stay on the
// smooth shape.
// Apple's continuous corner (the iOS squircle, smoothing 0.6) runs up to
// 0.013 radius outside the superellipse used for it, in two humps either side
// of the diagonal. CORNER_GAP is that normal offset as a cosine series in four
// times the angle around the corner centre, in units of the corner radius.
const float CORNER_GAP_MEAN = 0.005115;
const vec4 CORNER_GAP = vec4(-0.003482, -0.003651, 0.003215, -0.000968);
const float CORNER_GAP_SMOOTHING = 0.6;

// Correction from the superellipse corner distance to the continuous corner's
// true distance. It normalises the superellipse gradient, which is up to 13%
// short on the diagonal and so widens the anti-aliased edge, then adds the gap.
float corner_fix(vec2 p, vec2 half_size, float radius, float smoothing) {
    float short_side = min(half_size.x, half_size.y);
    float r = clamp(radius * (1.0 + smoothing), 0.0, short_side);
    if (g_merging > 0.0 || r <= 0.0 || radius >= short_side) return 0.0;
    vec2 q = abs(p) - half_size + r;
    if (q.x <= 0.0 || q.y <= 0.0) return 0.0;
    float n = 2.0 + 2.4 * smoothing;
    vec2 c = q / r;
    float norm = pow(pow(c.x, n) + pow(c.y, n), 1.0 / n);
    float sd = (norm - 1.0) * r;
    vec2 g = pow(c, vec2(n - 1.0)) / pow(norm, n - 1.0);
    float sd_true = sd / max(length(g), 1e-3);
    vec2 dir = normalize(q);
    float c4 = 2.0 * pow(dir.y * dir.y - dir.x * dir.x, 2.0) - 1.0;
    float c8 = 2.0 * c4 * c4 - 1.0;
    float c12 = 2.0 * c4 * c8 - c4;
    float c16 = 2.0 * c4 * c12 - c8;
    float gap = CORNER_GAP_MEAN + dot(CORNER_GAP, vec4(c4, c8, c12, c16));
    float amount = clamp(smoothing / CORNER_GAP_SMOOTHING, 0.0, 1.0);
    return sd_true - sd - amount * radius * gap;
}

float join_chord(vec2 p, vec2 half_size, float radius) {
    float short_side = min(half_size.x, half_size.y);
    if (g_merging > 0.0 || radius < short_side) {
        return 0.0;
    }
    float r = short_side;
    float join = min(JOIN_WIDTH * r, abs(half_size.x - half_size.y));
    vec2 q = abs(p) - half_size + r;
    float along = half_size.x > half_size.y ? q.x : q.y;
    if (join <= 0.0 || along >= 0.0 || along <= -join) {
        return 0.0;
    }
    float h = join + along;
    float cap = JOIN_EASE * h * h / join;
    float end = JOIN_EASE * join;
    float dip_curve = r - sqrt(r * r - cap * cap);
    float dip_end = r - sqrt(r * r - end * end);
    return dip_end * h / join - dip_curve;
}

float erf_approx(float x) {
    return sign(x) * sqrt(1.0 - exp(-1.2732395 * x * x));
}

// Cobertura de una forma desenfocada con un Gaussiano de desviación `sigma`.
float blurred_coverage(float sd, float sigma) {
    return 0.5 - 0.5 * erf_approx(sd / (max(sigma, 1e-3) * 1.41421356));
}

float hard_coverage(float sd) {
    return clamp(0.5 - sd, 0.0, 1.0);
}

vec2 screen_uv(vec2 px) {
    vec2 uv = clamp(px / u_resolution, 0.0, 1.0);
    return uv;
}

vec2 shape_normal(vec2 p, vec2 half_size) {
    vec2 e = vec2(0.5, 0.0);
    vec2 n2 = vec2(
        merged_sd_shape(p + e.xy, half_size, g_radius) - merged_sd_shape(p - e.xy, half_size, g_radius),
        merged_sd_shape(p + e.yx, half_size, g_radius) - merged_sd_shape(p - e.yx, half_size, g_radius)
    );
    float n2_len = length(n2);
    return n2_len > 1e-5 ? n2 / n2_len : vec2(0.0);
}

float regular_amount() {
    return clamp((u_tint - 0.15) / 0.85, 0.0, 1.0);
}

// The calibration ran at u_depth = 30 on a 2x display; px-sized details
// (rim line, ring) scale with depth so HiDPI hosts keep the same look.
float calibration_scale() {
    return u_depth > 0.0 ? u_depth / 30.0 : 1.0;
}

vec3 sample_dispersed_u_scene( vec2 px, vec2 offset) {
    float spread = 0.12 * u_dispersion;
    return vec3(
        textureLod(sampler2D(u_scene, goosic_sampler), screen_uv(px + offset * (1.0 - spread)), 0.0).r,
        textureLod(sampler2D(u_scene, goosic_sampler), screen_uv(px + offset), 0.0).g,
        textureLod(sampler2D(u_scene, goosic_sampler), screen_uv(px + offset * (1.0 + spread)), 0.0).b
    );
}
vec3 sample_dispersed_u_scene_blur( vec2 px, vec2 offset) {
    float spread = 0.12 * u_dispersion;
    return vec3(
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset * (1.0 - spread)), 0.0).r,
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset), 0.0).g,
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset * (1.0 + spread)), 0.0).b
    );
}

// Native glass keeps a lightly softened copy of the backdrop (roughly a
// 0.8 px Gaussian) under its broad frost. Four bilinear taps on a diagonal
// give that softness without an extra blur pass.
vec3 sample_soft(vec2 px, vec2 offset) {
    vec2 a = vec2(SOFT_TAP, SOFT_TAP);
    vec2 b = vec2(SOFT_TAP, -SOFT_TAP);
    return 0.25 * (
        sample_dispersed_u_scene( px + a, offset) + sample_dispersed_u_scene( px - a, offset) +
        sample_dispersed_u_scene( px + b, offset) + sample_dispersed_u_scene( px - b, offset)
    );
}

// ---------------------------------------------------------------------------
// Capa 1: "Fill + Shadow"
// ---------------------------------------------------------------------------

// Sizes are compared at the calibration scale, like the compact factor in
// layer_glass: 0 for a 640x498 panel, 1 for a 380x88 control.
float compact_amount() {
    return 1.0 - smoothstep(88.0, 498.0, min(g_size.x, g_size.y) / calibration_scale());
}

float layer_shadow(vec2 p, vec2 half_size, float coverage) {
    float reg_amt = regular_amount();
    float compact = compact_amount();
    float scale = calibration_scale();
    float panel = mix(PANEL_LIGHT_SHADOW_OPACITY, PANEL_DARK_SHADOW_OPACITY, u_tint_mode);
    float opacity = reg_amt * mix(panel, CONTROL_SHADOW_OPACITY, compact);
    float sigma = mix(PANEL_SHADOW_SIGMA, CONTROL_SHADOW_SIGMA, compact) * scale;
    float sd = merged_sd_shape(p - vec2(0.0, SHADOW_OFFSET * scale), half_size, g_radius);
    return u_shadow * opacity * blurred_coverage(sd, sigma) * (1.0 - coverage);
}

// Dark ring around the edge, applied to the composited pixel. It is
// strongest where the normal points along x (the rounded ends of a
// horizontal capsule) and fades as |nx|^falloff toward the straight edges.
float layer_ring(float sd, vec2 nr, vec3 backdrop) {
    float reg_amt = regular_amount();
    float compact = compact_amount();
    float t = dot(backdrop, vec3(0.2126, 0.7152, 0.0722));
    float s = sd / calibration_scale();
    vec2 regular = vec2(1.0 - u_tint_mode, u_tint_mode);
    vec3 ra = mix(RING_A_PANEL, RING_A_CONTROL, compact);
    vec3 rb = mix(RING_B_PANEL, RING_B_CONTROL, compact);
    vec3 rf = mix(RING_FALLOFF_PANEL, RING_FALLOFF_CONTROL, compact);
    float a = mix(ra.x, dot(ra.yz, regular), reg_amt);
    float b = mix(rb.x, dot(rb.yz, regular), reg_amt);
    float falloff = mix(rf.x, dot(rf.yz, regular), reg_amt);
    float center = mix(RING_CENTER.x, RING_CENTER.y, compact);
    float half_width = mix(RING_HALF_WIDTH.x, RING_HALF_WIDTH.y, compact);
    float tent = clamp(1.0 - abs(s - center) / half_width, 0.0, 1.0);
    float ring = tent * max(a + b * t, 0.0) * pow(abs(nr.x), falloff);
    float h_center = mix(LIGHT_HAIRLINE_CENTER.x, LIGHT_HAIRLINE_CENTER.y, compact);
    float h_half = mix(LIGHT_HAIRLINE_HALF_WIDTH.x, LIGHT_HAIRLINE_HALF_WIDTH.y, compact);
    float h_tent = clamp(1.0 - abs(s - h_center) / h_half, 0.0, 1.0);
    float h_a = mix(LIGHT_HAIRLINE_A.x, LIGHT_HAIRLINE_A.y, compact);
    float h_b = mix(LIGHT_HAIRLINE_B.x, LIGHT_HAIRLINE_B.y, compact);
    float h_falloff = mix(LIGHT_HAIRLINE_FALLOFF.x, LIGHT_HAIRLINE_FALLOFF.y, compact);
    float hairline = reg_amt * (1.0 - u_tint_mode) * max(h_a + h_b * t, 0.0);
    ring += h_tent * hairline * pow(abs(nr.y), h_falloff);
    return clamp(ring, 0.0, 1.0);
}

vec3 adjust_saturation(vec3 col, float sat) {
    float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
    return mix(vec3(luma), col, sat);
}

// Native glass applies its tint to Display P3-encoded values. Both spaces
// share the sRGB transfer curve and D65 white, so neutral greys are the same
// in each; only saturated colours differ. GLSL matrices are column-major.
const mat3 SRGB_TO_P3 = mat3(
    0.822463, 0.033197, 0.017085,
    0.177537, 0.966803, 0.072401,
    0.0, 0.0, 0.910515
);
const mat3 P3_TO_SRGB = mat3(
    1.22494, -0.04206, -0.01964,
    -0.22494, 1.04206, -0.07864,
    0.0, 0.0, 1.09828
);
const vec3 LUMA_709 = vec3(0.2126, 0.7152, 0.0722);

vec3 decode_srgb(vec3 c) {
    c = max(c, 0.0);
    return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c));
}

vec3 encode_srgb(vec3 l) {
    l = max(l, 0.0);
    return mix(12.92 * l, 1.055 * pow(l, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, l));
}

// Tint curve fitted to native captures in P3-encoded values, with l the
// Rec. 709 luma: T = a.x + a.y l + a.z l^2 + chroma (b.x + b.y l + b.z chroma).
// The curve is linear in its coefficients, so blending coefficients is the
// same as blending the tinted colours.
const vec3 PILL_LIGHT_A = vec3(0.5215, 0.5010, -0.0347);
const vec3 PILL_LIGHT_B = vec3(0.9392, -0.0873, -0.0684);
const vec3 PILL_DARK_A = vec3(0.1229, 0.9813, -0.3908);
const vec3 PILL_DARK_B = vec3(1.2043, -0.3270, 0.1021);
const vec3 PANEL_LIGHT_A = vec3(0.5347, 0.5960, -0.1337);
const vec3 PANEL_LIGHT_B = vec3(1.1526, -0.6327, -0.0273);
const vec3 PANEL_DARK_A = vec3(0.1217, 0.9365, -0.5853);
const vec3 PANEL_DARK_B = vec3(1.2761, -0.7750, 0.1101);
// Regular glass also adapts to what it hides. busy is the luma gap between
// the sharp and the frosted backdrop at the pixel; the tinted colour moves by
// busy * (x + y * tinted), lighter in Light and darker in Dark.
const vec2 CONTROL_ADAPT_LIGHT = vec2(0.0295, 0.0864);
const vec2 CONTROL_ADAPT_DARK = vec2(-0.0709, -0.1500);
const vec2 PANEL_ADAPT_LIGHT = vec2(0.1075, -0.0846);
const vec2 PANEL_ADAPT_DARK = vec2(-0.0589, 0.0831);
const vec3 CLEAR_TINT_A = vec3(0.1250, 0.9581, -0.0032);
const vec3 CLEAR_TINT_B = vec3(1.0441, 0.0184, 0.0150);
const vec3 IDENTITY_TINT_A = vec3(0.0, 1.0, 0.0);
const vec3 IDENTITY_TINT_B = vec3(1.0, 0.0, 0.0);

vec3 srgb_to_p3(vec3 c) {
    return encode_srgb(SRGB_TO_P3 * decode_srgb(c));
}

vec3 p3_to_srgb(vec3 c) {
    return clamp(encode_srgb(P3_TO_SRGB * decode_srgb(clamp(c, 0.0, 1.0))), 0.0, 1.0);
}

// Native composites the glass over the backdrop before anything is clipped,
// so a rim light brighter than white still brightens a partly covered edge
// pixel. The colour is converted inside the P3 gamut, as native clips it,
// and only each channel's overshoot past white is carried on to main().
vec3 p3_to_srgb_ext(vec3 c) {
    return p3_to_srgb(c) + max(c - 1.0, 0.0);
}

// Returns the tinted colour still P3-encoded, so the rim light can be added
// in the same space before the single conversion back to sRGB.
vec3 layer_tint_p3(vec3 col, float compact) {
    float clear_amt = clamp(u_tint / 0.15, 0.0, 1.0);
    float reg_amt = regular_amount();

    vec3 light_a = mix(PANEL_LIGHT_A, PILL_LIGHT_A, compact);
    vec3 light_b = mix(PANEL_LIGHT_B, PILL_LIGHT_B, compact);
    vec3 dark_a = mix(PANEL_DARK_A, PILL_DARK_A, compact);
    vec3 dark_b = mix(PANEL_DARK_B, PILL_DARK_B, compact);
    vec3 a = mix(mix(IDENTITY_TINT_A, CLEAR_TINT_A, clear_amt), mix(light_a, dark_a, u_tint_mode), reg_amt);
    vec3 b = mix(mix(IDENTITY_TINT_B, CLEAR_TINT_B, clear_amt), mix(light_b, dark_b, u_tint_mode), reg_amt);

    vec3 p3 = srgb_to_p3(col);
    float l = dot(p3, LUMA_709);
    vec3 chroma = p3 - l;
    vec3 tinted = a.x + l * (a.y + a.z * l) + chroma * (b.x + b.y * l + b.z * chroma);
    return clamp(tinted, 0.0, 1.0);
}

// Clear's rim light grows with the brightness underneath up to mid-tones,
// then backs off as the channel nears white. Per channel, P3-encoded.
vec3 clear_rim_gain(vec3 p3) {
    return (1.376 + 2.427 * p3) * (1.0 - smoothstep(0.654, 1.0, p3));
}

// ---------------------------------------------------------------------------
// Capa 2: "Glass Effect"
// ---------------------------------------------------------------------------

// Additive blur booster for glass-on-glass overlap: two sequential Gaussian
// passes of radius sigma only combine in quadrature (sqrt(2) * sigma). Where
// `stack_response > 0`, sampling an 8-tap wide ring on the already-smooth
// `u_scene_blur` adds the missing variance so overlapping glass achieves true
// additive blur radius (sigma_1 + sigma_2).
vec3 sample_blurred_additive(vec2 px, vec2 offset, float stack_response) {
    vec3 center = sample_dispersed_u_scene_blur( px, offset);
    if (stack_response <= 0.005 || u_frost <= 0.25) {
        return center;
    }
    float r = u_frost * 0.95 * stack_response;
    float d = r * 0.70710678;
    vec3 ring =
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(r, 0.0)), 0.0).rgb +
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(-r, 0.0)), 0.0).rgb +
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(0.0, r)), 0.0).rgb +
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(0.0, -r)), 0.0).rgb +
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(d, d)), 0.0).rgb +
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(-d, d)), 0.0).rgb +
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(d, -d)), 0.0).rgb +
        textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(px + offset + vec2(-d, -d)), 0.0).rgb;
    return mix(center, (center * 2.0 + ring) / 10.0, stack_response);
}

float body_shading(vec2 p, vec2 half_size, float d, vec2 nr, float ca, float sa) {
    float top = BODY_TOP * exp(-pow((d - BODY_TOP_AT) / BODY_TOP_WIDTH, 2.0)) * max(-nr.y, 0.0);
    float ends = BODY_ENDS
        * (1.0 - smoothstep(BODY_ENDS_AT - BODY_ENDS_SOFT, BODY_ENDS_AT + BODY_ENDS_SOFT, d))
        * pow(abs(nr.x), BODY_ENDS_FALLOFF);
    float across = -sa * p.x + ca * p.y;
    float extent = abs(sa) * half_size.x + abs(ca) * half_size.y;
    float v = across / max(extent, 1.0);
    float lower = BODY_LOWER * exp(-pow((v - BODY_LOWER_AT) / BODY_LOWER_WIDTH, 2.0));
    return top + ends + lower;
}

// Native fills the capsule's shoulder from a shallower edge than the one its
// rim light fades with: the fill follows half the flattened-path chord, the
// light the whole chord. main() sets this to the light's coverage over the
// fill's, so the light ends up weighted by its own coverage.
float g_light_scale = 1.0;

vec3 layer_glass(vec2 p, vec2 half_size, float sd, vec2 n2) {
    float dist = max(-sd, 0.0);
    float bezel = max(min(u_depth * 1.07, min(half_size.x, half_size.y)), 1.0);
    float t = clamp(dist / bezel, 0.0, 1.0);

    // The 380x88 control and 640x498 panel use the same 30px optical
    // depth. Normalise by the unclipped depth so HiDPI scaling cancels
    // out and a long toolbar behaves like a short pill of equal height.
    float scale = calibration_scale();
    float compact = compact_amount();

    float glass_below_coverage = textureLod(sampler2D(u_stack_mask, goosic_sampler), screen_uv(v_px), 0.0).r;
    float stack_response = smoothstep(0.0, 1.0, glass_below_coverage);
    float reg_amt = regular_amount();

    // Displacement measured along the normals of the native capsule.
    // Regular returns to the undistorted backdrop sooner than Clear.
    float panel_fold = mix(-0.22, 1.0, smoothstep(0.0, max(1.0, min(5.5, bezel * 0.22)), dist));
    // Clear panels bend the backdrop far harder than Regular ones: native
    // samples about 100 px inward at the edge, easing to nothing at the
    // bezel depth, without the outward fold.
    float clear_panel_lens = 1.6343 * pow(1.0 - t, 0.7635) / (1.0 + 3.1538 * t);
    float panel_lens = mix(clear_panel_lens, 0.92 * pow(1.0 - t, 1.65) * panel_fold, reg_amt);
    float reach = mix(0.94, 0.68, reg_amt);
    float control_lens = mix(0.75, 0.58, reg_amt)
        * pow(max(1.0 - t / reach, 0.0), mix(1.35, 1.56, reg_amt))
        / (1.0 + mix(2.52, 3.11, reg_amt) * t);
    vec2 offset = -n2 * (u_refraction * bezel * mix(panel_lens, control_lens, compact));

    vec3 soft = sample_soft(v_px, offset);
    float frost_bend = mix(1.0, mix(-FROST_LENS_FOLD, FROST_LENS_SCALE,
        smoothstep(0.0, FROST_LENS_EDGE * scale, dist)), reg_amt * compact);
    vec3 blurred = sample_blurred_additive(v_px, offset * frost_bend, stack_response);
    float effective_frost = u_frost * (1.0 + stack_response);
    float frost = clamp(effective_frost / 2.0, 0.0, 1.0);

    // The frost alone loses the fine structure native glass keeps. Its share
    // of the softened backdrop grows as the surface shrinks; Clear keeps a
    // fixed share. Glass seen through glass stays diffuse.
    float pill_share = mix(PILL_SOFT_LIGHT, PILL_SOFT_DARK, u_tint_mode);
    float soft_share = mix(CLEAR_SOFT_SHARE, mix(PANEL_SOFT_SHARE, pill_share, compact), reg_amt) * (1.0 - stack_response);
    soft_share = clamp(soft_share * u_detail, 0.0, 1.0); // GOOSIC-SPIKE
    vec3 col = mix(soft, blurred, frost * (1.0 - soft_share));

    float local_busyness = clamp(length(soft - blurred) * 2.0, 0.0, 1.0) * u_adaptive_response;

    vec3 tinted = layer_tint_p3(col, compact);

    // Rim light, added in P3 like the tint. The light angle rotates the
    // normal, so 0 degrees lights the top and bottom edges.
    float light_scale = u_light_intensity * 4.0;
    float angle = radians(u_light_angle);
    float ca = cos(angle);
    float sa = sin(angle);
    vec2 nr = vec2(ca * n2.x + sa * n2.y, -sa * n2.x + ca * n2.y);
    float facing = abs(nr.y);
    float d = dist / scale;
    float x = clamp((d - (RIM_LINE_WIDTH - RIM_LINE_SOFT)) / (2.0 * RIM_LINE_SOFT), 0.0, 1.0);
    // Each part of the rim light has a broad share that follows the turn of
    // the edge and a narrow share that only lights edges squarely facing the
    // light, so straight runs are brighter than the start of a curve.
    float narrow = pow(facing, RIM_NARROW_FALLOFF);
    float line = RIM_LINE * (1.0 - x * x * (3.0 - 2.0 * x))
        * mix(narrow, pow(facing, RIM_LINE_FALLOFF), RIM_LINE_BROAD);
    float glow = (RIM_GLOW * exp(-d / RIM_GLOW_SPAN) + RIM_TAIL * exp(-d / RIM_TAIL_SPAN))
        * mix(narrow, pow(facing, RIM_GLOW_FALLOFF), RIM_GLOW_BROAD);
    vec3 reflected = srgb_to_p3(textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(v_px + n2 * (dist + RIM_REFLECT_REACH * scale)), 0.0).rgb);
    vec3 rim_source = mix(tinted, reflected, reg_amt * u_tint_mode);
    vec3 rim_chroma = rim_source - dot(rim_source, LUMA_709);
    vec3 clear_gain = clear_rim_gain(tinted) * max(1.0 + CLEAR_RIM_CHROMA * rim_chroma, 0.0);
    float regular_chroma = mix(REGULAR_RIM_CHROMA.x, REGULAR_RIM_CHROMA.y, u_tint_mode);
    vec3 regular_gain = REGULAR_RIM_GAIN * max(1.0 + regular_chroma * rim_chroma, 0.0);
    vec3 gain = mix(clear_gain, regular_gain, reg_amt);
    float shade = body_shading(p, half_size, d, nr, ca, sa) * mix(1.0, BODY_DARK_SCALE, u_tint_mode);
    tinted *= 1.0 - reg_amt * compact * shade;
    float busy = abs(dot(soft - blurred, LUMA_709)) * (1.0 - stack_response);
    busy *= min(u_detail, 1.0); // GOOSIC-SPIKE: detail that does not show cannot be adapted to.
    vec2 adapt = mix(mix(PANEL_ADAPT_LIGHT, CONTROL_ADAPT_LIGHT, compact),
        mix(PANEL_ADAPT_DARK, CONTROL_ADAPT_DARK, compact), u_tint_mode);
    tinted = clamp(tinted + reg_amt * busy * (adapt.x + adapt.y * tinted), 0.0, 1.0);

    float strength = light_scale * (1.0 + 0.25 * local_busyness);
    col = p3_to_srgb_ext(tinted + g_light_scale * strength * gain * (line + glow));

    // Preserve Apple's rich stacked vibrancy when frosted glass overlaps frosted glass.
    col = max(adjust_saturation(col, mix(1.0, 1.28, stack_response * reg_amt)), 0.0);

    float local_luma = dot(col, vec3(0.299, 0.587, 0.114));
    col *= 1.0 - u_clear_dimming * local_luma * 0.5;

    float ambient_band = 1.0 - smoothstep(0.0, bezel * 0.45, dist);
    vec3 ambient_color = textureLod(sampler2D(u_scene_blur, goosic_sampler), screen_uv(v_px + n2 * bezel * 1.2), 0.0).rgb;
    col = mix(col, ambient_color, ambient_band * u_ambient_reflection * 0.6);

    float interaction_band = 1.0 - smoothstep(0.0, bezel * 0.5, dist);
    col += u_interaction * interaction_band * INTERACTION_GLOW_COLOR * 0.18;

    float gray = dot(col, vec3(0.299, 0.587, 0.114));
    col = mix(vec3(gray), col, u_saturation);
    col = (col - 0.5) * u_contrast + 0.5 + u_brightness;

    return max(col, 0.0);
}

void main() {
    if (u_part_count >= 0.5) {
        g_center = u_part_rect[0].xy;
        g_size = u_part_rect[0].zw * 2.0;
        g_radius = u_part_style[0].x;
        g_smoothing = u_part_style[0].y;
        g_capsule = u_part_style[0].z;
        g_merging = 0.0;
        float d = sd_part(v_px, u_part_rect[0], u_part_style[0]);
        int count = int(u_part_count + 0.5);
        for (int i = 1; i < 8; i++) {
            if (i >= count) {
                break;
            }
            float k = u_part_style[i].w;
            float e = sd_part(v_px, u_part_rect[i], u_part_style[i]);
            float share = k < 1e-3
                ? (e < d ? 1.0 : 0.0)
                : 1.0 - clamp(0.5 + 0.5 * (e - d) / k, 0.0, 1.0);
            g_center = mix(g_center, u_part_rect[i].xy, share);
            g_size = mix(g_size, u_part_rect[i].zw * 2.0, share);
            g_radius = mix(g_radius, u_part_style[i].x, share);
            g_smoothing = mix(g_smoothing, u_part_style[i].y, share);
            g_capsule = mix(g_capsule, u_part_style[i].z, share);
            if (share > 0.0 && share < 1.0) {
                g_merging = 1.0;
            }
            d = smooth_union_sd(d, e, k);
        }
    } else {
        g_center = u_center;
        g_size = u_size;
        g_radius = u_radius;
        g_smoothing = u_smoothing;
        g_capsule = 1.0;
        g_merging = 0.0;
    }

    vec2 half_size = g_size * 0.5;
    vec2 p = v_px - g_center;
    float sd = merged_sd_shape(p, half_size, g_radius);
    float chord = u_part_count >= 0.5
        ? g_capsule * join_chord(p, half_size, min(half_size.x, half_size.y))
        : join_chord(p, half_size, g_radius);
    float sd_fill = sd + corner_fix(p, half_size, g_radius, g_smoothing);
    float sd_edge = sd_fill + JOIN_CHORD_DEPTH * chord;
    float coverage = hard_coverage(sd_edge);
    g_light_scale = coverage > 0.0 ? hard_coverage(sd_fill + chord) / coverage : 1.0;

    float shadow = layer_shadow(p, half_size, coverage);

    float ring_reach = hard_coverage(sd_edge - RING_REACH * calibration_scale());
    if (ring_reach <= 0.0) {
        if (shadow < 0.002) {
            discard;
        }
        goosic_frag_color = vec4(0.0, 0.0, 0.0, shadow * u_opacity);
        return;
    }

    vec2 n2 = shape_normal(p, half_size);
    vec3 backdrop = textureLod(sampler2D(u_scene, goosic_sampler), screen_uv(v_px), 0.0).rgb * (1.0 - shadow);
    vec3 col = backdrop;
    if (coverage > 0.0) {
        col = mix(backdrop, layer_glass(p, half_size, sd, n2), coverage);
    }

    float angle = radians(u_light_angle);
    vec2 nr = vec2(cos(angle) * n2.x + sin(angle) * n2.y, -sin(angle) * n2.x + cos(angle) * n2.y);
    col *= 1.0 - layer_ring(sd_fill + chord, nr, backdrop);
    goosic_frag_color = vec4(clamp(col, 0.0, 1.0), u_opacity);
}
