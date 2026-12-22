#version 450
layout(set = 0, binding = 0, std140) uniform Params {
    vec4 u_rect;
    vec2 u_ndc_size;
    vec2 u_texel;
    vec2 u_direction;
    float u_sigma;
};
layout(set = 0, binding = 1) uniform texture2D Texture;
layout(set = 0, binding = 2) uniform sampler goosic_sampler;
layout(location = 0) out vec4 goosic_frag_color;

layout(location = 1) in vec2 v_uv;

// Textura de origen: la que se pasa a draw_texture_ex.


// Muestras a cada lado del centro. Se reparten sobre ±3 sigma, así que la
// separación entre muestras nunca pasa de ~1 texel dentro del rango del slider.
const int HALF_TAPS = 48;

void main() {
    if (u_sigma < 0.05) {
        goosic_frag_color = vec4(textureLod(sampler2D(Texture, goosic_sampler), v_uv, 0.0).rgb, 1.0);
        return;
    }

    float spacing = 3.0 * u_sigma / float(HALF_TAPS);
    vec2 step_uv = u_direction * u_texel * spacing;

    vec3 sum = vec3(0.0);
    float weight_sum = 0.0;

    for (int i = -HALF_TAPS; i <= HALF_TAPS; i++) {
        float x = float(i) * spacing;
        float w = exp(-0.5 * x * x / (u_sigma * u_sigma));
        sum += textureLod(sampler2D(Texture, goosic_sampler), v_uv + step_uv * float(i), 0.0).rgb * w;
        weight_sum += w;
    }

    goosic_frag_color = vec4(sum / weight_sum, 1.0);
}
