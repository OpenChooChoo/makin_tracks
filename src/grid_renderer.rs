use crate::graphics::{RenderState, RenderStateFamily};
use bytemuck::{Pod, Zeroable};
use glam;
use lazy_vulkan::{Pipeline, PipelineOptions, Renderer, SubRenderer, ash::vk};

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GridRegisters {
    pub clip_from_world: glam::Mat4,
    pub camera_world_position: glam::Vec3,
}

unsafe impl Pod for GridRegisters {}
unsafe impl Zeroable for GridRegisters {}

pub struct GridRenderer {
    pipeline: Pipeline,
}

impl GridRenderer {
    pub fn new(renderer: &mut Renderer<RenderStateFamily>) -> GridRenderer {
        let pipeline = renderer.create_pipeline_with_options::<GridRegisters>(
            &std::fs::read("src/track_editor/shaders/grid.vert.spv").unwrap(),
            &std::fs::read("src/track_editor/shaders/grid.frag.spv").unwrap(),
            PipelineOptions {
                cull_mode: vk::CullModeFlags::NONE,
                depth_write: false,
                blend_mode: lazy_vulkan::BlendMode::Alpha,
                ..Default::default()
            },
        );

        GridRenderer { pipeline }
    }
}

impl<'a> SubRenderer<'a> for GridRenderer {
    type State = RenderState<'a>;

    fn label(&self) -> &'static str {
        "Grid Renderer"
    }

    fn draw_opaque(&mut self, state: &Self::State, context: &lazy_vulkan::Context) {
        if !state.render_settings.render_grid {
            return;
        }

        let camera = &state.camera;
        let registers = GridRegisters {
            clip_from_world: camera.get_clip_from_world(),
            camera_world_position: camera.position(),
        };
        let device = &context.device;
        let command_buffer = context.draw_command_buffer;

        unsafe {
            self.begin_rendering(context, &self.pipeline);
            self.pipeline.update_registers(&registers);
            device.cmd_draw(command_buffer, 6, 1, 0, 0);
        }
    }
}
