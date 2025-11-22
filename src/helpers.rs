use bevy::prelude::*;

pub struct HelpersPlugin;

impl Plugin for HelpersPlugin {
    fn build(&self, _app: &mut App) {}
}

pub trait TransformHelperBoth {
    /// Translation as a Vec2, discarding z
    fn pos2(&self) -> Vec2;
    /// Angle around z assuming 2D
    fn angle2(&self) -> f32;
}

pub trait TransformHelperMut {
    fn set_z(&mut self, z: f32);
    fn set_pos2_123(&mut self, v: Vec2);
    fn set_z_rotation(&mut self, theta: f32);
    fn look_at2(&mut self, gt: &GlobalTransform, world_pos: Vec2);
}

pub trait TransformHelper {
    fn with_z(&self, z: f32) -> Transform;
    fn with_z_rotation(&self, theta: f32) -> Transform;
    fn with_pos2(&self, v: Vec2) -> Transform;
    fn from_vec2(v: Vec2) -> Transform {
        Transform::from_translation(v.extend(0.0))
    }
    fn from_vec3(v: Vec3) -> Transform {
        Transform::from_translation(v)
    }
}

use std::ops::DerefMut;
impl TransformHelper for Transform {
    fn with_z(&self, z: f32) -> Transform {
        let mut t = self.clone();
        t.translation.z = z;
        t
    }

    fn with_z_rotation(&self, theta: f32) -> Transform {
        let mut t = self.clone();
        t.rotation = Quat::from_rotation_z(theta);
        t
    }

    fn with_pos2(&self, v: Vec2) -> Transform {
        let mut t = self.clone();
        t.translation.x = v.x;
        t.translation.y = v.y;
        t
    }
}

impl<T: DerefMut<Target = Transform>> TransformHelperMut for T {
    fn set_z(&mut self, z: f32) {
        self.translation.z = z;
    }
    fn set_pos2_123(&mut self, v: Vec2) {
        self.translation.x = v.x;
        self.translation.y = v.y;
    }
    fn look_at2(&mut self, gt: &GlobalTransform, world_pos: Vec2) {
        let local_pos = gt.world_to_local2(world_pos);
        let local_angle = local_pos.to_angle();
        self.rotate_z(local_angle);
    }
    fn set_z_rotation(&mut self, theta: f32) {
        self.rotation = Quat::from_rotation_z(theta);
    }
}

impl TransformHelperBoth for Transform {
    fn pos2(&self) -> Vec2 {
        self.translation.truncate()
    }
    fn angle2(&self) -> f32 {
        self.rotation.to_euler(EulerRot::XYZ).2
    }
}

impl TransformHelperBoth for GlobalTransform {
    fn pos2(&self) -> Vec2 {
        self.translation().truncate()
    }
    fn angle2(&self) -> f32 {
        let (_v, q, _s) = self.to_scale_rotation_translation();
        q.to_axis_angle().1
    }
}

pub trait Vec2Helper {
    fn atan2(&self) -> f32;
}

impl Vec2Helper for Vec2 {
    fn atan2(&self) -> f32 {
        self.y.atan2(self.x)
    }
}

pub trait Isometry2dHelper {
    fn from_vec2(t: Vec2) -> Isometry2d;
    fn from_transform(t: &Transform) -> Isometry2d;
    fn from_global_transform(t: &GlobalTransform) -> Isometry2d;
    fn with_pos2(self, pos: Vec2) -> Isometry2d;
    fn with_angle2(self, a: f32) -> Isometry2d;
    fn rotate(&mut self, a: f32);
    fn rotated(self, a: f32) -> Isometry2d;
    fn translate(&mut self, v: Vec2);
    fn translated(self, v: Vec2) -> Isometry2d;
}

impl Isometry2dHelper for Isometry2d {
    fn from_vec2(t: Vec2) -> Isometry2d {
        Isometry2d::from_translation(t)
    }
    fn from_transform(t: &Transform) -> Isometry2d {
        Isometry2d::from_translation(t.pos2())
    }
    fn from_global_transform(t: &GlobalTransform) -> Isometry2d {
        Isometry2d::from_translation(t.pos2())
    }

