use crate::graphics::{RenderState, RenderStateFamily};
use lazy_vulkan::{Pipeline, PipelineOptions, SubRenderer};

pub struct CompositorRenderer {
    pipeline: Pipeline,
}

impl CompositorRenderer {
    pub fn new(renderer: &mut lazy_vulkan::Renderer<RenderStateFamily>) -> Self {
        let pipeline = renderer.create_pipeline_with_options::<CompositorParams>(
            &std::fs::read("src/track_editor/shaders/fullscreen.vert.spv").unwrap(),
            &std::fs::read("src/track_editor/shaders/compositor.frag.spv").unwrap(),
            PipelineOptions {
                depth_write: false,
                ..Default::default()
            },
        );

        Self { pipeline }
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct CompositorParams {
    pub image_id: u32,
}

unsafe impl bytemuck::Pod for CompositorParams {}
unsafe impl bytemuck::Zeroable for CompositorParams {}

impl<'a> SubRenderer<'a> for CompositorRenderer {
    type State = RenderState<'a>;

    fn label(&self) -> &'static str {
        "Compositor Renderer"
    }

    fn draw_opaque(&mut self, state: &Self::State, context: &lazy_vulkan::Context) {
        let command_buffer = context.draw_command_buffer;

        self.pipeline.update_registers(&CompositorParams {
            image_id: state.image_to_composite,
        });

        self.begin_rendering(context, &self.pipeline);
        unsafe { context.device.cmd_draw(command_buffer, 3, 1, 0, 0) };
    }
}
