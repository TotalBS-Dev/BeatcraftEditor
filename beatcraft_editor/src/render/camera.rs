use glam::Vec3;


#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Camera {
    pub position: Vec3,
    pub fov: f32,
    pub offset: f32,
    pub near_plane: f32,
    pub far_plane: f32,
}





