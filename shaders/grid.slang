public struct GridParams {
  public float4x4 clipFromWorld;
  public float3 cameraWorldPosition;
};

struct VSOutput {
  float4 positionClip : SV_Position;
  float3 positionWorld : TEXCOORD0;
};

// -----------------------------------------------------------------------------
// Constants
// -----------------------------------------------------------------------------

static const float GRID_HALF_EXTENT_METERS = 100.0;

// Straight alpha colours.
static const float4 BACKGROUND_COLOR = float4(0.0, 0.0, 0.0, 0.0);

static const float4 MINOR_LINE_COLOR = float4(0.55, 0.55, 0.60, 0.30);
static const float4 MAJOR_LINE_COLOR = float4(0.75, 0.75, 0.80, 0.55);

static const float4 X_AXIS_COLOR = float4(0.95, 0.25, 0.25, 0.90); // z == 0
static const float4 Z_AXIS_COLOR = float4(0.25, 0.55, 0.95, 0.90); // x == 0

static const float MINOR_LINE_WIDTH_FRACTION = 0.020;
static const float MAJOR_LINE_WIDTH_FRACTION = 0.008;

// Fixed screen-space thickness for the axis lines.
static const float AXIS_LINE_WIDTH_PIXELS = 2.0;

// -----------------------------------------------------------------------------
// Entry points
// -----------------------------------------------------------------------------

[shader("vertex")]
VSOutput vertexMain(uint vertexID: SV_VertexID, uniform GridParams gridParams) {
  VSOutput output;

  float2 corner = getQuadCorner(vertexID);
  float3 localPosition = float3(corner.x, 0.0, corner.y);
  float3 worldPosition = getWorldFromLocal(localPosition, gridParams);

  output.positionWorld = worldPosition;
  output.positionClip =
      mul(gridParams.clipFromWorld, float4(worldPosition, 1.0));

  return output;
}

[shader("fragment")]
float4 fragmentMain(VSOutput input, uniform GridParams gridParams) : SV_Target {
  float baseCellSize;
  float decadeFade;

  getGridDecadeBlend(gridParams, baseCellSize, decadeFade);

  float fineCellSize = baseCellSize * 0.1;
  float middleCellSize = baseCellSize;
  float coarseCellSize = baseCellSize * 10.0;

  float2 worldXZ = input.positionWorld.xz;

  // Fine grid fades out as we rise.
  float fineMinor = gridLayerMeters(worldXZ, fineCellSize,
                                    fineCellSize * MINOR_LINE_WIDTH_FRACTION) *
                    (1.0 - decadeFade);

  // Middle grid transitions from major to minor.
  float middleLineWidth =
      lerp(middleCellSize * MAJOR_LINE_WIDTH_FRACTION,
           middleCellSize * MINOR_LINE_WIDTH_FRACTION, decadeFade);

  float4 middleColor = lerp(MAJOR_LINE_COLOR, MINOR_LINE_COLOR, decadeFade);

  float middleGrid = gridLayerMeters(worldXZ, middleCellSize, middleLineWidth);

  // Coarse major grid fades in as we rise.
  float coarseMajor =
      gridLayerMeters(worldXZ, coarseCellSize,
                      coarseCellSize * MAJOR_LINE_WIDTH_FRACTION) *
      decadeFade;

  // Axis lines keep a stable screen-space thickness.
  float xAxis = axisLinePixels(worldXZ.y, AXIS_LINE_WIDTH_PIXELS);
  float zAxis = axisLinePixels(worldXZ.x, AXIS_LINE_WIDTH_PIXELS);

  float4 color = BACKGROUND_COLOR;

  color = overStraightAlpha(color, MINOR_LINE_COLOR, fineMinor);
  color = overStraightAlpha(color, middleColor, middleGrid);
  color = overStraightAlpha(color, MAJOR_LINE_COLOR, coarseMajor);
  color = overStraightAlpha(color, X_AXIS_COLOR, xAxis);
  color = overStraightAlpha(color, Z_AXIS_COLOR, zAxis);

  return color;
}

// -----------------------------------------------------------------------------
// Helpers
// -----------------------------------------------------------------------------

float safeDiv(float a, float b) { return a / max(b, 1e-6); }

float2 safeDiv(float2 a, float2 b) { return a / max(b, float2(1e-6)); }

