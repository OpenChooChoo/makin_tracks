// TODO(PBR)
// https://docs.vulkan.org/tutorial/latest/Building_a_Simple_Engine/Loading_Models/05_pbr_rendering.html

struct Vertex {
  float3 position;
  float3 normal;
  float2 uv;
};

struct Registers {
  float4x4 ndcFromWorld;
  float3 sunToWorld; // normalised
  Vertex *vertices;
  float3 positionInWorld;
  uint firstTextureId;
};

struct VSOut {
  float4 positionInClip : SV_Position;
  float3 normal;
  float3 positionInWorld;
  float2 uv : TEXCOORD0;
}

[[vk::push_constant]]
ConstantBuffer<Registers, ScalarDataLayout> registers;

[[vk::binding(0, 0)]]
Sampler2D textures[];

static const uint NO_TEXTURE = 4294967295;

[shader("vertex")]
VSOut vs_main(uint vertexId: SV_VertexID) {
  // Pull that vertex
  Vertex vertex = registers.vertices[vertexId];

  VSOut OUT;
  OUT.positionInClip =
      mul(registers.ndcFromWorld, float4(vertex.position, 1.0));
  OUT.uv = vertex.uv;
  OUT.normal = vertex.normal;

  return OUT;
}

[shader("fragment")]
float4 fs_main(VSOut in) : SV_Target0 {
  float3 N = normalize(in.normal);
  float3 L = -registers.sunToWorld;
  float luminance = sillyLambert(N, L);
  float3 baseColour = textures[registers.firstTextureId].Sample(in.uv).rgb;

  return float4(baseColour * luminance, 1.0);
}

public float sillyLambert(float3 normal, float3 lightDirection) {
  float lambert = dot(normal, lightDirection);
  float x = 0.5 + 0.5 * lambert; // move value into the [0..1] range
  return x * x;                  // square the result
}
