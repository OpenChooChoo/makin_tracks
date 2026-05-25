use crate::{
    editor_state::{LngLat, TrackCommonSpec, TrackSpec},
    graphics::{RenderState, RenderStateFamily},
};
use bytemuck::{Pod, Zeroable};
use lazy_vulkan::{
    ash::vk, Allocator, BufferAllocation, Pipeline, PipelineOptions, Renderer, SubRenderer,
};

const MAX_TRACKS: usize = 32;
const MAX_CONTROL_POINTS: usize = 4096;
const VERTICES_PER_BOX: u32 = 24;
const RAIL_VERTICES_PER_STRIP: u32 = VERTICES_PER_BOX * 2;
const MAX_SEGMENTS_PER_CURVE: u32 = 128;
const METERS_PER_DEGREE_LATITUDE: f32 = 111_320.0;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct TrackRegisters {
    ndc_from_world: glam::Mat4,
    path_buffer: vk::DeviceAddress,
    sun_to_world: glam::Vec3,
    sun_intensity: f32,
    track_gauge_meters: f32,
    rail_width_meters: f32,
    rail_height_meters: f32,
    sleeper_length_meters: f32,
    sleeper_width_meters: f32,
    sleeper_height_meters: f32,
    sleeper_spacing_meters: f32,
    track_index: u32,
}

unsafe impl Pod for TrackRegisters {}
unsafe impl Zeroable for TrackRegisters {}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
struct TrackPathGpu {
    points: vk::DeviceAddress,
    point_count: u32,
    segments_per_curve: u32,
    sleeper_count: u32,
    lateral_offset_meters: f32,
}

unsafe impl Pod for TrackPathGpu {}
unsafe impl Zeroable for TrackPathGpu {}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
struct LngLatGpu {
    lng: f32,
    lat: f32,
}

unsafe impl Pod for LngLatGpu {}
unsafe impl Zeroable for LngLatGpu {}

#[derive(Debug, Copy, Clone)]
struct TrackDraw {
    track_index: u32,
    vertex_count: u32,
}

pub struct TrackRenderer {
    pipeline: Pipeline,
    path_buffer: BufferAllocation<TrackPathGpu>,
    point_buffer: BufferAllocation<LngLatGpu>,
    draws: Vec<TrackDraw>,
}

impl TrackRenderer {
    pub fn new(renderer: &mut Renderer<RenderStateFamily>) -> Self {
        let pipeline = renderer.create_pipeline_with_options::<TrackRegisters>(
            &std::fs::read("shaders/track.vert.spv").unwrap(),
            &std::fs::read("shaders/track.frag.spv").unwrap(),
            PipelineOptions {
                cull_mode: vk::CullModeFlags::NONE,
                ..Default::default()
            },
        );

        let path_buffer = renderer
            .allocator
            .allocate_buffer(MAX_TRACKS, vk::BufferUsageFlags::STORAGE_BUFFER);
        let point_buffer = renderer
            .allocator
            .allocate_buffer(MAX_CONTROL_POINTS, vk::BufferUsageFlags::STORAGE_BUFFER);

        Self {
            pipeline,
            path_buffer,
            point_buffer,
            draws: Vec::new(),
        }
    }
}

impl<'a> SubRenderer<'a> for TrackRenderer {
    type State = RenderState<'a>;

