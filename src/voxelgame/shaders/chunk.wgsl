enable draw_index; // https://github.com/gfx-rs/wgpu/issues/6823

struct VertexInput {
    @location(0) texture_id: u32,
    @location(1) vx_data: vec4<u32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) texCoord: vec2<f32>,
    @location(2) tint: vec3<f32>,
};

struct Camera {
    view: mat4x4<f32>,
    inverse_view: mat4x4<f32>,
    projection: mat4x4<f32>,
};

struct Model {
    coord: vec4<i32>,
};

// TODO: Put the info into immediate
const CHUNK_SIZE: u32 = 16;
const BLOCK_TEXTURE_COUNT: vec2<u32> = vec2(32, 32);
const TEXTURE_UV_STEP: vec2<f32> =
    vec2(1.0 / f32(BLOCK_TEXTURE_COUNT.x), 1.0 / f32(BLOCK_TEXTURE_COUNT.y));

@group(0) @binding(0)
var<storage, read> models: array<Model>;

@group(1) @binding(0)
var t_diffuse: texture_2d<f32>;
@group(1) @binding(1)
var t_sampler: sampler;

var<immediate> camera: Camera;

@vertex
fn vs_main(@builtin(draw_index) draw_id: u32, in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let vertex_position = vec3<f32>(in.vx_data.xyz);
    let vertex_flags: u32 = in.vx_data.w;

    let vertex_normal_id = vertex_flags & 7;
    let vertex_corner_id = (vertex_flags & 0x18) >> 3;

    var normal: vec3<f32>;
    var uv: vec2<f32>;

    switch vertex_normal_id {
        case 0: { // LEFT
            normal = vec3(-1.0, 0.0, 0.0);
        }
        case 1: { // RIGHT
            normal = vec3(1.0, 0.0, 0.0);
        }
        case 2: { // TOP
            normal = vec3(0.0, 1.0, 0.0);
        }
        case 3: { // BOTTOM
            normal = vec3(0.0, -1.0, 0.0);
        }
        case 4: { // FRONT
            normal = vec3(0.0, 0.0, -1.0);
        }
        case 5: { // BACK
            normal = vec3(0.0, 0.0, 1.0);
        }
        default: {
            normal = vec3(0.0);
        }
    }

    // TODO: Texture id support
    let texture_coord: vec2<u32> = vec2(
        in.texture_id % BLOCK_TEXTURE_COUNT.x,
        in.texture_id / BLOCK_TEXTURE_COUNT.x,
    );
    let texture_offset: vec2<f32> = TEXTURE_UV_STEP * vec2<f32>(texture_coord);

    switch vertex_corner_id {
        case 0: { // BOTTOM LEFT
            uv = texture_offset + vec2<f32>(0.0, 1.0) * TEXTURE_UV_STEP;
        }
        case 1: { // BOTTOM RIGHT
            uv = texture_offset + vec2<f32>(1.0, 1.0) * TEXTURE_UV_STEP;
        }
        case 2: { // TOP RIGHT
            uv = texture_offset + vec2<f32>(1.0, 0.0) * TEXTURE_UV_STEP;
        }
        case 3: { // TOP LEFT
            uv = texture_offset + vec2<f32>(0.0, 0.0) * TEXTURE_UV_STEP;
        }
        default: {
            uv = vec2(0.0);
        }
    }

    let position_offset = vec3<f32>(models[draw_id].coord.xyz) * f32(CHUNK_SIZE);
    let pos = vertex_position + position_offset;

    out.clip_position = camera.projection * camera.view * vec4(pos, 1.0);
    out.normal = normal;
    out.texCoord = uv;
    out.tint = vec3(1.0);
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let sun = normalize(vec3(2.0, 3.0, 1.0));
    let texture_sample = textureSample(t_diffuse, t_sampler, in.texCoord);

    let diffuse = texture_sample.rgb * in.tint;
    let color = diffuse * clamp(dot(sun, in.normal), 0.2, 1.0);

    return vec4(color, 1.0);
}
