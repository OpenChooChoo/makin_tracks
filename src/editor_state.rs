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
    #[serde(default = "default_track_gauge")]
    pub track_gauge: f32,
    #[serde(default = "default_rail_width")]
    pub rail_width: f32,
    #[serde(default = "default_rail_height")]
    pub rail_height: f32,
    #[serde(default = "default_sleeper_length")]
    pub sleeper_length: f32,
    #[serde(default = "default_sleeper_width")]
    pub sleeper_width: f32,
    #[serde(default = "default_sleeper_height")]
    pub sleeper_height: f32,
    #[serde(default = "default_sleeper_spacing")]
    pub sleeper_spacing: f32,
}

impl Default for TrackCommonSpec {
    fn default() -> Self {
        Self {
            track_gauge: default_track_gauge(),
            rail_width: default_rail_width(),
            rail_height: default_rail_height(),
            sleeper_length: default_sleeper_length(),
            sleeper_width: default_sleeper_width(),
            sleeper_height: default_sleeper_height(),
            sleeper_spacing: default_sleeper_spacing(),
        }
    }
}

fn default_track_gauge() -> f32 {
    1435.0
}

fn default_rail_width() -> f32 {
    70.0
}

fn default_rail_height() -> f32 {
    170.0
}

fn default_sleeper_length() -> f32 {
    2600.0
}

fn default_sleeper_width() -> f32 {
    250.0
}

fn default_sleeper_height() -> f32 {
    150.0
}

fn default_sleeper_spacing() -> f32 {
    650.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackSpec {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub control_points: Vec<LngLat>,
    #[serde(default = "default_segments_per_curve")]
    pub segments_per_curve: u32,
    #[serde(default)]
    pub lateral_offset_meters: f32,
}

impl Default for TrackSpec {
    fn default() -> Self {
        metro_tunnel_track("Metro Tunnel", 0.0)
    }
}

#[derive(Debug, Default, Copy, Clone, Serialize, Deserialize)]
pub struct LngLat {
    pub lng: f32,
    pub lat: f32,
}

pub fn metro_tunnel_track(name: impl Into<String>, lateral_offset_meters: f32) -> TrackSpec {
    TrackSpec {
        name: name.into(),
        segments_per_curve: 24,
        lateral_offset_meters,
        control_points: vec![
            LngLat {
                lng: 144.9409,
                lat: -37.8032,
            },
            LngLat {
                lng: 144.9517,
                lat: -37.7987,
            },
            LngLat {
                lng: 144.9583,
                lat: -37.7985,
            },
            LngLat {
                lng: 144.9634,
                lat: -37.8075,
            },
            LngLat {
                lng: 144.9671,
                lat: -37.8149,
            },
            LngLat {
                lng: 144.9701,
                lat: -37.8227,
            },
            LngLat {
                lng: 144.9707,
                lat: -37.8306,
            },
        ],
    }
}

fn default_tracks() -> Vec<TrackSpec> {
    vec![
        metro_tunnel_track("Metro Tunnel Up", -1.75),
        metro_tunnel_track("Metro Tunnel Down", 1.75),
    ]
}

fn default_tracks_if_needed(tracks: Vec<TrackSpec>) -> Vec<TrackSpec> {
    if tracks.len() < 2 {
        default_tracks()
    } else {
        tracks
    }
}

fn default_segments_per_curve() -> u32 {
    24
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
    #[serde(default = "default_tracks")]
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
            tracks: default_tracks(),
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
                    editor_state.tracks = default_tracks_if_needed(saved.tracks);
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
