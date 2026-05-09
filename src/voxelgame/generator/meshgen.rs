use crate::voxelgame::{
    generator::{chunk::Chunk, WorldAccessor},
    mesh::{ChunkVertex, ChunkVertexFlags, MeshInfo, Vertex3d},
};

use super::{
    chunk::{BlockOffsetCoord, WorldCoord, CHUNK_SIZE},
    voxel::{Blocks, Voxel},
};

#[derive(Clone, Copy, Debug)]
enum FaceOrientation {
    Left,
    Right,
    Top,
    Bottom,
    Front,
    Back,
}

impl FaceOrientation {
    fn to_texture_id(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
            Self::Top => 2,
            Self::Bottom => 3,
            Self::Back => 4,
            Self::Front => 5,
        }
    }
}

fn face(
    texture_id: usize,
    offset: (usize, usize, usize),
    orientation: FaceOrientation,
) -> ([ChunkVertex; 4], [u32; 6]) {
    let texture_id = texture_id as u32;
    match orientation {
        FaceOrientation::Back => (
            [
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::BACK | ChunkVertexFlags::VX_BOTTOMLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::BACK | ChunkVertexFlags::VX_BOTTOMRIGHT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8 + 1, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::BACK | ChunkVertexFlags::VX_TOPRIGHT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8 + 1, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::BACK | ChunkVertexFlags::VX_TOPLEFT,
                },
            ],
            [0, 1, 2, 0, 2, 3],
        ),
        FaceOrientation::Front => (
            [
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8, offset.2 as u8],
                    flags: ChunkVertexFlags::FRONT | ChunkVertexFlags::VX_BOTTOMRIGHT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8, offset.2 as u8],
                    flags: ChunkVertexFlags::FRONT | ChunkVertexFlags::VX_BOTTOMLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8 + 1, offset.2 as u8],
                    flags: ChunkVertexFlags::FRONT | ChunkVertexFlags::VX_TOPLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8 + 1, offset.2 as u8],
                    flags: ChunkVertexFlags::FRONT | ChunkVertexFlags::VX_TOPRIGHT,
                },
            ],
            [0, 2, 1, 0, 3, 2],
        ),
        FaceOrientation::Left => (
            [
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::LEFT | ChunkVertexFlags::VX_BOTTOMRIGHT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8, offset.2 as u8],
                    flags: ChunkVertexFlags::LEFT | ChunkVertexFlags::VX_BOTTOMLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8 + 1, offset.2 as u8],
                    flags: ChunkVertexFlags::LEFT | ChunkVertexFlags::VX_TOPLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8 + 1, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::LEFT | ChunkVertexFlags::VX_TOPRIGHT,
                },
            ],
            [0, 2, 1, 0, 3, 2],
        ),
        FaceOrientation::Right => (
            [
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8, offset.2 as u8],
                    flags: ChunkVertexFlags::RIGHT | ChunkVertexFlags::VX_BOTTOMRIGHT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::RIGHT | ChunkVertexFlags::VX_BOTTOMLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8 + 1, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::RIGHT | ChunkVertexFlags::VX_TOPLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8 + 1, offset.2 as u8],
                    flags: ChunkVertexFlags::RIGHT | ChunkVertexFlags::VX_TOPRIGHT,
                },
            ],
            [0, 2, 1, 0, 3, 2],
        ),
        FaceOrientation::Bottom => (
            [
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8, offset.2 as u8],
                    flags: ChunkVertexFlags::BOTTOM | ChunkVertexFlags::VX_BOTTOMRIGHT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8, offset.2 as u8],
                    flags: ChunkVertexFlags::BOTTOM | ChunkVertexFlags::VX_BOTTOMLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::BOTTOM | ChunkVertexFlags::VX_TOPLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::BOTTOM | ChunkVertexFlags::VX_TOPRIGHT,
                },
            ],
            [0, 1, 2, 0, 2, 3],
        ),
        FaceOrientation::Top => (
            [
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8 + 1, offset.2 as u8],
                    flags: ChunkVertexFlags::TOP | ChunkVertexFlags::VX_BOTTOMRIGHT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8 + 1, offset.2 as u8],
                    flags: ChunkVertexFlags::TOP | ChunkVertexFlags::VX_BOTTOMLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8 + 1, offset.1 as u8 + 1, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::TOP | ChunkVertexFlags::VX_TOPLEFT,
                },
                ChunkVertex {
                    texture_id,
                    block_position: [offset.0 as u8, offset.1 as u8 + 1, offset.2 as u8 + 1],
                    flags: ChunkVertexFlags::TOP | ChunkVertexFlags::VX_TOPRIGHT,
                },
            ],
            [0, 2, 1, 0, 3, 2],
        ),
    }
}

