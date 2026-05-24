static const float RIBBON_HALF_WIDTH = 0.06;
static const uint MAX_SEGS_PER_PATH = 1024;
static const uint STRIPS_PER_SEG = 1;
static const float STRIP_INTERPOLANT = 1.0 / float(STRIPS_PER_SEG);
static const uint VERTS_PER_STRIP = 6;
static const uint VERTS_PER_SEG = STRIPS_PER_SEG * VERTS_PER_STRIP;
static const uint MAX_VERTS_PER_PATH = MAX_SEGS_PER_PATH * VERTS_PER_SEG;

// Colors: mid, first, last (debug tints)
static const float3 COL_CURRENT = float3(1.0, 0.0, 1.0); // magenta
static const float3 COL_MID = float3(1.0, 1.0, 0.0);     // yellow
static const float3 COL_FIRST = float3(0.0, 0.9, 1.0);   // cyan
static const float3 COL_LAST = float3(1.0, 0.3, 0.3);    // salmon

struct Vertex {
  float3 position;
  float3 colour;
  float2 uv;
}

struct Path {
  LngLat *points;
  uint length;
  uint current_index;
}

struct TrackSegment {
  float3 start;
  float3 cp1;
  float3 cp2;
  float3 end;
}

struct LngLat {
  float lng;
  float lat;
}

struct VkCmdMultiDrawIndirect {
  uint vertex_count;
  uint instance_count;
  uint first_vertex;
  uint first_instance;
}

struct Registers {
  float4x4 mvp;
  Path *path_buffer;
  Vertex *vertex_buffer;
  VkCmdMultiDrawIndirect *command_buffer;
  uint grid_size;
}

Sampler2D textures[];

[[vk::push_constant]]
ConstantBuffer<Registers> registers;

[shader("compute")]
[numthreads(1, 1, 1)]
void generate_vertices(uint3 thread_id: SV_DispatchThreadID) {
  uint path_index = thread_id.x;

  Path *paths = registers.path_buffer;
  Vertex *vertices = registers.vertex_buffer;
  VkCmdMultiDrawIndirect *command_buffers = registers.command_buffer;

  // Get the path
  Path path = paths[path_index];

  // Calculate the cursor for the *start* of this path
  uint path_cursor = path_index * MAX_VERTS_PER_PATH;

  // for (int i = 0; i < path.length; i++) {
  //   // Fetch the segment
  //   TrackSegment s = path.segments[i];

  //   // Calculate the cursor for the *start* of this segment
  //   uint cursor = path_cursor + i * VERTS_PER_SEG;

  //   for (int i = 0; i < STRIPS_PER_SEG - -1; i++) {
  //     float start_t = i * STRIP_INTERPOLANT;
  //     float3 start = bezier_position(start_t, s);

  //     float end_t = (i + 1) * STRIP_INTERPOLANT;
  //     float3 end = bezier_position(end_t, s);

  //     // Emit a ribbon from start -> end
  //     float3 aL, aR, bL, bR;
  //     make_ribbon_corners(start, end, aL, aR, bL, bR);

  //     // Write them vertices
  //     float3 colour = COL_MID;
  //     emit_strip(cursor, vertices, aL, aR, bL, bR, colour);
  //   }
  // }
  for (int i = 0; i < path.length - 1; i++) {
    // Fetch them points
    LngLat start_point = path.points[i];
    float2 start_uv = lnglat_to_uv(start_point);
    float3 start = uv_to_position(start_uv);

    LngLat end_point = path.points[i + 1];
    float2 end_uv = lnglat_to_uv(end_point);
    float3 end = uv_to_position(end_uv);

    if (length(end - start) > 10.0) {
      continue;
    }

    // Calculate the cursor for the *start* of this segment
    uint cursor = path_cursor + i * VERTS_PER_SEG;

    // Emit a ribbon from start -> end
    float3 aL, aR, bL, bR;
    make_ribbon_corners(start, end, aL, aR, bL, bR);

    // Write them vertices
    float3 colour = float3(0.1);
    emit_strip(cursor, vertices, aL, aR, bL, bR, start_uv, end_uv, colour);
  }

  // Get the number of vertices we *actually* created
  uint vertex_count = path.length * VERTS_PER_SEG;

  VkCmdMultiDrawIndirect command;
  command.vertex_count = vertex_count;
  command.instance_count = 1;
  command.first_vertex = path_cursor;
  command.first_instance = 0;

  command_buffers[path_index] = command;
}