    fn with_pos2(self, pos: Vec2) -> Isometry2d {
        let mut i2 = self;
        i2.translation = pos;
        i2
    }

    fn with_angle2(self, a: f32) -> Isometry2d {
        let mut i2 = self;
        i2.rotation = Rot2::radians(a);
        i2
    }

    fn rotate(&mut self, a: f32) {
        self.rotation = self.rotation * Rot2::radians(a);
    }
    fn rotated(self, a: f32) -> Isometry2d {
        Isometry2d {
            rotation: self.rotation * Rot2::radians(a),
            translation: self.translation,
        }
    }
    fn translate(&mut self, v: Vec2) {
        self.translation += v;
    }
    fn translated(self, v: Vec2) -> Isometry2d {
        Isometry2d {
            rotation: self.rotation,
            translation: self.translation + v,
        }
    }
}

pub trait GlobalTransformHelper {
    fn world_to_local_direction2(&self, world_direction: Vec2) -> Vec2;
    fn local_to_world_direction2(&self, local_direction: Vec2) -> Vec2;
    fn world_to_local2(&self, world_pos: Vec2) -> Vec2;
    fn local_to_world2(&self, v: Vec2) -> Vec2;
    fn world_to_local(&self, world_pos: Vec3) -> Vec3;
    fn rotation_z(&self) -> f32;
    fn world_to_tile(&self, world_pos: Vec2) -> IVec2;
    fn tile_to_world(&self, tile_pos: IVec2) -> Vec2;
    fn distance_to2(&self, world_pos: Vec2) -> f32;
    fn heading_to2(&self, world_pos: Vec2) -> f32;
    fn local_heading_to2(&self, world_pos: Vec2) -> f32;
    fn to_isometry2(&self) -> Isometry2d;
}

impl GlobalTransformHelper for GlobalTransform {
    fn world_to_local2(&self, world_pos: Vec2) -> Vec2 {
        self.affine()
            .inverse()
            .transform_point(world_pos.extend(0f32))
            .truncate()
    }
    fn world_to_local(&self, world_pos: Vec3) -> Vec3 {
        self.affine().inverse().transform_point(world_pos)
    }
    fn world_to_local_direction2(&self, world_direction: Vec2) -> Vec2 {
        self.affine()
            .matrix3
            .inverse()
            .mul_vec3(world_direction.extend(0.0))
            .truncate()
    }
    fn local_to_world_direction2(&self, local_direction: Vec2) -> Vec2 {
        self.affine()
            .matrix3
            .mul_vec3(local_direction.extend(0.0))
            .truncate()
    }
    fn rotation_z(&self) -> f32 {
        self.to_scale_rotation_translation()
            .1
            .to_euler(EulerRot::XYZ)
            .2
    }
    fn local_to_world2(&self, v: Vec2) -> Vec2 {
        (*self * v.extend(0.0)).truncate()
    }
    fn world_to_tile(&self, world_pos: Vec2) -> IVec2 {
        self.world_to_local2(world_pos).round().as_ivec2()
    }
    fn tile_to_world(&self, tile_pos: IVec2) -> Vec2 {
        self.local_to_world2(tile_pos.as_vec2())
    }
    fn distance_to2(&self, world_pos: Vec2) -> f32 {
        self.pos2().distance(world_pos)
    }
    fn heading_to2(&self, world_pos: Vec2) -> f32 {
        (world_pos - self.pos2()).to_angle()
    }
    fn local_heading_to2(&self, world_pos: Vec2) -> f32 {
        self.world_to_local2(world_pos).to_angle()
    }
    fn to_isometry2(&self) -> Isometry2d {
        Isometry2d {
            rotation: Rot2::radians(self.rotation_z()),
            translation: self.pos2(),
        }
    }
}