float2 derivativeLength(float2 uv) {
  float2 dx = ddx(uv);
  float2 dy = ddy(uv);

  return float2(length(float2(dx.x, dy.x)), length(float2(dx.y, dy.y)));
}

// Ben's repeating grid function.
// uv is in cell units.
// lineWidth is total line width as a fraction of cell size.
float pristineGrid(float2 uv, float2 lineWidth) {
  lineWidth = saturate(lineWidth);

  float2 uvDeriv = derivativeLength(uv);
  uvDeriv = max(uvDeriv, float2(1e-6));

  float2 invertLine = step(float2(0.5), lineWidth);
  float2 targetWidth = lerp(lineWidth, 1.0 - lineWidth, invertLine);

  float2 drawWidth = clamp(targetWidth, uvDeriv, float2(0.5));
  float2 lineAA = uvDeriv * 1.5;

  float2 gridUV = abs(frac(uv) * 2.0 - 1.0);
  gridUV = lerp(1.0 - gridUV, gridUV, invertLine);

  float2 grid2 = smoothstep(drawWidth + lineAA, drawWidth - lineAA, gridUV);

  // Phone-wire AA.
  grid2 *= saturate(safeDiv(targetWidth, drawWidth));

  // Fade toward average coverage once the cell becomes subpixel.
  float2 subPixelFade = saturate(uvDeriv * 2.0 - 1.0);
  grid2 = lerp(grid2, targetWidth, subPixelFade);

  grid2 = lerp(grid2, 1.0 - grid2, invertLine);

  return grid2.x * (1.0 - grid2.y) + grid2.y;
}

float gridLayerMeters(float2 worldXZ, float cellSizeMeters,
                      float lineWidthMeters) {
  cellSizeMeters = max(cellSizeMeters, 1e-6);

  float2 uv = worldXZ / cellSizeMeters;
  float2 lineWidth = float2(lineWidthMeters / cellSizeMeters);

  return pristineGrid(uv, lineWidth);
}

// Non-repeating axis line with fixed screen-space thickness.
float axisLinePixels(float coordMeters, float lineWidthPixels) {
  float deriv = length(float2(ddx(coordMeters), ddy(coordMeters)));
  deriv = max(deriv, 1e-6);

  float targetWidth = deriv * lineWidthPixels;
  float drawWidth = max(targetWidth, deriv);
  float lineAA = deriv * 1.5;

  float lineUV = abs(coordMeters * 2.0);
  float line = smoothstep(drawWidth + lineAA, drawWidth - lineAA, lineUV);

  line *= saturate(targetWidth / drawWidth);

  return line;
}

float4 overStraightAlpha(float4 under, float4 over, float mask) {
  float a = saturate(over.a * mask);

  float outA = a + under.a * (1.0 - a);

  float3 premul = over.rgb * a + under.rgb * under.a * (1.0 - a);

  float3 outRgb = premul / max(outA, 1e-6);

  return float4(outRgb, outA);
}

float3 getWorldFromLocal(float3 local, GridParams gridParams) {
  return float3(
      gridParams.cameraWorldPosition.x + local.x * GRID_HALF_EXTENT_METERS, 0.0,
      gridParams.cameraWorldPosition.z + local.z * GRID_HALF_EXTENT_METERS);
}

float2 getQuadCorner(uint vertexID) {
  switch (vertexID) {
  case 0:
    return float2(-1.0, -1.0);
  case 1:
    return float2(-1.0, 1.0);
  case 2:
    return float2(1.0, 1.0);
  case 3:
    return float2(-1.0, -1.0);
  case 4:
    return float2(1.0, 1.0);
  default:
    return float2(1.0, -1.0);
  }
}

// Returns the lower decade cell size and a blend factor toward the next decade.
void getGridDecadeBlend(GridParams gridParams, out float baseCellSize,
                        out float decadeFade) {
  float cameraHeight = gridParams.cameraWorldPosition.y;
  cameraHeight = max(cameraHeight, 0.01);

  float logHeight = log10(cameraHeight);
  float logFloor = floor(logHeight);

  baseCellSize = pow(10.0, logFloor);

  float t = frac(logHeight);

  // Quiet zone near boundaries so it doesn't feel like it's constantly
  // shifting.
  decadeFade = smoothstep(0.15, 0.85, t);
}
