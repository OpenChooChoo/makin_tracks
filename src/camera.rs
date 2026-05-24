use dolly::prelude::*;
use glam::{FloatExt, Mat4, Quat, Vec3};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use crate::input::Input;

const ZOOM_SPEED: f32 = 0.18;
const MIN_ZOOM: f32 = 0.05;
const DEFAULT_ZOOM: f32 = 0.50;
const DEGREES_PER_PIXEL: f32 = 0.15;
const MAX_ZOOM: f32 = 10.0;
const ZOOM_HALF_LIFE: f32 = 0.16;

#[derive(Debug)]
pub struct Camera {
    screen_extent: winit::dpi::PhysicalSize<u32>,

    rig: CameraRig,

    target: Vec3,
    yaw_degrees: f32,
    pitch_degrees: f32,

    radius: f32,
    target_radius: f32,

    fov_y_radians: f32,
    z_near: f32,

    world_from_view: Mat4,
    view_from_world: Mat4,
    clip_from_view: Mat4,
    clip_from_world: Mat4,
}

impl Camera {
    pub fn new() -> Self {
        let target = Vec3::ZERO;
        let yaw_degrees = 45.0;
        let pitch_degrees = -35.0;
        let radius = DEFAULT_ZOOM;
        let target_radius = DEFAULT_ZOOM;

        let rig = CameraRig::builder()
            .with(Position::new(target))
            .with(Smooth::new_position(1.5))
            .with(
                YawPitch::new()
                    .yaw_degrees(yaw_degrees)
                    .pitch_degrees(pitch_degrees),
            )
            .with(Smooth::new_rotation(1.5))
            .with(Arm::new(Vec3::Z * radius))
            .build();

        Self {
            screen_extent: Default::default(),
            rig,
            target,
            yaw_degrees,
            pitch_degrees,
            target_radius,
            radius,

            fov_y_radians: 60.0_f32.to_radians(),
            z_near: 0.001,

            world_from_view: Mat4::IDENTITY,
            view_from_world: Mat4::IDENTITY,
            clip_from_view: Mat4::IDENTITY,
            clip_from_world: Mat4::IDENTITY,
        }
    }

    pub fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        self.screen_extent = new_size;
        self.rebuild_projection();
    }

    pub fn update_from_input(&mut self, input: &Input, dt: f32) {
        if input.key_down(KeyCode::Escape) {
            self.focus_on(Vec3::ZERO);
        }

        let mouse_delta = input.mouse_delta();

        // RMB drag: orbit.
        if input.mouse_down(MouseButton::Right) && !input.shift_down() {
            self.yaw_degrees -= mouse_delta.x * DEGREES_PER_PIXEL;
            self.pitch_degrees -= mouse_delta.y * DEGREES_PER_PIXEL;
            self.pitch_degrees = self.pitch_degrees.clamp(-89.0, 89.0);
        }

        // MMB drag, or Shift+RMB drag: pan.
        if input.mouse_down(MouseButton::Middle)
            || (input.mouse_down(MouseButton::Right) && input.shift_down())
        {
            let world_per_pixel = self.world_units_per_pixel_at_target();

            let right = self.world_from_view.x_axis.truncate().normalize();
            let up = self.world_from_view.y_axis.truncate().normalize();

            self.target += (-right * mouse_delta.x + up * mouse_delta.y) * world_per_pixel;
        }

        // Wheel: zoom updates target
        if input.scroll_lines() != 0.0 {
            self.target_radius *= (-input.scroll_lines() * ZOOM_SPEED).exp();
            self.target_radius = self.target_radius.clamp(MIN_ZOOM, MAX_ZOOM);
        }

        // But the ACTUAL radius chases it smoothly.
        let current_log = self.radius.ln();
        let target_log = self.target_radius.ln();

        let smoothed_log = smooth_chase(current_log, target_log, dt, ZOOM_HALF_LIFE);

        self.radius = smoothed_log.exp();

        self.sync_rig();
        self.update_matrices(dt);
    }

    pub fn focus_on(&mut self, on: Vec3) {
        self.target = on;

        self.sync_rig();
    }

    pub fn get_clip_from_world(&self) -> Mat4 {
        self.clip_from_world
    }

    fn sync_rig(&mut self) {
        self.rig.driver_mut::<Position>().position = self.target.into();

        {
            let yaw_pitch = self.rig.driver_mut::<YawPitch>();
            yaw_pitch.yaw_degrees = self.yaw_degrees;
            yaw_pitch.pitch_degrees = self.pitch_degrees;
        }

        self.rig.driver_mut::<Arm>().offset = (Vec3::Z * self.radius).into();
    }

    fn update_matrices(&mut self, dt: f32) {
        let transform = self.rig.update(dt);

        let (position, rotation): (Vec3, Quat) = transform.into_position_rotation();

        self.world_from_view = Mat4::from_rotation_translation(rotation, position);
        self.view_from_world = self.world_from_view.inverse();
        self.clip_from_world = self.clip_from_view * self.view_from_world;
    }

    fn rebuild_projection(&mut self) {
        let aspect = self.screen_extent.width as f32 / self.screen_extent.height as f32;

        let mut clip_from_view =
            Mat4::perspective_infinite_reverse_rh(self.fov_y_radians, aspect, self.z_near);

        // WULKAN
        clip_from_view.y_axis.y *= -1.0;

        self.clip_from_view = clip_from_view;
    }

    fn world_units_per_pixel_at_target(&self) -> f32 {
        let screen_height = self.screen_extent.height as f32;
        let visible_height_at_target = 2.0 * self.radius * (self.fov_y_radians * 0.5).tan();

        visible_height_at_target / screen_height
    }

    pub fn position(&self) -> Vec3 {
        self.rig.final_transform.position.into()
    }
}

fn smooth_chase(current: f32, target: f32, dt: f32, half_life: f32) -> f32 {
    let t = 1.0 - 2.0_f32.powf(-dt / half_life);
    current.lerp(target, t)
}
