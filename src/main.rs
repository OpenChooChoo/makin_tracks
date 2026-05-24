mod camera;
// mod debug_line_renderer;
mod build_shaders;
mod compositor_renderer;
mod descriptors;
mod editor_state;
mod frame_timer;
mod gltf_renderer;
mod graphics;
mod grid_renderer;
mod gui;
pub mod input;
mod yakui_renderer;
use std::time::Duration;
use winit::window::WindowAttributes;

use crate::{
    editor_state::EditorState, frame_timer::FrameTimer, graphics::Graphics, gui::SIDEBAR_WIDTH,
    input::Input,
};

#[cfg(not(target_os = "android"))]
fn main() {
    env_logger::builder()
        .filter_module(env!("CARGO_CRATE_NAME"), log::LevelFilter::Trace)
        .init();
    real_main();
}

#[cfg(target_os = "linux")]
fn real_main() {
    use winit::platform::x11::EventLoopBuilderExtX11;

    build_shaders::build_shaders();
    let event_loop = winit::event_loop::EventLoop::builder()
        .with_x11()
        .build()
        .unwrap();
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
    event_loop.run_app(&mut App::default()).unwrap();
}

#[cfg(target_os = "macos")]
fn real_main() {
    build_shaders::build_shaders();
    let event_loop = winit::event_loop::EventLoop::builder().build().unwrap();
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
    event_loop.run_app(&mut App::default()).unwrap();
}

struct AppState {
    graphics: Graphics,
    window: winit::window::Window,
    editor_state: EditorState,
    input_state: Input,
    frame_timer: FrameTimer,
}

impl AppState {
    fn new(window: winit::window::Window) -> Self {
        let graphics = Graphics::new(&window);
        let mut editor_state = EditorState::default();
        editor_state.viewport_texture = graphics
            .shared_graphics_resources
            .borrow()
            .editor_viewport_texture;

        Self {
            graphics,
            editor_state,
            window,
            input_state: Input::default(),
            frame_timer: FrameTimer::new(Duration::from_secs_f32(1.0 / 60.0)),
        }
    }
}

#[derive(Default)]
struct App {
    state: Option<AppState>,
}

impl winit::application::ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = event_loop
            .create_window(
                WindowAttributes::default()
                    .with_title("Track Editor")
                    .with_maximized(true),
            )
            .unwrap();

        self.state = Some(AppState::new(window))
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        use winit::event::WindowEvent;

        let Some(state) = self.state.as_mut() else {
            return;
        };

        // The logic here is a little weird.
        // First, resized events are special: everyone needs to hear about them.
        if let WindowEvent::Resized(new_size) = event {
            println!("RESIZED: {new_size:?}");

            // We have to tell yakui winit about the resize event
            state
                .graphics
                .yakui_winit
                .handle_window_event(&mut state.graphics.yakui, &event);

            let scale = state.window.scale_factor();

            state.editor_state.viewport_extent = yakui::Vec2::new(
                new_size.width as f32 / scale as f32 - (SIDEBAR_WIDTH * 2.0),
                new_size.height as f32 / scale as f32,
            );
            state.editor_state.window_extent = yakui::Vec2::new(
                new_size.width as f32 / scale as f32,
                new_size.height as f32 / scale as f32,
            );
            state.editor_state.camera.resize(new_size);

            state
                .graphics
                .resized(new_size, state.window.scale_factor() as f32);

            // Update viewport texture
            state.editor_state.viewport_texture = state
                .graphics
                .shared_graphics_resources
                .borrow()
                .editor_viewport_texture;
            return;
        };

        // Next, we see if yakui winit wants this event
        if state
            .graphics
            .yakui_winit
            .handle_window_event(&mut state.graphics.yakui, &event)
        {
            // Yakui has eaten the event! Nom nom nom.
            return;
        }

        // Nobody else wants the event, so we'll take it!
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let dt = state.frame_timer.begin_frame();

                state
                    .editor_state
                    .camera
                    .update_from_input(&state.input_state, dt);
                state.graphics.draw(&mut state.editor_state);

                if gui::get_dirty() {
                    persist_editor_state(&state.editor_state);
                }

                gui::set_clean();
                state.input_state.end_frame();
                state.frame_timer.end_frame();

                state.window.request_redraw();
            } // Anything else, kick it to the input system
            other => {
                state.input_state.handle_window_event(&other);
            }
        }
    }

    fn about_to_wait(&mut self, _: &winit::event_loop::ActiveEventLoop) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        state.window.request_redraw();
    }
}

fn persist_editor_state(editor_state: &EditorState) {
    Scene::from_shapes(
        &editor_state.shapes,
        editor_state.sun_azimuth_degrees,
        editor_state.sun_elevation_degrees,
    )
    .save()
    .unwrap();

    editor_state.render_settings.lighting_params.save();
}
