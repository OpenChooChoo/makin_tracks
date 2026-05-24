use crate::graphics::{RenderState, RenderStateFamily};
use glam;
use lazy_vulkan::{
    Allocator, BufferAllocation, LayerInfo, Pipeline, PipelineOptions, Renderer, SubRenderer,
    ash::vk,
};

pub struct DebugLineRenderer {
    pub pipeline: Pipeline,
    pub line_buffer: BufferAllocation<LineVertex>,
}

impl DebugLineRenderer {
    pub fn new(renderer: &mut Renderer<RenderStateFamily>) -> Self {
        let pipeline = renderer.create_pipeline_with_options::<LineRegisters>(
            &std::fs::read("shaders/line.vert.spv").unwrap(),
            &std::fs::read("shaders/line.frag.spv").unwrap(),
            PipelineOptions {
                cull_mode: vk::CullModeFlags::BACK,
                polygon_mode: vk::PolygonMode::LINE,
                colour_format: Some(renderer.get_drawable_format()),
                ..Default::default()
            },
        );

        let allocator = &mut renderer.allocator;
        let line_buffer = allocator.allocate_buffer(100_000, vk::BufferUsageFlags::STORAGE_BUFFER);

        Self {
            pipeline,
            line_buffer,
        }
    }
}

impl<'a> SubRenderer<'a> for DebugLineRenderer {
    type State = RenderState;

    fn label(&self) -> &'static str {
        "Debug Line Renderer"
    }

    fn stage_transfers(
        &mut self,
        state: &Self::State,
        allocator: &mut Allocator,
        _: &mut lazy_vulkan::ImageManager,
    ) {
        self.line_buffer.clear();

        for line in &state.debug_lines {
            match line {
                DebugLine::World(line) => {
                    self.line_buffer.append_one(
                        &LineVertex {
                            position: line.start.extend(1.),
                            colour: line.colour,
                            coordinate_space: CoordinateSpace::World,
                            _padding: glam::Vec3::ZERO,
                        },
                        allocator,
                    );

                    self.line_buffer.append_one(
                        &LineVertex {
                            position: line.end.extend(1.),
                            colour: line.colour,
                            coordinate_space: CoordinateSpace::World,
                            _padding: glam::Vec3::ZERO,
                        },
                        allocator,
                    );
                }
                DebugLine::Screen(line) => {
                    self.line_buffer.append_one(
                        &LineVertex {
                            position: line.start.extend(0.).extend(1.),
                            colour: line.colour,
                            coordinate_space: CoordinateSpace::Screen,
                            _padding: glam::Vec3::ZERO,
                        },
                        allocator,
                    );

                    self.line_buffer.append_one(
                        &LineVertex {
                            position: line.end.extend(0.).extend(1.),
                            colour: line.colour,
                            coordinate_space: CoordinateSpace::Screen,
                            _padding: glam::Vec3::ZERO,
                        },
                        allocator,
                    );
                }
            }
        }
    }

    fn draw_layer(
        &mut self,
        state: &Self::State,
        context: &lazy_vulkan::Context,
        layer_info: LayerInfo,
    ) {
        let device = &context.device;
        let command_buffer = context.draw_command_buffer;

        unsafe {
            let colour_attachment = layer_info.colour_attachment.unwrap();
            let render_area = colour_attachment.extent;
            context.cmd_begin_rendering(
                command_buffer,
                &vk::RenderingInfo::default()
                    .render_area(render_area.into())
                    .layer_count(1)
                    .color_attachments(&[vk::RenderingAttachmentInfo::default()
                        .image_view(colour_attachment.view)
                        .image_layout(vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL)
                        .load_op(vk::AttachmentLoadOp::LOAD)
                        .store_op(vk::AttachmentStoreOp::STORE)]),
            );

            // Set the dynamic state
            device.cmd_set_scissor(command_buffer, 0, &[render_area.into()]);
            device.cmd_set_viewport(
                command_buffer,
                0,
                &[vk::Viewport::default()
                    .width(render_area.width as _)
                    .height(render_area.height as _)
                    .max_depth(1.)],
            );

            self.begin_rendering(context, &self.pipeline);

            let screen_width = render_area.width as f32;
            let screen_height = render_area.height as f32;

            self.pipeline.update_registers(&LineRegisters {
                line_buffer: self.line_buffer.device_address,
                ndc_from_world: state.camera.ndc_from_world(),
                screen_width,
                screen_height,
            });

            device.cmd_draw(command_buffer, self.line_buffer.len() as _, 1, 0, 0);

            context.cmd_end_rendering(command_buffer);
        };
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct LineRegisters {
    pub ndc_from_world: glam::Mat4,
    pub line_buffer: vk::DeviceAddress,
    pub screen_width: f32,
    pub screen_height: f32,
}

unsafe impl bytemuck::Pod for LineRegisters {}
unsafe impl bytemuck::Zeroable for LineRegisters {}

#[derive(Debug, Clone, Copy)]
pub enum DebugLine {
    World(WorldSpaceDebugLine),
    Screen(ScreenSpaceDebugLine),
}

impl DebugLine {
    pub fn new_world(start: glam::Vec3, end: glam::Vec3, colour: glam::Vec4) -> Self {
        Self::World(WorldSpaceDebugLine { start, end, colour })
    }

    pub fn new_screen(start: glam::Vec2, end: glam::Vec2, colour: glam::Vec4) -> Self {
        Self::Screen(ScreenSpaceDebugLine { start, end, colour })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WorldSpaceDebugLine {
    pub start: glam::Vec3,
    pub end: glam::Vec3,
    pub colour: glam::Vec4,
}

#[derive(Debug, Clone, Copy)]
pub struct ScreenSpaceDebugLine {
    pub start: glam::Vec2,
    pub end: glam::Vec2,
    pub colour: glam::Vec4,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct LineVertex {
    pub position: glam::Vec4,
    pub colour: glam::Vec4,
    pub coordinate_space: CoordinateSpace,
    pub _padding: glam::Vec3,
}

unsafe impl bytemuck::Pod for LineVertex {}
unsafe impl bytemuck::Zeroable for LineVertex {}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub enum CoordinateSpace {
    World,
    Screen,
}
