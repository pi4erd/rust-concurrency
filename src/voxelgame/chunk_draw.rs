//! This module does chunk drawing in an efficient manner.

use std::{collections::HashMap, marker::PhantomData};

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::voxelgame::{generator::chunk::ChunkCoord, mesh::{ChunkVertex, MeshInfo, Vertex3d}};

struct DynamicBuffer<T: Pod> {
    buffer: wgpu::Buffer,
    count: usize,
    capacity: usize,
    _pd: PhantomData<T>,
}

impl<T: Pod> DynamicBuffer<T> {
    const DEFAULT_INITIAL_CAPACITY: usize = 50_000;
    pub fn new(device: &wgpu::Device, usage: wgpu::BufferUsages) -> Self {
        Self::with_capacity(device, usage, Self::DEFAULT_INITIAL_CAPACITY)
    }

    pub fn with_capacity(device: &wgpu::Device, usage: wgpu::BufferUsages, capacity: usize) -> Self {
        assert!(usage.contains(wgpu::BufferUsages::COPY_DST), "DynamicBuffer must have COPY_DST usage flag");
        
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (capacity * size_of::<T>()) as u64,
            usage,
            mapped_at_creation: false,
        });

        Self {
            buffer,
            count: 0,
            capacity,
            _pd: PhantomData {},
        }
    }

    pub fn add_data(&mut self, queue: &wgpu::Queue, data: &[T]) {
        if self.count + data.len() > self.capacity {
            self.grow_buffer(self.count + data.len());
        }

        queue.write_buffer(
            &self.buffer,
            (self.count * size_of::<T>()) as u64,
            bytemuck::cast_slice(data),
        );
        
        self.count += data.len();
    }

    fn grow_buffer(&mut self, target: usize) {
        todo!("grow buffer")
    }

    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }
    
    pub fn count(&self) -> usize {
        self.count
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Clears the buffer but doesn't deallocate or rewrite any content
    pub fn clear(&mut self) {
        self.count = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Zeroable, Pod)]
pub struct Model {
    chunk_coord: ChunkCoord,
    _pad: i32,
}

pub struct ModelPool {
    vertex_pool: DynamicBuffer<ChunkVertex>,
    index_pool: DynamicBuffer<u32>,
    models_buffer: DynamicBuffer<Model>,
    indirect_buffer: DynamicBuffer<wgpu_types::DrawIndexedIndirectArgs>,
    model_indices: HashMap<ChunkCoord, usize>,
    model_count: usize,
    bind_group: wgpu::BindGroup,
}

impl ModelPool {
    const MAX_VERTICES_IN_POOL: usize = 25_000_000;
    const MAX_INDICES_IN_POOL: usize = 50_000_000;
    const MAX_MODELS: usize = 20_000;
    
    pub fn new(device: &wgpu::Device, models_layout: &wgpu::BindGroupLayout) -> Self {
        let vertex_pool = DynamicBuffer::with_capacity(
            device,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX,
            Self::MAX_VERTICES_IN_POOL,
        );
        
        let index_pool = DynamicBuffer::with_capacity(
            device,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::INDEX,
            Self::MAX_INDICES_IN_POOL,
        );
        
        let models_buffer = DynamicBuffer::with_capacity(
            device,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::STORAGE,
            Self::MAX_MODELS,
        );

        let indirect_buffer = DynamicBuffer::with_capacity(
            device,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::INDIRECT,
            Self::MAX_MODELS,
        );

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bind_group"),
            layout: models_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: models_buffer.buffer().as_entire_binding(),
                }
            ],
        });

        Self {
            models_buffer,
            indirect_buffer,
            vertex_pool,
            index_pool,
            model_indices: HashMap::new(),
            model_count: 0,
            bind_group,
        }
    }

    pub fn clear(&mut self) {
        self.models_buffer.clear();
        self.vertex_pool.clear();
        self.index_pool.clear();
        self.indirect_buffer.clear();
        self.model_indices.clear();
        self.model_count = 0;
    }

    pub fn vertex_fill_ratio(&self) -> f32 {
        self.vertex_pool.count() as f32 / self.vertex_pool.capacity() as f32
    }
    
    pub fn index_fill_ratio(&self) -> f32 {
        self.index_pool.count() as f32 / self.index_pool.capacity() as f32
    }

    pub fn count(&self) -> usize {
        self.model_count
    }

    pub fn add_chunk_mesh_data(&mut self, queue: &wgpu::Queue, chunk_coord: ChunkCoord, mesh: MeshInfo<ChunkVertex>) -> usize {
        let first_index = self.index_pool.count() as u32;
        let index_count = mesh.indices.len() as u32;
        let base_vertex = self.vertex_pool.count() as i32;
        
        self.vertex_pool.add_data(queue, &mesh.vertices);
        self.index_pool.add_data(queue, &mesh.indices);
        self.models_buffer.add_data(queue, &[Model { chunk_coord, _pad: 0, }]);

        let indirect_args = wgpu_types::DrawIndexedIndirectArgs {
            first_index,
            index_count,
            base_vertex,
            first_instance: 0,
            instance_count: 1,
        };
        
        self.indirect_buffer.add_data(queue, &[indirect_args]);

        return self.allocate_chunk_index(chunk_coord);
    }

    fn allocate_chunk_index(&mut self, chunk_coord: ChunkCoord) -> usize {
        if let Some(&idx) = self.model_indices.get(&chunk_coord) {
            idx
        } else {
            self.model_indices.insert(chunk_coord, self.model_count);
            self.model_count += 1;
            self.model_count - 1
        }
    }

    pub fn draw_all(&self, render_pass: &mut wgpu::RenderPass) {
        render_pass.set_vertex_buffer(0, self.vertex_pool.buffer().slice(..));
        render_pass.set_index_buffer(self.index_pool.buffer().slice(..), wgpu::IndexFormat::Uint32);
        render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.multi_draw_indexed_indirect(
            self.indirect_buffer.buffer(),
            0,
            self.indirect_buffer.count() as u32,
        );
    }
}
