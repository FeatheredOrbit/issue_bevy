#import bevy_sprite::mesh2d_functions::mesh2d_position_local_to_clip;

struct VertexInput {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>
}

struct ShaderData {
    transform: mat4x4<f32>
}

@group(#{MATERIAL_BIND_GROUP}) @binding(0)
var<storage, read> entities: array<ShaderData>;

@vertex 
fn vertex(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    let entity = entities[in.instance_index];

    out.clip_position = mesh2d_position_local_to_clip(entity.transform, vec4<f32>(in.position.xy, 0.0, 1.0));

    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
