use std::f32::consts::FRAC_PI_2;

use glam::{Mat4, Quat, Vec3};

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Camera {
    pub position: Vec3,
    pub pitch: f32,
    pub yaw: f32,
    pub offset: f32,
    pub fov: f32,
    pub near_plane: f32,
    pub far_plane: f32,
}

impl Camera {

    pub fn new(fov: f32, near_plane: f32, far_plane: f32) -> Self {
        Self {
            position: Vec3::ZERO,
            pitch: 0.,
            yaw: 0.,
            offset: 0.,
            fov,
            near_plane,
            far_plane,
        }
    }

    fn rotation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(-self.pitch)
    }

    pub fn eye(&self) -> Vec3 {
        self.position - self.offset * self.forward()
    }

    pub fn view(&self) -> Mat4 {
        Mat4::from_rotation_translation(self.rotation(), self.eye()).inverse()
    }

    pub fn proj(&self, screen_size: (f32, f32)) -> Mat4 {
        glam::camera::rh::proj::directx::perspective(self.fov, (screen_size.0 / screen_size.1).max(0.001), self.near_plane, self.far_plane)
    }

    pub fn right(&self) -> Vec3 {
        self.rotation() * Vec3::X
    }

    pub fn up(&self) -> Vec3 {
        self.rotation() * Vec3::Y
    }

    pub fn forward(&self) -> Vec3 {
        self.rotation() * Vec3::NEG_Z
    }

    /// Rotates around `position`
    pub fn orbit(&mut self, yaw_delta: f32, pitch_delta: f32) {
        self.yaw += yaw_delta;
        self.pitch = (self.pitch + pitch_delta).clamp(-FRAC_PI_2, FRAC_PI_2);
    }

    /// Rotates around the eye
    pub fn look(&mut self, yaw_delta: f32, pitch_delta: f32) {
        let eye = self.eye();
        self.orbit(yaw_delta, pitch_delta);
        self.position = eye + self.offset * self.forward();
    }

    /// `movement` is (right, world up, forward)
    pub fn fly(&mut self, movement: Vec3) {
        self.position += self.right() * movement.x
            + Vec3::Y * movement.y
            + self.forward() * movement.z;
    }

    /// Moves within the view plane
    pub fn pan(&mut self, right: f32, up: f32) {
        self.position += self.right() * right + self.up() * up;
    }
}





