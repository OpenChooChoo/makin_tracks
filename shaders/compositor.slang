// Fullscreen triangle without a vertex buffer.
// Returns clip-space position and UV.
struct VSOut {
  float4 clipPos : SV_Position;
  float2 uv : TEXCOORD0;
};

struct FSOut {
  float4 color : SV_Target0; // swapchain sRGB target
};

struct CompositorParams {
  uint textureID;
};

[[vk::push_constant]]
ConstantBuffer<CompositorParams, ScalarDataLayout> registers;

[[vk::binding(0, 0)]]
Sampler2D<float4> readTextures[];

static const float EXPOSURE = 1.0;

[shader("fragment")]
FSOut fs_main(VSOut i) {
  // No-op composite
  FSOut out;
  out.color = readTextures[registers.textureID].Sample(i.uv);
  return out;
}

// ACES-ish filmic curve (Narkowicz 2015 style fit).
// Input/output in linear space.
float3 tonemapAcesFit(float3 x) {
  // Prevent oddities from tiny negative values after post / TAA.
  x = max(x, 0.0);

  // This fit gives a nice shoulder and preserves midtones well.
  const float a = 2.51;
  const float b = 0.03;
  const float c = 2.43;
  const float d = 0.59;
  const float e = 0.14;

  return (x * (a * x + b)) / (x * (c * x + d) + e);
}