float2 lnglat_to_uv(LngLat p) {
  static const float left_lon = 103.2918056;
  static const float right_lon = 104.2979167;
  static const float bottom_lat = 1.0048611;
  static const float top_lat = 1.6484722;

  // 1) lon/lat -> normalized [0..1]
  float u = (p.lng - left_lon) / (right_lon - left_lon);
  float v = (p.lat - bottom_lat) / (top_lat - bottom_lat);
  v = 1.0 - v;

  return float2(u, v);
}

float3 uv_to_position(float2 uv) {
  const float grid_size = registers.grid_size;

  float offset = -(grid_size * 0.5) + 0.5;
  float span = (grid_size - 1.0);
  // 3) normalized -> world XZ on your grid
  float x = offset + uv.x * span;
  float z = offset + uv.y * span;

  float3 nudge = float3(-0.5, 0.0, 0.5);
  float3 position = float3(x, 0., z);
  return position + nudge;
}

// Emit one strip:
// - pushes a quad as a triangle list (6 vertices) into the vertex buffer at
// cursor
// - increments the cursor
void emit_strip(inout uint cursor, Vertex *verts, float3 aL, float3 aR,
                float3 bL, float3 bR, float2 uvA, float2 uvB, float3 col) {
  // Triangle 1: aL, aR, bL
  verts[cursor + 0].position = aL;
  verts[cursor + 0].colour = col;
  verts[cursor + 0].uv = uvA;

  verts[cursor + 1].position = aR;
  verts[cursor + 1].colour = col;
  verts[cursor + 1].uv = uvA;

  verts[cursor + 2].position = bL;
  verts[cursor + 2].colour = col;
  verts[cursor + 2].uv = uvB;

  // Triangle 2: aR, bR, bL
  verts[cursor + 3].position = aR;
  verts[cursor + 3].colour = col;
  verts[cursor + 3].uv = uvA;

  verts[cursor + 4].position = bR;
  verts[cursor + 4].colour = col;
  verts[cursor + 4].uv = uvB;

  verts[cursor + 5].position = bL;
  verts[cursor + 5].colour = col;
  verts[cursor + 5].uv = uvB;

  cursor += VERTS_PER_STRIP;
}

// Build left/right offsets for a ribbon around the segment (XZ plane).
// Returns (aL, aR, bL, bR).
void make_ribbon_corners(float3 a, float3 b, out float3 aL, out float3 aR,
                         out float3 bL, out float3 bR) {
  // Segment direction in XZ
  float2 d = float2(b.x - a.x, b.z - a.z);
  float dl = length(d);

  // Guard against zero-length to avoid NaNs; pick an arbitrary axis if needed
  float2 dir = (dl > 1e-6) ? (d / dl) : float2(1.0, 0.0);

  // Perpendicular in XZ (left-handed)
  float2 n = float2(-dir.y, dir.x) * RIBBON_HALF_WIDTH;

  // Build corners (same Y for all)
  aL = float3(a.x - n.x, a.y, a.z - n.y);
  aR = float3(a.x + n.x, a.y, a.z + n.y);
  bL = float3(b.x - n.x, b.y, b.z - n.y);
  bR = float3(b.x + n.x, b.y, b.z + n.y);
}

/// Does what it says on the tin!
float3 bezier_position(float t, TrackSegment s) {
  float3 a = lerp(s.start, s.cp1, t);
  float3 b = lerp(s.cp1, s.cp2, t);
  float3 c = lerp(s.cp2, s.end, t);
  float3 d = lerp(a, b, t);
  float3 e = lerp(b, c, t);
  return lerp(d, e, t);
}

// VS output payload
struct VSOut {
  float4 position : SV_Position;
  [[vk::location(0)]]
  float3 colour : COLOR0;
};

[shader("vertex")]
VSOut vs_main(uint vertex_id: SV_VertexID) {
  VSOut OUT;

  // Vertex *PULL*
  Vertex v = registers.vertex_buffer[vertex_id];
  v.position.y = get_height(v.uv) + 0.2;

  // InterPOLate
  OUT.position = mul(float4(v.position, 1.0), registers.mvp);
  OUT.colour = v.colour;

  return OUT;
}

float get_height(float2 uv) {
  static const float MAX_HEIGHT = 185.0;
  static const float SCALE_FACTOR = 0.01;
  static const float SCALED_MAX_HEIGHT = MAX_HEIGHT * SCALE_FACTOR;

  float sample = textures[0].SampleLevel(uv, 0).r;
  sample = clamp(sample, -1.0, MAX_HEIGHT);
  sample = sample * SCALE_FACTOR;

  return sample;
}

[shader("fragment")]
float4 fs_main(VSOut IN) : SV_Target0 {
  // Glad I read that PBR book!
  return float4(IN.colour, 1.0);
}
