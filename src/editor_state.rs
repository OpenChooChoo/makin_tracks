use crate::{camera::Camera, graphics::RenderSettings};

#[derive(Debug)]
pub struct EditorState {
    pub viewport_texture: yakui::TextureId,
    pub window_extent: yakui::Vec2,
    pub viewport_extent: yakui::Vec2,
    pub track_common_spec: TrackCommonSpec,
    pub camera: Camera,
    pub sun_azimuth_degrees: f32,
    pub sun_elevation_degrees: f32,
    pub render_settings: RenderSettings,
}

#[derive(Debug)]
pub struct TrackCommonSpec {
    pub track_width: f32,
    pub track_height: f32,
    pub groove_width: f32,
    pub groove_depth: f32,
    pub groove_center_x: f32,
    pub track_edge_rounding: f32,
    pub groove_top_overlap: f32,
    pub groove_edge_rounding: f32,
}

impl Default for TrackCommonSpec {
    fn default() -> Self {
        Self {
            track_width: 50.0,
            track_height: 20.0,
            groove_width: 6.0,
            groove_depth: 6.0,
            groove_center_x: 12.0,
            track_edge_rounding: 4.0,
            groove_top_overlap: 8.0,
            groove_edge_rounding: 1.5,
        }
    }
}

#[derive(Debug, Clone)]
pub struct StraightTrackSpec {
    pub track_length: f32,
}
impl StraightTrackSpec {
    pub fn from_params(
        params: &std::collections::BTreeMap<String, serde_json::Value>,
    ) -> StraightTrackSpec {
        Self {
            track_length: params
                .get("track_length")
                .cloned()
                .unwrap_or_else(|| serde_json::Value::Null)
                .as_f64()
                .unwrap_or_default() as f32,
        }
    }
}

impl Default for StraightTrackSpec {
    fn default() -> Self {
        Self {
            track_length: 200.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CurvedTrackSpec {
    pub track_length: f32,
    pub curve_degrees: f32,
    pub collider_spacing: f32,
}

impl Default for CurvedTrackSpec {
    fn default() -> Self {
        Self {
            track_length: 10.0,
            curve_degrees: 45.0,
            collider_spacing: 1.0,
        }
    }
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            window_extent: yakui::Vec2::ZERO,
            viewport_texture: yakui::TextureId::User(0),
            viewport_extent: yakui::Vec2::ZERO,
            track_common_spec: Default::default(),
            camera: Camera::new(),
            sun_azimuth_degrees: 0.,   // TODO
            sun_elevation_degrees: 0., // TODO
            render_settings: Default::default(),
        }
    }
}
