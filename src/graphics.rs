use std::{cell::RefCell, rc::Rc};

use lazy_vulkan::{
    BufferAllocation, IntoExtent, LazyVulkan, RenderAttachmentInfo, RenderPass, RenderStage,
    Renderer, StateFamily, vk,
};
use yakui::Yakui;
use yakui_vulkan::{VulkanTexture, YakuiVulkan};
use yakui_winit::YakuiWinit;

use crate::{
    camera::Camera,
    compositor_renderer::CompositorRenderer,
    editor_state::{EditorState, TrackCommonSpec},
    gltf_renderer::GLTFRenderer,
    grid_renderer::GridRenderer,
    gui::{self, SIDEBAR_WIDTH},
    yakui_renderer::{YakuiRenderer, ctx},
};

const SHADOW_MAP_RESOLUTION: vk::Extent2D = vk::Extent2D {
    width: 1024,
    height: 1024,
};

pub struct SharedGraphicsResources {
    pub gltf_vertex_buffer: BufferAllocation<lazy_vulkan_gltf::Vertex>,
    pub gltf_index_buffer: BufferAllocation<u32>,
    pub editor_viewport_texture: yakui::TextureId,
}

impl SharedGraphicsResources {
    pub fn new(renderer: &mut Renderer<RenderStateFamily>) -> Self {
        let allocator = &mut renderer.allocator;
        let gltf_vertex_buffer =
            allocator.allocate_buffer(100_000, vk::BufferUsageFlags::STORAGE_BUFFER);
        let gltf_index_buffer = allocator.allocate_buffer(
            100_000,
            vk::BufferUsageFlags::STORAGE_BUFFER | vk::BufferUsageFlags::INDEX_BUFFER,
        );

        Self {
            gltf_vertex_buffer: gltf_vertex_buffer,
            gltf_index_buffer: gltf_index_buffer,
            editor_viewport_texture: yakui::TextureId::User(0),
        }
    }
}

pub struct Graphics {
    pub lazy_vulkan: LazyVulkan<RenderStateFamily>,
    pub yakui_winit: YakuiWinit,
    pub yakui: Yakui,
    pub yakui_vulkan: Rc<RefCell<YakuiVulkan>>,
    pub shared_graphics_resources: Rc<RefCell<SharedGraphicsResources>>,
}

