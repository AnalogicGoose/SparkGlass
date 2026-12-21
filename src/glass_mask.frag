#version 450
layout(set = 0, binding = 0, std140) uniform Params {
    vec4 u_rect;
    vec2 u_ndc_size;
    vec2 u_center;
    vec2 u_size;
    float u_radius;
    float u_smoothing;
};
layout(set = 0, binding = 1) uniform sampler goosic_sampler;
layout(location = 0) out vec4 goosic_frag_color;

layout(location = 0) in vec2 v_px;


float sd_shape(vec2 p, vec2 half_size, float radius) {
    float r = clamp(radius * (1.0 + u_smoothing), 0.0, min(half_size.x, half_size.y));
    float n = 2.0 + 2.4 * u_smoothing;
    vec2 q = abs(p) - half_size + r;
    vec2 c = max(q, 0.0) / max(r, 1e-3);
    float corner = pow(pow(c.x, n) + pow(c.y, n), 1.0 / n) * r;
    return min(max(q.x, q.y), 0.0) + corner - r;
}

void main() {
    float sd = sd_shape(v_px - u_center, u_size * 0.5, u_radius);
    float coverage = clamp(0.5 - sd, 0.0, 1.0);
    if (coverage <= 0.0) discard;
    goosic_frag_color = vec4(vec3(coverage), 1.0);
}
