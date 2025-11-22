use std::f32::consts::PI;

use bevy::{color::palettes::css, prelude::*, window::WindowResolution};
use bevy_urgo::{ prelude::*};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "test1".to_string(),
            present_mode: bevy::window::PresentMode::AutoNoVsync,
            resizable: true,
            resolution: WindowResolution::new(848, 480),
            ..default()
        }),
        ..default()
    }));
    app.add_systems(Startup, setup);
    app.add_systems(Update, (align_to_motion, draw));
    app.add_systems(PostUpdate, fly);
    app.run();
}
#[derive(Component, Default)]
#[require(Transform, GlobalTransform)]
struct Target {}

#[derive(Component, Default)]
#[require(Transform, GlobalTransform)]
struct Fly {}

#[derive(Component, Default)]
#[require(Transform, GlobalTransform)]
struct AlignToMotion {
    prev_pos: Option<Vec2>,
}

fn align_to_motion(mut q: Query<(&mut AlignToMotion, &mut Transform, &GlobalTransform)>) {
    for (mut atm, mut t, gt) in &mut q {
        if let Some(prev_pos) = atm.prev_pos {
            let heading_to_prev = gt.local_heading_to2(prev_pos);
            t.rotate_z(heading_to_prev);
        }
        atm.prev_pos = Some(gt.pos2());
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((Target::default(), Fly::default(), AlignToMotion::default()));
    commands.spawn((Camera2d,));
}

fn fly(
    mut q: Query<(&mut Transform, &GlobalTransform), With<Fly>>,
    t: Res<Time>,
) {
    for (mut tr, _gt) in &mut q {
        let e = t.elapsed_secs();
        tr.set_pos2_123(
            Vec2::from_angle(e).rotate(vec2(100.0 + 50.0 * e.cos() * (2.0_f32).sqrt(), 0.0)),
        );
    }
}

fn draw(mut g: Gizmos, q: Query<(&Transform, &GlobalTransform), With<Target>>) {
    for (_t, gt) in &q {
        // draw a circle on the target
        g.circle_2d(gt.to_isometry2(), 25.0, css::ORANGE_RED);

        // draw an arc to the target angle
        let angle = gt.pos2().atan2();
        g.arc_2d(Isometry2d::IDENTITY.rotated(-PI * 0.5), angle, 30.0, css::BLUE_VIOLET);
        // and a line
        g.line_2d(Vec2::ZERO, gt.pos2(), css::BLUE_VIOLET);

        // draw a rectangle relative to the entity
        g.rect_2d(gt.to_isometry2(), vec2(25.0, 10.0), css::GOLDENROD);
    }
}