impl Graphics {
    pub fn new(window: &winit::window::Window) -> Self {
        let mut lazy_vulkan = LazyVulkan::from_window(window);
        let yakui_winit = YakuiWinit::new(window);
        let window_extent = window.inner_size().into_extent();

        let colour_format = lazy_vulkan.renderer.get_drawable_format();

        // Create attachments
        // Shadow map
        lazy_vulkan.create_render_attachment(RenderAttachmentInfo {
            name: "Shadow Map".into(),
            extent: SHADOW_MAP_RESOLUTION,
            format: vk::Format::D32_SFLOAT,
            usage: vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        });

        // Editor viewport
        let scale_factor = window.scale_factor();
        println!("Scale factor {scale_factor:?}");
        let viewport_extent = vk::Extent2D {
            width: window_extent.width - (SIDEBAR_WIDTH * 2.0 * scale_factor as f32) as u32,
            height: window_extent.height,
        };

        lazy_vulkan.create_render_attachment(RenderAttachmentInfo {
            name: "Editor Viewport".into(),
            extent: viewport_extent,
            format: colour_format,
            usage: vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        });

        // Editor viewport depth buffer
        lazy_vulkan.create_render_attachment(RenderAttachmentInfo {
            name: "Editor Viewport Depth Buffer".into(),
            extent: viewport_extent,
            format: vk::Format::D32_SFLOAT,
            usage: vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        });

        // Editor window
        lazy_vulkan.create_render_attachment(RenderAttachmentInfo {
            name: "Editor Window".into(),
            extent: window_extent,
            format: colour_format,
            usage: vk::ImageUsageFlags::COLOR_ATTACHMENT | vk::ImageUsageFlags::SAMPLED,
        });

        // Yakui stuff
        let mut yakui = Yakui::new();
        let context = lazy_vulkan.context.clone();
        let yakui_vulkan_context = ctx(&context);
        let mut yakui_vulkan = YakuiVulkan::new(
            &yakui_vulkan_context,
            yakui_vulkan::Options {
                dynamic_rendering_format: Some(colour_format),
                render_pass: vk::RenderPass::null(),
                subpass: 0,
            },
        );
        yakui_vulkan.set_paint_limits(&yakui_vulkan_context, &mut yakui);
        yakui_vulkan.transfers_submitted();

        let editor_viewport_attachment = lazy_vulkan
            .renderer
            .render_attachments
            .get("Editor Viewport")
            .copied()
            .unwrap();

        let editor_viewport_texture = VulkanTexture::from_image(
            &yakui_vulkan_context,
            yakui_vulkan.descriptors(),
            editor_viewport_attachment.handle,
            vk::DeviceMemory::null(), // we do not want anyone else freeing this texture
            editor_viewport_attachment.view,
        );
        let editor_viewport_texture = yakui_vulkan.add_user_texture(editor_viewport_texture);

        let shared_graphics_resources = Rc::new(RefCell::new(SharedGraphicsResources::new(
            &mut lazy_vulkan.renderer,
        )));
        shared_graphics_resources
            .borrow_mut()
            .editor_viewport_texture = editor_viewport_texture;

        shared_graphics_resources
            .borrow_mut()
            .editor_viewport_texture = editor_viewport_texture;

        // Sub-renderers
        let gltf_renderer = GLTFRenderer::new(&mut lazy_vulkan.renderer);
        lazy_vulkan.add_sub_renderer(Box::new(gltf_renderer));

        // let track_renderer = SDFRenderer::new(&mut lazy_vulkan.renderer);
        // lazy_vulkan.add_sub_renderer(Box::new(track_renderer));

        let grid_renderer = GridRenderer::new(&mut lazy_vulkan.renderer);
        lazy_vulkan.add_sub_renderer(Box::new(grid_renderer));

        let compositor_renderer = CompositorRenderer::new(&mut lazy_vulkan.renderer);
        lazy_vulkan.add_sub_renderer(Box::new(compositor_renderer));

        let yakui_renderer = YakuiRenderer::new(context.clone());
        lazy_vulkan.add_sub_renderer(Box::new(yakui_renderer));

        Self {
            lazy_vulkan,
            yakui,
            yakui_winit,
            yakui_vulkan: Rc::new(RefCell::new(yakui_vulkan)),
            shared_graphics_resources,
        }
    }

    pub fn resized(&mut self, window_extent: winit::dpi::PhysicalSize<u32>, scale_factor: f32) {
        // Wait idle
        self.lazy_vulkan.resize(window_extent);

        let window_extent = vk::Extent2D {
            width: window_extent.width,
            height: window_extent.height,
        };

        // Editor viewport
        let viewport_extent = vk::Extent2D {
            width: window_extent.width - (SIDEBAR_WIDTH * 2.0 * scale_factor) as u32,
            height: window_extent.height,
        };

        self.lazy_vulkan
            .resize_render_attachment("Editor Viewport", viewport_extent);
        self.lazy_vulkan
            .resize_render_attachment("Editor Viewport Depth Buffer", viewport_extent);

        // Editor window
        self.lazy_vulkan
            .resize_render_attachment("Editor Window", window_extent);

        // Update in yakui
        let editor_viewport_attachment = self
            .lazy_vulkan
            .renderer
            .render_attachments
            .get("Editor Viewport")
            .copied()
            .unwrap();

        let yakui_vulkan_context = ctx(&self.lazy_vulkan.context);
        let mut yakui_vulkan = self.yakui_vulkan.borrow_mut();
        let editor_viewport_texture = VulkanTexture::from_image(
            &yakui_vulkan_context,
            yakui_vulkan.descriptors(),
            editor_viewport_attachment.handle,
            vk::DeviceMemory::null(), // we do not want anyone else freeing this texture
            editor_viewport_attachment.view,
        );
        let editor_viewport_texture = yakui_vulkan.add_user_texture(editor_viewport_texture);

        let mut shared_graphics_resources = self.shared_graphics_resources.borrow_mut();
        shared_graphics_resources.editor_viewport_texture = editor_viewport_texture;
    }

