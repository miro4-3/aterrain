use macroquad::prelude::glam::{ Mat4, Vec3, Vec4 };

use crate::global_constants::CHUNK_SIZE;

#[derive(Debug, Clone, Copy)]
pub struct Plane {
    normal: Vec3,
    pub constant: f32,
}

impl Plane {
    fn from_vec4(vector4: Vec4) -> Self {
        let len = vector4.truncate().length();
        if len <= f32::EPSILON {
            return Plane { normal: Vec3::ZERO, constant: 1.0 };
        }
        Plane { normal: vector4.truncate() / len, constant: vector4.w / len }
    }
    fn signed_distance(&self, point: Vec3) -> f32 {
        self.normal.dot(point) + self.constant
    }
}
// order: [l,r,b,t,near,far]
#[derive(Debug, Copy, Clone)]
pub struct Frustum {
    pub planes: [Plane; 6],
}

impl Frustum {
    pub fn from_perspective(vp: Mat4) -> Self {
        let rows = vp.transpose();
        let left = Plane::from_vec4(rows.col(3) + rows.col(0));
        let right = Plane::from_vec4(rows.col(3) - rows.col(0));
        let bottom = Plane::from_vec4(rows.col(3) + rows.col(1));
        let top = Plane::from_vec4(rows.col(3) - rows.col(1));
        let near = Plane::from_vec4(rows.col(3) + rows.col(2));
        let far = Plane::from_vec4(rows.col(3) - rows.col(2));
        Frustum { planes: [left, right, bottom, top, near, far] }
    }

    pub fn contains_sphere(&self, center: Vec3, radius: f32) -> bool {
        self.planes.iter().all(|p| p.signed_distance(center) > -radius)
    }

    pub fn intersects_chunk(&self, position: (i32, i32, i32)) -> bool {
        let size = CHUNK_SIZE as f32;
        let center = Vec3::new(
            (position.0 as f32 + 0.5) * size,
            (position.1 as f32 + 0.5) * size,
            (position.2 as f32 + 0.5) * size,
        );
        let radius = size * 3.0_f32.sqrt() * 0.5;
        self.contains_sphere(center, radius)
    }
    //no aabb cuz bad and stupid
}
