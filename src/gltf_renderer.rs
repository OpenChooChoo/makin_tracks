use crate::graphics::{RenderState, RenderStateFamily};
use bytemuck::{Pod, Zeroable};
use glam;
use lazy_vulkan::{Image, Pipeline, PipelineOptions, Renderer, SubRenderer, ash::vk};

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct GLTFRegisters {
    ndc_from_local: glam::Mat4,
    sun_to_world: glam::Vec3,
    vertex_buffer: vk::DeviceAddress,
    position_in_world: glam::Vec3,
    first_texture_id: u32,
}

unsafe impl Pod for GLTFRegisters {}
unsafe impl Zeroable for GLTFRegisters {}

pub struct GLTFRenderer {
    pipeline: Pipeline,
    wood_image: Image,
}

impl GLTFRenderer {
    pub fn new(renderer: &mut Renderer<RenderStateFamily>) -> GLTFRenderer {
        let pipeline = renderer.create_pipeline_with_options::<GLTFRegisters>(
            &std::fs::read("src/track_editor/shaders/gltf.vert.spv").unwrap(),
            &std::fs::read("src/track_editor/shaders/gltf.frag.spv").unwrap(),
            PipelineOptions {
                cull_mode: vk::CullModeFlags::BACK,
                ..Default::default()
            },
        );

        let wood_image = renderer.create_sampled_image_from_png(
            "Wood Texture",
            "assets/wood_textures/Poliigon_WoodVeneerOak_7760_BaseColor.png",
            vk::Format::R8G8B8A8_SRGB,
        );

        GLTFRenderer {
            pipeline,
            wood_image,
        }
    }

    fn draw_asset(
        &self,
        state: &RenderState<'_>,
        context: &lazy_vulkan::Context,
        transform: glam::Affine3A,
    ) {
        let shared = state.shared_graphics_resources.borrow();
        let vertex_buffer = &shared.gltf_vertex_buffer;
        let index_buffer = &shared.gltf_index_buffer;
        let sun_to_world = [0., -1., 0.].into();

        let registers = GLTFRegisters {
            ndc_from_local: state.camera.get_clip_from_world(),
            sun_to_world,
            vertex_buffer: vertex_buffer.device_address,
            position_in_world: transform.translation.into(),
            first_texture_id: self.wood_image.id,
        };

        let device = &context.device;
        let command_buffer = context.draw_command_buffer;

        unsafe {
            self.pipeline.update_registers(&registers);
            device.cmd_bind_index_buffer(
                command_buffer,
                index_buffer.handle,
                0,
                vk::IndexType::UINT32,
            );
            device.cmd_draw_indexed(command_buffer, index_buffer.len() as u32, 1, 0, 0, 0);
        }
    }
}

impl<'a> SubRenderer<'a> for GLTFRenderer {
    type State = RenderState<'a>;

    fn label(&self) -> &'static str {
        "glTF Renderer"
    }

    fn draw_opaque(&mut self, state: &Self::State, context: &lazy_vulkan::Context) {
        self.begin_rendering(context, &self.pipeline);
        self.draw_asset(state, context, Default::default());
    }
}
