// Fullscreen triangle without a vertex buffer.
// Returns clip-space position and UV.
struct VSOut {
  float4 clipPos : SV_Position;
  float2 uv : TEXCOORD0;
};

[shader("vertex")]
VSOut vs_main(uint vertexId: SV_VertexID) {
  // Classic fullscreen triangle covering the viewport.
  // vertexId: 0,1,2
  float2 pos;
  pos.x = (vertexId == 2) ? 3.0 : -1.0;
  pos.y = (vertexId == 1) ? 3.0 : -1.0;

  VSOut o;
  o.clipPos = float4(pos, 0.0, 1.0);

  // Map from clip-space [-1..1] to UV [0..1]
  o.uv = pos * 0.5 + 0.5;
  return o;
}
