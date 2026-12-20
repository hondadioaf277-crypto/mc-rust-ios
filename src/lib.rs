use bevy::prelude::*;
use bevy::input::touch::Touches;

#[bevy_main]
fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Minecraft Rust 1.21.1".into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(CameraOrbit { yaw: 0.5, pitch: 0.45, distance: 14.0 })
        .add_systems(Startup, setup)
        .add_systems(Update, touch_camera_control)
        .run();
}

#[derive(Component)]
struct PlayerCamera;

#[derive(Resource)]
struct CameraOrbit {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let grass_mat = materials.add(Color::srgb(0.25, 0.75, 0.25));
    let dirt_mat = materials.add(Color::srgb(0.55, 0.35, 0.18));
    let stone_mat = materials.add(Color::srgb(0.5, 0.5, 0.52));
    let wood_mat = materials.add(Color::srgb(0.65, 0.45, 0.22));
    let cube_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    // Остров 12x12 с рельефом
    for x in -6..6_i32 {
        for z in -6..6_i32 {
            let height: i32 = if x.abs() < 3 && z.abs() < 3 { 1 } else { 0 };
            for y in -2..=height {
                let mat = if y == height {
                    grass_mat.clone()
                } else if y == height - 1 {
                    dirt_mat.clone()
                } else {
                    stone_mat.clone()
                };
                commands.spawn(PbrBundle {
                    mesh: cube_mesh.clone(),
                    material: mat,
                    transform: Transform::from_xyz(x as f32, y as f32, z as f32),
                    ..default()
                });
            }
        }
    }

    // Небольшой столбик из дуба в центре для ориентира
    for y in 2..5_i32 {
        commands.spawn(PbrBundle {
            mesh: cube_mesh.clone(),
            material: wood_mat.clone(),
            transform: Transform::from_xyz(0.0, y as f32, 0.0),
            ..default()
        });
    }

    // Солнце
    commands.spawn(DirectionalLightBundle {
        directional_light: DirectionalLight {
            illuminance: 12000.0,
            shadows_enabled: false,
            ..default()
        },
        transform: Transform::from_xyz(6.0, 12.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
        ..default()
    });

    // Камера
    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 7.0, 14.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..default()
        },
        PlayerCamera,
    ));
}

fn touch_camera_control(
    touches: Res<Touches>,
    mut orbit: ResMut<CameraOrbit>,
    mut query: Query<&mut Transform, With<PlayerCamera>>,
) {
    // Поворот камеры свайпом пальца по экрану
    for touch in touches.iter() {
        let delta = touch.delta();
        orbit.yaw -= delta.x * 0.008;
        orbit.pitch = (orbit.pitch + delta.y * 0.008).clamp(0.1, 1.4);
    }

    for mut transform in &mut query {
        let x = orbit.distance * orbit.pitch.cos() * orbit.yaw.sin();
        let y = orbit.distance * orbit.pitch.sin();
        let z = orbit.distance * orbit.pitch.cos() * orbit.yaw.cos();
        transform.translation = Vec3::new(x, y, z);
        transform.look_at(Vec3::ZERO, Vec3::Y);
    }
}
