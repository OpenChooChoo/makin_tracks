#![allow(unused)]

use lazy_vulkan::{Context, vk};

pub struct Descriptors {
    #[allow(unused)]
    pub pool: vk::DescriptorPool,
    pub set: vk::DescriptorSet,
    pub layout: vk::DescriptorSetLayout,
}

impl Descriptors {
    pub const LINES_BINDING: u32 = 0;
    pub const SDF_UNIFORMS_BINDING: u32 = 1;
    pub const SHAPES_BINDING: u32 = 2;
    pub const TRACKS_BINDING: u32 = 3;
    pub const POSITIONS_BINDING: u32 = 4;

    pub fn new(context: &Context) -> Descriptors {
        let device = &context.device;

        let pool_sizes = [
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::STORAGE_BUFFER,
                descriptor_count: 1000,
            },
            vk::DescriptorPoolSize {
                ty: vk::DescriptorType::UNIFORM_BUFFER,
                descriptor_count: 1000,
            },
        ];

        let pool = unsafe {
            device.create_descriptor_pool(
                &vk::DescriptorPoolCreateInfo::default()
                    .max_sets(1)
                    .pool_sizes(&pool_sizes)
                    .flags(vk::DescriptorPoolCreateFlags::UPDATE_AFTER_BIND),
                None,
            )
        }
        .unwrap();

        let flags = [
            vk::DescriptorBindingFlags::PARTIALLY_BOUND
                | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND,
            vk::DescriptorBindingFlags::PARTIALLY_BOUND
                | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND,
            vk::DescriptorBindingFlags::PARTIALLY_BOUND
                | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND,
            vk::DescriptorBindingFlags::PARTIALLY_BOUND
                | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND,
            vk::DescriptorBindingFlags::PARTIALLY_BOUND
                | vk::DescriptorBindingFlags::UPDATE_AFTER_BIND,
        ];
        let mut binding_flags =
            vk::DescriptorSetLayoutBindingFlagsCreateInfo::default().binding_flags(&flags);

        let layout = unsafe {
            device.create_descriptor_set_layout(
                &vk::DescriptorSetLayoutCreateInfo::default()
                    .bindings(&[
                        // Lines
                        vk::DescriptorSetLayoutBinding {
                            binding: Self::LINES_BINDING,
                            descriptor_type: vk::DescriptorType::STORAGE_BUFFER,
                            stage_flags: vk::ShaderStageFlags::VERTEX,
                            descriptor_count: 1,
                            ..Default::default()
                        },
                        // SDF uniforms
                        vk::DescriptorSetLayoutBinding {
                            binding: Self::SDF_UNIFORMS_BINDING,
                            descriptor_type: vk::DescriptorType::UNIFORM_BUFFER,
                            stage_flags: vk::ShaderStageFlags::ALL_GRAPHICS,
                            descriptor_count: 1,
                            ..Default::default()
                        },
                        // Shapes
                        vk::DescriptorSetLayoutBinding {
                            binding: Self::SHAPES_BINDING,
                            descriptor_type: vk::DescriptorType::STORAGE_BUFFER,
                            stage_flags: vk::ShaderStageFlags::ALL_GRAPHICS,
                            descriptor_count: 1,
                            ..Default::default()
                        },
                        // Tracks
                        vk::DescriptorSetLayoutBinding {
                            binding: Self::TRACKS_BINDING,
                            descriptor_type: vk::DescriptorType::STORAGE_BUFFER,
                            stage_flags: vk::ShaderStageFlags::ALL_GRAPHICS,
                            descriptor_count: 1,
                            ..Default::default()
                        },
                        // Positions
                        vk::DescriptorSetLayoutBinding {
                            binding: Self::POSITIONS_BINDING,
                            descriptor_type: vk::DescriptorType::STORAGE_BUFFER,
                            stage_flags: vk::ShaderStageFlags::ALL_GRAPHICS,
                            descriptor_count: 1,
                            ..Default::default()
                        },
                    ])
                    .flags(vk::DescriptorSetLayoutCreateFlags::UPDATE_AFTER_BIND_POOL)
                    .push_next(&mut binding_flags),
                None,
            )
        }
        .unwrap();

        let set = unsafe {
            device
                .allocate_descriptor_sets(
                    &vk::DescriptorSetAllocateInfo::default()
                        .descriptor_pool(pool)
                        .set_layouts(std::slice::from_ref(&layout)),
                )
                .unwrap()[0]
        };

        Descriptors { pool, set, layout }
    }

    pub unsafe fn update_storage_buffer_descriptor_set(
        &self,
        binding: u32,
        handle: vk::Buffer,
        context: &Context,
    ) {
        unsafe {
            context.device.update_descriptor_sets(
                std::slice::from_ref(
                    &vk::WriteDescriptorSet::default()
                        .buffer_info(&[vk::DescriptorBufferInfo::default()
                            .buffer(handle)
                            .range(vk::WHOLE_SIZE)])
                        .descriptor_type(vk::DescriptorType::STORAGE_BUFFER)
                        .dst_binding(binding)
                        .dst_set(self.set),
                ),
                &[],
            )
        };
    }

    pub unsafe fn update_uniform_buffer_descriptor_set(
        &self,
        binding: u32,
        handle: vk::Buffer,
        context: &Context,
    ) {
        unsafe {
            context.device.update_descriptor_sets(
                std::slice::from_ref(
                    &vk::WriteDescriptorSet::default()
                        .buffer_info(&[vk::DescriptorBufferInfo::default()
                            .buffer(handle)
                            .range(vk::WHOLE_SIZE)])
                        .descriptor_type(vk::DescriptorType::UNIFORM_BUFFER)
                        .dst_binding(binding)
                        .dst_set(self.set),
                ),
                &[],
            )
        };
    }
}
