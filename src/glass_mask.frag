#version 450
layout(set = 0, binding = 0, std140) uniform Params {
    vec4 u_rect;
    vec2 u_ndc_size;
    vec2 u_center;
    vec2 u_size;
    float u_radius;
    float u_smoothing;
    float u_part_count;
    vec4 u_part_rect[8];
    vec4 u_part_style[8];
};
layout(set = 0, binding = 1) uniform sampler goosic_sampler;
layout(location = 0) out vec4 goosic_frag_color;

layout(location = 0) in vec2 v_px;

const float JOIN_WIDTH = 0.56;
const float JOIN_EASE = 0.31;

float sd_shape_ex(vec2 p, vec2 half_size, float radius, float smoothing) {
    float r = clamp(radius * (1.0 + smoothing), 0.0, min(half_size.x, half_size.y));
    float n = 2.0 + 2.4 * smoothing;
    vec2 q = abs(p) - half_size + r;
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

float sd_shape(vec2 p, vec2 half_size, float radius) {
    return sd_shape_ex(p, half_size, radius, u_smoothing);
}

void main() {
    float sd = u_part_count >= 0.5
        ? eval_parts_sd(v_px)
        : sd_shape(v_px - u_center, u_size * 0.5, u_radius);
    float coverage = clamp(0.5 - sd, 0.0, 1.0);
    if (coverage <= 0.0) discard;
    goosic_frag_color = vec4(vec3(coverage), 1.0);
}
