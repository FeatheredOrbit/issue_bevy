use bevy::{prelude::*, render::{render_resource::{AsBindGroup, ShaderType}, storage::ShaderStorageBuffer}, sprite_render::{Material2d, Material2dPlugin}};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
struct Material1 {
    #[storage(0, read_only)]
    data: Handle<ShaderStorageBuffer>
}
impl Material2d for Material1 {
    fn alpha_mode(&self) -> bevy::sprite_render::AlphaMode2d {
        bevy::sprite_render::AlphaMode2d::Blend
    }
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shader1.wgsl".into()
    }
    fn vertex_shader() -> bevy::shader::ShaderRef {
        "shader1.wgsl".into()
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
struct Material2 {
    #[storage(5, read_only)]
    data: Handle<ShaderStorageBuffer>
}
impl Material2d for Material2 {
    fn alpha_mode(&self) -> bevy::sprite_render::AlphaMode2d {
        bevy::sprite_render::AlphaMode2d::Blend
    }
    fn fragment_shader() -> bevy::shader::ShaderRef {
        "shader2.wgsl".into()
    }
    fn vertex_shader() -> bevy::shader::ShaderRef {
        "shader2.wgsl".into()
    }
}

#[derive(Component)]
struct Entity1;

#[derive(Component)]
struct Entity2;

fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_plugins(Material2dPlugin::<Material1>::default())
    .add_plugins(Material2dPlugin::<Material2>::default())
    .add_systems(Startup, init)
    .add_systems(Update, render)
    .run();
}

fn init(
    mut commands: Commands, 
    mut storage_buffers: ResMut<Assets<ShaderStorageBuffer>>, 
    mut meshes: ResMut<Assets<Mesh>>,
    mut material1: ResMut<Assets<Material1>>,
    mut material2: ResMut<Assets<Material2>>
) {
    commands.spawn((
        Transform::from_xyz(0.0, 0.0, 0.0),
        GlobalTransform::default(),

        Camera2d,
        Camera::default(),

        Projection::from(OrthographicProjection {
            scale: 2.0,

            ..OrthographicProjection::default_2d()
        })
    ));

    let data:Vec<ShaderData>  = vec![];

    let buffer1 = storage_buffers.add(data.clone());
    let mesh1 = meshes.add(Mesh::from(Rectangle::new(120.0, 120.0)));

    let buffer2 = storage_buffers.add(data);
    let mesh2 = meshes.add(Mesh::from(Rectangle::new(120.0, 120.0)));

    commands.spawn((
        Entity1,
        Transform::from_xyz(-60.0, 0.0, 0.0),
        GlobalTransform::default(),
        Mesh2d(mesh1),
        MeshMaterial2d(material1.add(Material1 {
            data: buffer1
        }))
    ));

    commands.spawn((
        Entity2,
        Transform::from_xyz(60.0, 0.0, 0.0),
        GlobalTransform::default(),
        Mesh2d(mesh2),
        MeshMaterial2d(material2.add(Material2 {
            data: buffer2
        }))
    ));

}

#[derive(Clone, Copy, ShaderType)]
struct ShaderData {
    transform: [[f32; 4]; 4]
}

fn render(
    query1: Query<&GlobalTransform, With<Entity1>>,
    query2: Query<&GlobalTransform, With<Entity2>>,

    material1_query: Query<&MeshMaterial2d<Material1>>,
    material2_query: Query<&MeshMaterial2d<Material2>>,

    material1: Res<Assets<Material1>>,
    material2: Res<Assets<Material2>>,

    mut storage_buffers: ResMut<Assets<ShaderStorageBuffer>>
) {

    let mut data1: Vec<ShaderData> = vec![];
    let mut data2: Vec<ShaderData> = vec![];

    for transform in query1 {
        data1.push(ShaderData { transform: transform.compute_transform().to_matrix().to_cols_array_2d() });
    }

    for transform in query2 {
        data2.push(ShaderData { transform: transform.compute_transform().to_matrix().to_cols_array_2d() });
    }

    if data1.len() > 0 {
        if let Some(mat1_handle) = material1_query.iter().next() {
            if let Some(mat1) = material1.get(mat1_handle) {
                if let Some(buffer) = storage_buffers.get_mut(&mat1.data) {

                    println!("Rendering red cube");
                    buffer.set_data(data1);
                }
            }
        }
    }

    if data2.len() > 0 {
        if let Some(mat2_handle) = material2_query.iter().next() {
            if let Some(mat2) = material2.get(mat2_handle) {
                if let Some(buffer) = storage_buffers.get_mut(&mat2.data) {

                    println!("Rendering green cube");
                    buffer.set_data(data2);
                }
            }
        }
    }
}