#[inline]
fn get_voxel_wrapper(
    chunk: &Chunk,
    coord: BlockOffsetCoord,
    accessor: &WorldAccessor,
) -> Option<Voxel> {
    if coord.x < 0
        || coord.x >= CHUNK_SIZE as i32
        || coord.y < 0
        || coord.y >= CHUNK_SIZE as i32
        || coord.z < 0
        || coord.z >= CHUNK_SIZE as i32
    {
        accessor.get_voxel(WorldCoord::from_chunk_and_local(chunk.coord, coord))
    } else {
        chunk.get_voxel(coord.into())
    }
}

#[derive(Clone, Copy, Debug)]
pub enum LodLevel {
    _0,
    _1,
    _2,
    _3,
}

impl LodLevel {
    pub fn to_step_size(self) -> usize {
        match self {
            Self::_0 => 1,
            Self::_1 => 2,
            Self::_2 => 4,
            Self::_3 => 8,
        }
    }
}

pub fn generate_mesh_lod(
    chunk: Box<Chunk>,
    world_accessor: WorldAccessor,
    lod_level: LodLevel,
) -> Option<MeshInfo<ChunkVertex>> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    let step = lod_level.to_step_size();
    let scale = step;

    assert_eq!(
        CHUNK_SIZE % step,
        0,
        "Chunk size of {} doesn't support LOD level {:?}",
        CHUNK_SIZE,
        lod_level
    );

    for x in (0..CHUNK_SIZE as i32).step_by(step) {
        for y in (0..CHUNK_SIZE as i32).step_by(step) {
            for z in (0..CHUNK_SIZE as i32).step_by(step) {
                let coord = BlockOffsetCoord { x, y, z };
                let current_voxel =
                    get_voxel_wrapper(&chunk, coord, &world_accessor).unwrap_or_default();
                let current_block_info = Blocks::BLOCKS[current_voxel.id as usize];

                if current_block_info.transparent {
                    continue;
                }

                const SIDES: [FaceOrientation; 6] = [
                    FaceOrientation::Left,
                    FaceOrientation::Right,
                    FaceOrientation::Top,
                    FaceOrientation::Bottom,
                    FaceOrientation::Back,
                    FaceOrientation::Front,
                ];

                for side in SIDES {
                    let coord = match side {
                        FaceOrientation::Left => coord.left(step as i32),
                        FaceOrientation::Right => coord.right(step as i32),
                        FaceOrientation::Top => coord.up(step as i32),
                        FaceOrientation::Bottom => coord.down(step as i32),
                        FaceOrientation::Back => coord.back(step as i32),
                        FaceOrientation::Front => coord.front(step as i32),
                    };

                    let voxel =
                        get_voxel_wrapper(&chunk, coord, &world_accessor).unwrap_or_default();

                    let block_info = Blocks::BLOCKS[voxel.id as usize];

                    if block_info.transparent {
                        let (mut vx, idx) = face(
                            current_block_info.texture_ids[side.to_texture_id()],
                            (x as usize / step, y as usize / step, z as usize / step),
                            side,
                        );
                        idx.into_iter()
                            .for_each(|i| indices.push(i + vertices.len() as u32));
                        vx.iter_mut().for_each(|v| {
                            v.block_position[0] *= scale as u8;
                            v.block_position[1] *= scale as u8;
                            v.block_position[2] *= scale as u8;
                        });
                        vx.into_iter().for_each(|v| vertices.push(v));
                    }
                }
            }
        }
    }

    if vertices.len() == 0 {
        return None;
    }

    Some(MeshInfo { vertices, indices })
}
