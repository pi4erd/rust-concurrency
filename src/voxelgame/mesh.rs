use std::ops::{AddAssign, BitOr, Range};

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

pub trait Vertex: Pod + Zeroable {
    fn attribs() -> &'static [wgpu::VertexAttribute];
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: Self::attribs(),
        }
    }
}

pub trait Instance: Pod + Zeroable {
    fn attribs() -> &'static [wgpu::VertexAttribute];
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Self>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: Self::attribs(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ChunkVertexFlags(pub u8);

impl ChunkVertexFlags {
    pub const LEFT: ChunkVertexFlags = ChunkVertexFlags(0);
    pub const RIGHT: ChunkVertexFlags = ChunkVertexFlags(1);
    pub const TOP: ChunkVertexFlags = ChunkVertexFlags(2);
    pub const BOTTOM: ChunkVertexFlags = ChunkVertexFlags(3);
    pub const FRONT: ChunkVertexFlags = ChunkVertexFlags(4);
    pub const BACK: ChunkVertexFlags = ChunkVertexFlags(5);

    pub const VX_BOTTOMLEFT: ChunkVertexFlags = ChunkVertexFlags(0b00 << 3);
    pub const VX_BOTTOMRIGHT: ChunkVertexFlags = ChunkVertexFlags(0b01 << 3);
    pub const VX_TOPRIGHT: ChunkVertexFlags = ChunkVertexFlags(0b10 << 3);
    pub const VX_TOPLEFT: ChunkVertexFlags = ChunkVertexFlags(0b11 << 3);

    pub fn value(&self) -> u8 {
        self.0
    }
}

impl BitOr for ChunkVertexFlags {
    type Output = ChunkVertexFlags;

    fn bitor(self, rhs: Self) -> Self::Output {
        ChunkVertexFlags(self.0 | rhs.0)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ChunkVertex {
    pub texture_id: u32,
    pub block_position: [u8; 3],
    // Packed vertex flags.
    // 00000000
    //      ^^^ Face: Left, Right, Top, Bottom, Front, Back, INVALID, INVALID
    // ___^^    Vertex corner: Bottom Left, Bottom Right, Top Right, Top Left
    pub flags: ChunkVertexFlags,
}

impl ChunkVertex {
    const ATTRIBS: &'static [wgpu::VertexAttribute] = &wgpu::vertex_attr_array![
        0 => Uint32,
        1 => Uint8x4,
    ];
}

impl Vertex for ChunkVertex {
    fn attribs() -> &'static [wgpu::VertexAttribute] {
        Self::ATTRIBS
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex3d {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

impl Vertex3d {
    const ATTRIBS: &'static [wgpu::VertexAttribute] = &wgpu::vertex_attr_array![
        0 => Float32x3,
        1 => Float32x3,
        2 => Float32x2
    ];
}

impl Vertex for Vertex3d {
    fn attribs() -> &'static [wgpu::VertexAttribute] {
        Self::ATTRIBS
    }
}

pub struct MeshInfo<T> {
    pub vertices: Vec<T>,
    pub indices: Vec<u32>,
}

impl<T> MeshInfo<T> {
    pub fn merge(&mut self, mut rhs: Self) {
        rhs.indices
            .iter_mut()
            .for_each(|i| *i += self.vertices.len() as u32);
        self.indices.append(&mut rhs.indices);
        self.vertices.append(&mut rhs.vertices);
    }
}

impl<T> AddAssign for MeshInfo<T> {
    fn add_assign(&mut self, rhs: Self) {
        self.merge(rhs);
    }
}

pub struct Mesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub element_count: usize,
}

impl Mesh {
    pub fn create(device: &wgpu::Device, vertices: &[impl Vertex], indices: &[u32]) -> Self {
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        log::debug!(
            "Created model with {} vertices and {} triangles.",
            vertices.len(),
            indices.len()
        );

        Self {
            vertex_buffer,
            index_buffer,
            element_count: indices.len(),
        }
    }

    pub fn from_info<T: Vertex>(device: &wgpu::Device, info: MeshInfo<T>) -> Self {
        Self::create(device, &info.vertices, &info.indices)
    }

    pub fn draw_instanced(
        &self,
        render_pass: &mut wgpu::RenderPass,
        instance_buffer: &wgpu::Buffer,
        instances: Range<u32>,
    ) {
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_vertex_buffer(1, instance_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);

        render_pass.draw_indexed(0..self.element_count as u32, 0, instances);
    }

    fn draw(&self, render_pass: &mut wgpu::RenderPass) {
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);

        render_pass.draw_indexed(0..self.element_count as u32, 0, 0..1);
    }
}
