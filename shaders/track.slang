static const uint VERTS_PER_BOX = 24;
static const uint RAILS_PER_STRIP = 2;
static const uint RAIL_VERTS_PER_STRIP = RAILS_PER_STRIP * VERTS_PER_BOX;
static const float METERS_PER_DEGREE_LATITUDE = 111320.0;
static const float3 RAIL_COLOUR = float3(0.46, 0.45, 0.42);
static const float3 SLEEPER_COLOUR = float3(0.34, 0.31, 0.27);

struct Vertex {
  float3 position;
  float3 normal;
  float2 uv;
  float3 baseColour;
};

struct LngLat {
  float lng;
  float lat;
};

struct TrackPath {
  LngLat *points;
  uint pointCount;
  uint segmentsPerCurve;
  uint sleeperCount;
  float lateralOffsetMeters;
};

struct Registers {
  float4x4 ndcFromWorld;
  TrackPath *paths;
  float3 sunToWorld;
  float sunIntensity;
  float trackGaugeMeters;
  float railWidthMeters;
  float railHeightMeters;
  float sleeperLengthMeters;
  float sleeperWidthMeters;
  float sleeperHeightMeters;
  float sleeperSpacingMeters;
  uint trackIndex;
};

struct VSOut {
  float4 positionInClip : SV_Position;
  [[vk::location(0)]]
  float3 normal;
  [[vk::location(1)]]
  float3 positionInWorld;
  [[vk::location(2)]]
  float2 uv : TEXCOORD0;
  [[vk::location(3)]]
  float3 baseColour : COLOR0;
};

[[vk::push_constant]]
ConstantBuffer<Registers, ScalarDataLayout> registers;

[shader("vertex")]
VSOut vs_main(uint vertexId: SV_VertexID) {
  TrackPath path = registers.paths[registers.trackIndex];
  Vertex vertex = generate_track_vertex(path, vertexId);

  VSOut OUT;
  OUT.positionInClip = mul(registers.ndcFromWorld, float4(vertex.position, 1.0));
  OUT.normal = vertex.normal;
  OUT.positionInWorld = vertex.position;
  OUT.uv = vertex.uv;
  OUT.baseColour = vertex.baseColour;

  return OUT;
}

[shader("fragment")]
float4 fs_main(VSOut in) : SV_Target0 {
  float3 normal = normalize(in.normal);
  float3 lightDirection = -registers.sunToWorld;
  float diffuse = sillyLambert(normal, lightDirection);
  float ambient = 0.12;
  float3 colour = in.baseColour * (ambient + diffuse * registers.sunIntensity);

  return float4(colour, 1.0);
}

Vertex generate_track_vertex(TrackPath path, uint vertexId) {
  uint stripCount = (path.pointCount - 1) * path.segmentsPerCurve;
  uint railVertexCount = stripCount * RAIL_VERTS_PER_STRIP;

  if (vertexId < railVertexCount) {
    uint stripIndex = vertexId / RAIL_VERTS_PER_STRIP;
    uint vertexInStrip = vertexId % RAIL_VERTS_PER_STRIP;
    uint railIndex = vertexInStrip / VERTS_PER_BOX;
    uint vertexInBox = vertexInStrip % VERTS_PER_BOX;

    float3 start, end, direction, sideDirection;
    sample_track_strip(path, stripIndex, start, end, direction, sideDirection);

    float railSign = railIndex == 0 ? -1.0 : 1.0;
    float railCenterOffset =
        railSign * ((registers.trackGaugeMeters * 0.5) +
                    (registers.railWidthMeters * 0.5));
    float3 railOffset = sideDirection * railCenterOffset;

    return make_segment_box_vertex(
        start + railOffset, end + railOffset,
        sideDirection * (registers.railWidthMeters * 0.5),
        registers.sleeperHeightMeters,
        registers.sleeperHeightMeters + registers.railHeightMeters,
        RAIL_COLOUR, float(stripIndex), vertexInBox);
  }

  uint sleeperVertexId = vertexId - railVertexCount;
  uint sleeperIndex = sleeperVertexId / VERTS_PER_BOX;
  uint vertexInSleeper = sleeperVertexId % VERTS_PER_BOX;
  uint sleeperDenominator = max(path.sleeperCount, 1);
  uint stripIndex =
      min((sleeperIndex * stripCount) / sleeperDenominator, stripCount - 1);

  float3 start, end, direction, sideDirection;
  sample_track_strip(path, stripIndex, start, end, direction, sideDirection);

  float3 center = (start + end) * 0.5;
  float3 sleeperStart = center - direction * (registers.sleeperWidthMeters * 0.5);
  float3 sleeperEnd = center + direction * (registers.sleeperWidthMeters * 0.5);

  return make_segment_box_vertex(
      sleeperStart, sleeperEnd, sideDirection * (registers.sleeperLengthMeters * 0.5),
      0.0, registers.sleeperHeightMeters, SLEEPER_COLOUR,
      float(sleeperIndex) * registers.sleeperSpacingMeters, vertexInSleeper);
}