    fn label(&self) -> &'static str {
        "Track Renderer"
    }

    fn stage_transfers(
        &mut self,
        state: &Self::State,
        allocator: &mut Allocator,
        _: &mut lazy_vulkan::ImageManager,
    ) {
        self.path_buffer.clear();
        self.point_buffer.clear();
        self.draws.clear();

        for track in state.tracks {
            append_track_path(
                track,
                state.track_common_spec,
                &mut self.path_buffer,
                &mut self.point_buffer,
                &mut self.draws,
                allocator,
            );
        }
    }

    fn draw_opaque(&mut self, state: &Self::State, context: &lazy_vulkan::Context) {
        if self.draws.is_empty() {
            return;
        }

        let device = &context.device;
        let command_buffer = context.draw_command_buffer;

        unsafe {
            self.begin_rendering(context, &self.pipeline);

            for draw in &self.draws {
                let registers = TrackRegisters {
                    ndc_from_world: state.camera.get_clip_from_world(),
                    path_buffer: self.path_buffer.device_address,
                    sun_to_world: state.sun_to_world,
                    sun_intensity: state.render_settings.lighting_params.sun_intensity,
                    track_gauge_meters: state.track_common_spec.track_gauge * 0.001,
                    rail_width_meters: state.track_common_spec.rail_width * 0.001,
                    rail_height_meters: state.track_common_spec.rail_height * 0.001,
                    sleeper_length_meters: state.track_common_spec.sleeper_length * 0.001,
                    sleeper_width_meters: state.track_common_spec.sleeper_width * 0.001,
                    sleeper_height_meters: state.track_common_spec.sleeper_height * 0.001,
                    sleeper_spacing_meters: state.track_common_spec.sleeper_spacing * 0.001,
                    track_index: draw.track_index,
                };

                self.pipeline.update_registers(&registers);
                device.cmd_draw(command_buffer, draw.vertex_count, 1, 0, 0);
            }
        }
    }
}

fn append_track_path(
    track: &TrackSpec,
    track_common_spec: &TrackCommonSpec,
    path_buffer: &mut BufferAllocation<TrackPathGpu>,
    point_buffer: &mut BufferAllocation<LngLatGpu>,
    draws: &mut Vec<TrackDraw>,
    allocator: &mut Allocator,
) {
    if track.control_points.len() < 2 || path_buffer.len() >= MAX_TRACKS {
        return;
    }

    let point_count = track
        .control_points
        .len()
        .min(MAX_CONTROL_POINTS.saturating_sub(point_buffer.len()));
    if point_count < 2 {
        return;
    }

    let track_index = path_buffer.len() as u32;
    let points_address = point_buffer.tip_address();
    let points = track.control_points[..point_count]
        .iter()
        .copied()
        .map(LngLatGpu::from)
        .collect::<Vec<_>>();

    point_buffer.append(&points, allocator);

    let segments_per_curve = track.segments_per_curve.clamp(1, MAX_SEGMENTS_PER_CURVE);
    let sleeper_spacing_meters = (track_common_spec.sleeper_spacing * 0.001).max(0.001);
    let sleeper_count = (track_length_meters(&track.control_points[..point_count])
        / sleeper_spacing_meters)
        .ceil()
        .max(1.0) as u32;
    let path = TrackPathGpu {
        points: points_address,
        point_count: point_count as u32,
        segments_per_curve,
        sleeper_count,
        lateral_offset_meters: track.lateral_offset_meters,
    };
    path_buffer.append_one(&path, allocator);

    let strip_count = (point_count as u32 - 1) * segments_per_curve;
    draws.push(TrackDraw {
        track_index,
        vertex_count: strip_count * RAIL_VERTICES_PER_STRIP + sleeper_count * VERTICES_PER_BOX,
    });
}

fn track_length_meters(points: &[LngLat]) -> f32 {
    let Some(origin) = points.first().copied() else {
        return 0.0;
    };

    points
        .windows(2)
        .map(|window| {
            let start = project_lnglat_meters(window[0], origin);
            let end = project_lnglat_meters(window[1], origin);
            start.distance(end)
        })
        .sum()
}

fn project_lnglat_meters(point: LngLat, origin: LngLat) -> glam::Vec2 {
    let origin_lat = origin.lat.to_radians();
    let meters_per_degree_longitude = METERS_PER_DEGREE_LATITUDE * origin_lat.cos();
    let east_meters = (point.lng - origin.lng) * meters_per_degree_longitude;
    let north_meters = (point.lat - origin.lat) * METERS_PER_DEGREE_LATITUDE;
    glam::vec2(east_meters, north_meters)
}

impl From<LngLat> for LngLatGpu {
    fn from(value: LngLat) -> Self {
        Self {
            lng: value.lng,
            lat: value.lat,
        }
    }
}
