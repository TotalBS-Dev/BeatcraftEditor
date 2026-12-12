use std::f32;

use glam::{Mat4, Quat, Vec3, Vec4};
use rand::{RngExt, rngs::ThreadRng};

use crate::data::map_editing::object_data::ObjectSource;
use beatcraft_renderlib::shader_data::GameObjectInstanceData;

use beatmap_core::beatmap::{
    Arc, BombNote, ChainNote, ColorNote, GameObject, ObjectProperties, Obstacle,
};

pub trait GameObjectExt: GameObject<ObjectSource> {
    fn get_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
    ) -> GameObjectInstanceData;
    fn get_editor_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
        beat_distance: f32,
    ) -> GameObjectInstanceData {
        let _ = beat_distance;
        self.get_instance(clipping_plane, model, color, properties)
    }
}

impl GameObjectExt for ColorNote<ObjectSource> {
    fn get_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
    ) -> GameObjectInstanceData {
        let ObjectProperties::ColorNote {
            dissolve,
            arrow_dissolve,
        } = properties
        else {
            unreachable!()
        };

        GameObjectInstanceData::color_note(
            clipping_plane,
            model,
            color,
            dissolve,
            arrow_dissolve,
            self.index,
            Vec4::ZERO,
        )
    }
}

impl GameObjectExt for BombNote<ObjectSource> {
    fn get_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
    ) -> GameObjectInstanceData {
        let ObjectProperties::Bomb { dissolve } = properties else {
            unreachable!()
        };

        GameObjectInstanceData::bomb_note(
            clipping_plane,
            model,
            color,
            dissolve,
            self.index,
            Vec4::ZERO,
        )
    }
}

impl GameObjectExt for Obstacle<ObjectSource> {
    fn get_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
    ) -> GameObjectInstanceData {
        let ObjectProperties::Obstacle { dissolve, size } = properties else {
            unreachable!()
        };

        GameObjectInstanceData::obstacle(
            clipping_plane,
            model * Mat4::from_translation(Vec3::new(0., 0., -0.25)),
            color,
            dissolve,
            self.index,
            size,
        )
    }
    fn get_editor_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
        beat_distance: f32,
    ) -> GameObjectInstanceData {
        let ObjectProperties::Obstacle { dissolve, size: _ } = properties else {
            unreachable!()
        };

        GameObjectInstanceData::obstacle(
            clipping_plane,
            model,
            color,
            dissolve,
            self.index,
            Vec3::new(
                self.size.x,
                self.size.y,
                if self.noodle_logic {
                    self.size.z
                } else {
                    self.duration * beat_distance
                },
            ),
        )
    }
}

impl GameObjectExt for ChainNote<ObjectSource> {
    fn get_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
    ) -> GameObjectInstanceData {
        match properties {
            ObjectProperties::ChainNoteHead {
                dissolve,
                arrow_dissolve,
                link_count: _,
            } => GameObjectInstanceData::color_note(
                clipping_plane,
                model,
                color,
                dissolve,
                arrow_dissolve,
                self.index,
                Vec4::ZERO,
            ),
            ObjectProperties::ChainNoteLink {
                dissolve,
                arrow_dissolve,
            } => GameObjectInstanceData::color_note(
                clipping_plane,
                model,
                color,
                dissolve,
                arrow_dissolve,
                self.index,
                Vec4::ZERO,
            ),
            _ => unreachable!(),
        }
    }
}

impl GameObjectExt for Arc<ObjectSource> {
    fn get_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
    ) -> GameObjectInstanceData {
        let ObjectProperties::Arc {
            points,
            fade_cutoff,
            tail_rotation_offset,
        } = properties
        else {
            unreachable!()
        };
        let points = Self::transform_points(model, tail_rotation_offset, points);
        GameObjectInstanceData::arc(
            clipping_plane,
            model,
            color,
            points,
            0.,
            0,
            fade_cutoff / 2.,
        )
    }
    fn get_editor_instance(
        &self,
        clipping_plane: Vec4,
        model: Mat4,
        color: Vec4,
        properties: ObjectProperties,
        _beat_distance: f32,
    ) -> GameObjectInstanceData {
        let ObjectProperties::Arc {
            points,
            fade_cutoff,
            tail_rotation_offset,
        } = properties
        else {
            unreachable!()
        };
        let points = Self::transform_points(model, tail_rotation_offset, points);
        GameObjectInstanceData::arc(
            clipping_plane,
            model,
            color,
            points,
            0.,
            0,
            fade_cutoff / 2.,
        )
    }
}

pub fn get_random_spawn_quat(rng: &mut ThreadRng) -> Quat {
    let get_c = |rng: &mut ThreadRng| -> f32 { rng.random::<f32>() * 0.6f32 * 2. - 0.6 };
    Quat::from_euler(glam::EulerRot::YXZ, get_c(rng), get_c(rng), get_c(rng))
}