void sample_track_strip(TrackPath path, uint stripIndex, out float3 start,
                        out float3 end, out float3 direction,
                        out float3 sideDirection) {
  uint curveIndex = stripIndex / path.segmentsPerCurve;
  uint stripInCurve = stripIndex % path.segmentsPerCurve;

  float startT = float(stripInCurve) / float(path.segmentsPerCurve);
  float endT = float(stripInCurve + 1) / float(path.segmentsPerCurve);

  LngLat origin = path.points[0];
  float3 p0 = project_lnglat(load_point(path, int(curveIndex) - 1), origin);
  float3 p1 = project_lnglat(load_point(path, int(curveIndex)), origin);
  float3 p2 = project_lnglat(load_point(path, int(curveIndex) + 1), origin);
  float3 p3 = project_lnglat(load_point(path, int(curveIndex) + 2), origin);

  start = catmull_rom(p0, p1, p2, p3, startT);
  end = catmull_rom(p0, p1, p2, p3, endT);

  direction = normalize_or_default(end - start, float3(1.0, 0.0, 0.0));
  sideDirection = float3(-direction.z, 0.0, direction.x);
  float3 lateralOffset = sideDirection * path.lateralOffsetMeters;
  start += lateralOffset;
  end += lateralOffset;
}

Vertex make_segment_box_vertex(float3 startCenter, float3 endCenter,
                               float3 halfSide, float bottomY, float topY,
                               float3 baseColour, float startDistance,
                               uint vertexInBox) {
  float3 up = float3(0.0, 1.0, 0.0);
  float3 startTopLeft = startCenter - halfSide + up * topY;
  float3 startTopRight = startCenter + halfSide + up * topY;
  float3 endTopLeft = endCenter - halfSide + up * topY;
  float3 endTopRight = endCenter + halfSide + up * topY;

  float3 startBottomLeft = startCenter - halfSide + up * bottomY;
  float3 startBottomRight = startCenter + halfSide + up * bottomY;
  float3 endBottomLeft = endCenter - halfSide + up * bottomY;
  float3 endBottomRight = endCenter + halfSide + up * bottomY;

  float endDistance = startDistance + length(endCenter - startCenter);
  uint quadIndex = vertexInBox / 6;
  uint vertexInQuad = vertexInBox % 6;

  if (quadIndex == 0) {
    return make_quad_vertex(startTopLeft, startTopRight, endTopRight, endTopLeft,
                            up, baseColour, startDistance, endDistance,
                            vertexInQuad);
  } else if (quadIndex == 1) {
    return make_quad_vertex(startBottomRight, startBottomLeft, endBottomLeft,
                            endBottomRight, -up, baseColour, startDistance,
                            endDistance, vertexInQuad);
  } else if (quadIndex == 2) {
    return make_quad_vertex(startBottomLeft, startTopLeft, endTopLeft,
                            endBottomLeft, -normalize(halfSide), baseColour,
                            startDistance, endDistance, vertexInQuad);
  } else {
    return make_quad_vertex(startTopRight, startBottomRight, endBottomRight,
                            endTopRight, normalize(halfSide), baseColour,
                            startDistance, endDistance, vertexInQuad);
  }
}

LngLat load_point(TrackPath path, int index) {
  int lastIndex = int(path.pointCount) - 1;
  int clampedIndex = clamp(index, 0, lastIndex);
  return path.points[uint(clampedIndex)];
}

float3 project_lnglat(LngLat point, LngLat origin) {
  float originLatRadians = radians(origin.lat);
  float metersPerDegreeLongitude =
      METERS_PER_DEGREE_LATITUDE * cos(originLatRadians);
  float eastMeters = (point.lng - origin.lng) * metersPerDegreeLongitude;
  float northMeters = (point.lat - origin.lat) * METERS_PER_DEGREE_LATITUDE;

  return float3(eastMeters, 0.0, -northMeters);
}

float3 catmull_rom(float3 p0, float3 p1, float3 p2, float3 p3, float t) {
  float t2 = t * t;
  float t3 = t2 * t;

  return 0.5 *
         ((2.0 * p1) + (-p0 + p2) * t +
          (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 +
          (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3);
}

Vertex make_quad_vertex(float3 a, float3 b, float3 c, float3 d, float3 normal,
                        float3 baseColour, float startDistance,
                        float endDistance, uint vertexInQuad) {
  Vertex vertex;
  vertex.normal = normalize_or_default(normal, float3(0.0, 1.0, 0.0));
  vertex.baseColour = baseColour;

  if (vertexInQuad == 0) {
    vertex.position = a;
    vertex.uv = float2(0.0, startDistance);
  } else if (vertexInQuad == 1) {
    vertex.position = b;
    vertex.uv = float2(1.0, startDistance);
  } else if (vertexInQuad == 2) {
    vertex.position = c;
    vertex.uv = float2(1.0, endDistance);
  } else if (vertexInQuad == 3) {
    vertex.position = a;
    vertex.uv = float2(0.0, startDistance);
  } else if (vertexInQuad == 4) {
    vertex.position = c;
    vertex.uv = float2(1.0, endDistance);
  } else {
    vertex.position = d;
    vertex.uv = float2(0.0, endDistance);
  }

  return vertex;
}

float3 normalize_or_default(float3 value, float3 defaultValue) {
  float magnitude = length(value);
  return magnitude > 0.000001 ? value / magnitude : defaultValue;
}

public float sillyLambert(float3 normal, float3 lightDirection) {
  float lambert = dot(normal, lightDirection);
  float x = 0.5 + 0.5 * lambert;
  return x * x;
}
