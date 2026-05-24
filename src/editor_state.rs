use serde::{Deserialize, Serialize};

use crate::{camera::Camera, graphics::RenderSettings};

const SETTINGS_PATH: &str = "editor_settings.json";

#[derive(Debug)]
pub struct EditorState {
    pub viewport_texture: yakui::TextureId,
    pub window_extent: yakui::Vec2,
    pub viewport_extent: yakui::Vec2,
    pub track_common_spec: TrackCommonSpec,
    pub camera: Camera,
    pub tracks: Vec<TrackSpec>,
    pub sun_azimuth_degrees: f32,
    pub sun_elevation_degrees: f32,
    pub render_settings: RenderSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackCommonSpec {
    pub track_width: f32,
    pub track_height: f32,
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
            groove_depth: 6.0,
            groove_center_x: 12.0,
            track_edge_rounding: 4.0,
            groove_top_overlap: 8.0,
            groove_edge_rounding: 1.5,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TrackSpec {
    Straight(StraightTrackSpec),
    Curved(CurvedTrackSpec),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StraightTrackSpec {
    pub track_length: f32,
}

impl Default for StraightTrackSpec {
    fn default() -> Self {
        Self {
            track_length: 200.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Default, Serialize, Deserialize)]
struct PersistedEditorState {
    #[serde(default)]
    track_common_spec: TrackCommonSpec,
    #[serde(default)]
    sun_azimuth_degrees: f32,
    #[serde(default)]
    sun_elevation_degrees: f32,
    #[serde(default)]
    render_settings: RenderSettings,
    #[serde(default)]
    tracks: Vec<TrackSpec>,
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
            tracks: Vec::new(),
        }
    }
}

impl EditorState {
    pub fn load() -> Self {
        let mut editor_state = Self::default();

        match std::fs::read_to_string(SETTINGS_PATH) {
            Ok(contents) => match serde_json::from_str::<PersistedEditorState>(&contents) {
                Ok(saved) => {
                    editor_state.track_common_spec = saved.track_common_spec;
                    editor_state.sun_azimuth_degrees = saved.sun_azimuth_degrees;
                    editor_state.sun_elevation_degrees = saved.sun_elevation_degrees;
                    editor_state.render_settings = saved.render_settings;
                    editor_state.tracks = saved.tracks;
                }
                Err(error) => {
                    log::warn!("Failed to parse {SETTINGS_PATH}: {error}");
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                log::warn!("Failed to read {SETTINGS_PATH}: {error}");
            }
        }

        editor_state
    }

    pub fn save(&self) -> std::io::Result<()> {
        let persisted = PersistedEditorState {
            track_common_spec: self.track_common_spec.clone(),
            sun_azimuth_degrees: self.sun_azimuth_degrees,
            sun_elevation_degrees: self.sun_elevation_degrees,
            render_settings: self.render_settings.clone(),
            tracks: self.tracks.clone(),
        };

        let contents = serde_json::to_string_pretty(&persisted).map_err(std::io::Error::other)?;
        std::fs::write(SETTINGS_PATH, contents)
    }
}
