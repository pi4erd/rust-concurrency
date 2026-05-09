enable draw_index; // https://github.com/gfx-rs/wgpu/issues/6823

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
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

    let position_offset = vec3<f32>(models[draw_id].coord.xyz) * f32(CHUNK_SIZE);
    let pos = in.position + position_offset;

    out.clip_position = camera.projection * camera.view * vec4(pos, 1.0);
    out.normal = in.normal;
    out.texCoord = in.uv;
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