    pub fn draw(&mut self, editor_state: &mut EditorState) {
        self.yakui.start();
        gui::do_gui(editor_state);

        self.yakui.finish();
        self.yakui.paint();

        let editor_window_texture_id = self
            .lazy_vulkan
            .renderer
            .render_attachments
            .get("Editor Window")
            .unwrap()
            .id;

        let render_state = &RenderState {
            yak: &mut self.yakui,
            yakui_vulkan: self.yakui_vulkan.clone(),
            image_to_composite: editor_window_texture_id,
            shared_graphics_resources: self.shared_graphics_resources.clone(),
            viewport_extent: vk::Extent2D {
                width: editor_state.viewport_extent.x as u32,
                height: editor_state.viewport_extent.y as u32,
            }, // TODO: scale,
            track_common_spec: &editor_state.track_common_spec,
            camera: &editor_state.camera,
            sun_to_world: sun_direction_from_angles(
                editor_state.sun_azimuth_degrees.to_radians(),
                editor_state.sun_elevation_degrees.to_radians(),
            ),
            render_settings: &editor_state.render_settings,
        };

        self.lazy_vulkan.draw_render_plan(
            render_state,
            lazy_vulkan::RenderPlan {
                target_to_composite: "Editor Window".into(),
                compositor_subrenderer: "Compositor Renderer".into(),
                passes: vec![
                    // Editor viewport
                    RenderPass {
                        name: "Render SDFs to Viewport".into(),
                        subrenderer: "SDF Renderer".into(),
                        stage: RenderStage::Opaque,
                        colour_attachment: Some("Editor Viewport".into()),
                        depth_attachment: Some("Editor Viewport Depth Buffer".into()),
                        sample_attachments: vec![],
                    },
                    // Editor gridlines
                    RenderPass {
                        name: "Render grid to Viewport".into(),
                        subrenderer: "Grid Renderer".into(),
                        stage: RenderStage::Opaque,
                        colour_attachment: Some("Editor Viewport".into()),
                        depth_attachment: Some("Editor Viewport Depth Buffer".into()),
                        sample_attachments: vec![],
                    },
                    // Editor UI
                    RenderPass {
                        name: "Render Editor UI".into(),
                        subrenderer: "Yakui Renderer".into(),
                        stage: RenderStage::Layer,
                        colour_attachment: Some("Editor Window".into()),
                        depth_attachment: None,
                        sample_attachments: vec!["Editor Viewport".into()],
                    },
                ],
            },
        );

        self.yakui_vulkan.borrow_mut().transfers_submitted();
    }
}

pub struct RenderStateFamily;

impl StateFamily for RenderStateFamily {
    type For<'s> = RenderState<'s>;
}

pub struct RenderState<'a> {
    pub yak: &'a mut Yakui,
    pub yakui_vulkan: Rc<RefCell<YakuiVulkan>>,
    pub image_to_composite: u32,
    pub shared_graphics_resources: Rc<RefCell<SharedGraphicsResources>>,
    pub viewport_extent: vk::Extent2D,
    pub track_common_spec: &'a TrackCommonSpec,
    pub camera: &'a Camera,
    pub sun_to_world: glam::Vec3,
    pub render_settings: &'a RenderSettings,
}

pub fn sun_direction_from_angles(azimuth_radians: f32, elevation_radians: f32) -> glam::Vec3 {
    let horizontal = elevation_radians.cos();

    glam::Vec3::new(
        horizontal * azimuth_radians.sin(),
        elevation_radians.sin(),
        horizontal * azimuth_radians.cos(),
    )
    .normalize()
}

#[derive(Debug)]
pub struct RenderSettings {
    pub render_grid: bool,
    pub debug_mode: u32,
    pub lighting_params: LightingParams,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            render_grid: false,
            debug_mode: 0,
            lighting_params: Default::default(),
        }
    }
}

#[derive(Debug, Default, Copy, Clone)]
pub struct LightingParams {
    pub sun_intensity: f32,
}
