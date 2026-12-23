// `src/blur.frag`, translated and pasted in by build.rs.

cbuffer C : register(b0) {
    float2 texel;           // 1 / size of the source
    float2 direction;
    float sigma;            // in source texels; 0 copies
    float3 _unused;
    float4 valid;           // part of the source the desktop covers (uv)
};
Texture2D t0 : register(t0);
SamplerState smp : register(s0);

float4 read(Texture2D t, float2 uv, float level) {
    return t.SampleLevel(smp, clamp(uv, valid.xy, valid.zw), level);
}

//@ blur.frag

float4 ps_blur(float4 pos : SV_Position, float2 uv : TEXCOORD) : SV_Target {
    v_uv = uv;
    u_texel = texel;
    u_direction = direction;
    u_sigma = sigma;
    glass_main();
    return frag_color;
}
