use bevy::prelude::*;

#[bevy_main]
fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, rotate_camera)
        .run();
}

#[derive(Component)]
struct PlayerCamera;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Материалы блоков (Трава и Земля)
    let grass_mat = materials.add(Color::srgb(0.25, 0.75, 0.25));
    let dirt_mat = materials.add(Color::srgb(0.55, 0.35, 0.18));
    let cube_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    // Генерируем мини-остров 10x10 блоков
    for x in -5..5 {
        for z in -5..5 {
            // Слой травы сверху
            commands.spawn(PbrBundle {
                mesh: cube_mesh.clone(),
                material: grass_mat.clone(),
                transform: Transform::from_xyz(x as f32, 0.0, z as f32),
                ..default()
            });
            // Слой земли снизу
            commands.spawn(PbrBundle {
                mesh: cube_mesh.clone(),
                material: dirt_mat.clone(),
                transform: Transform::from_xyz(x as f32, -1.0, z as f32),
                ..default()
            });
        }
    }

    // Солнце (освещение)
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        transform: Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    // Камера игрока
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 6.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        PlayerCamera,
    ));
}

fn rotate_camera(time: Res<Time>, mut query: Query<&mut Transform, With<PlayerCamera>>) {
    for mut transform in &mut query {
        let angle = time.elapsed_seconds() * 0.4;
        let radius = 12.0;
        transform.translation.x = angle.sin() * radius;
        transform.translation.z = angle.cos() * radius;
        transform.look_at(Vec3::ZERO, Vec3::Y);
    }
}

