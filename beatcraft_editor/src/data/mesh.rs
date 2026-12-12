use std::path::PathBuf;

use crate::config::LocaleCache;
use crate::editor::{ActionType, Camera, ViewPlacement};
use beatcraft_renderlib::mesh::{CameraData, EnvPlacementData, EventGroup, IdList, TypeData};
use beatcraft_renderlib::shader_data::{MaterialType, ShaderStyle};


pub trait ShaderStyleExt {
    fn is_none(&self) -> bool;
    fn as_u8(&self) -> u8;
    fn translation_text<'l>(&self, locale: &'l mut LocaleCache) -> &'l str;
    fn iter_all() -> impl Iterator<Item = Self>;
}

impl ShaderStyleExt for ShaderStyle {
    fn is_none(&self) -> bool {
        *self == Self::None
    }
    fn as_u8(&self) -> u8 {
        match self {
            Self::Circle => 0b0001,
            Self::None => 0,
        }
    }
    fn translation_text<'l>(&self, locale: &'l mut LocaleCache) -> &'l str {
        locale.get(match self {
            ShaderStyle::None => "shader-style-default",
            ShaderStyle::Circle => "shader-style-circle",
        })
    }
    fn iter_all() -> impl Iterator<Item = Self> {
        [Self::None, Self::Circle].into_iter()
    }
}

pub trait MaterialTypeExt {
    fn name(&self) -> &'static str;
    fn iter_all_environment() -> impl Iterator<Item = Self>;
}

impl MaterialTypeExt for MaterialType {
    fn name(&self) -> &'static str {
        match self {
            MaterialType::Solid => "Solid",
            MaterialType::SolidLight => "Solid Light",
            MaterialType::TranslucentLight => "Translucent Light",
            MaterialType::TintedSolid => "Tinted Solid",
            MaterialType::Note => "Note",
            MaterialType::Arrow => "Arrow",
            MaterialType::Obstacle => "Obstacle",
            MaterialType::Arc => "Arc",
        }
    }
    fn iter_all_environment() -> impl Iterator<Item = Self> {
        [
            Self::Solid,
            Self::SolidLight,
            Self::TranslucentLight,
            Self::TintedSolid,
        ]
        .into_iter()
    }
}


impl From<&ViewPlacement> for EnvPlacementData {
    fn from(value: &ViewPlacement) -> Self {
        let mut step = Vec::new();
        if value.count > 1 {
            for s in value.id_step.list() {
                match s {
                    Some(s) => step.push(*s),
                    None => break,
                }
            }
        }
        Self {
            typ: value.action_type.get_type(),
            ids: value.ids.clone(),
            position: value.position,
            offset: value.offset,
            count: value.count,
            rotation: value.rotation,
            rotation_offset: value.rotation_offset,
            orientation: value.orientation,
            orientation_offset: value.orientation_offset,
            id_step: step,
            type_data: value.action_type.to_data(),
        }
    }
}

pub trait EnvPlacementDataExt {
    fn to_view(
        &self,
        resource_location: Option<String>,
        path: Option<PathBuf>,
    ) -> ViewPlacement;
}

impl EnvPlacementDataExt for EnvPlacementData {
    fn to_view(
        &self,
        resource_location: Option<String>,
        path: Option<PathBuf>,
    ) -> ViewPlacement {
        let mut id_step = IdList::default();
        for s in self.id_step.iter() {
            id_step.push(*s);
        }
        ViewPlacement {
            ids: self.ids.clone(),
            id_step,
            position: self.position,
            offset: self.offset,
            count: self.count,
            rotation: self.rotation,
            rotation_offset: self.rotation_offset,
            orientation: self.orientation,
            orientation_offset: self.orientation_offset,
            action_type: match (&self.typ, &self.type_data) {
                (EventGroup::None, TypeData::None) => ActionType::Static,
                (
                    EventGroup::OuterRing,
                    TypeData::Rings {
                        angles,
                        deltas,
                        starts,
                    },
                ) => ActionType::Ring {
                    layer: crate::editor::RingType::Outer,
                    angles: angles.clone(),
                    deltas: deltas.clone(),
                    start: *starts,
                },
                (
                    EventGroup::InnerRing,
                    TypeData::Rings {
                        angles,
                        deltas,
                        starts,
                    },
                ) => ActionType::Ring {
                    layer: crate::editor::RingType::Inner,
                    angles: angles.clone(),
                    deltas: deltas.clone(),
                    start: *starts,
                },
                (EventGroup::LeftSpinning, TypeData::Spinning { axis }) => ActionType::Spinning {
                    side: crate::editor::SpinSide::Left,
                    axis: Some(*axis),
                },
                (EventGroup::RightSpinning, TypeData::Spinning { axis }) => ActionType::Spinning {
                    side: crate::editor::SpinSide::Right,
                    axis: Some(*axis),
                },
                (EventGroup::LeftSpinning, TypeData::None) => ActionType::Spinning {
                    side: crate::editor::SpinSide::Left,
                    axis: None,
                },
                (EventGroup::RightSpinning, TypeData::None) => ActionType::Spinning {
                    side: crate::editor::SpinSide::Right,
                    axis: None,
                },
                _ => ActionType::Static,
            },
            resource_location,
            path,
            visible: true,
        }
    }
}

impl From<CameraData> for Camera {
    fn from(value: CameraData) -> Self {
        Self {
            target: value.target,
            yaw: value.yaw,
            pitch: value.pitch,
            dist: value.dist,
            fov: 100f32.to_radians(),
        }
    }
}

impl From<Camera> for CameraData {
    fn from(value: Camera) -> Self {
        Self {
            target: value.target,
            dist: value.dist,
            yaw: value.yaw,
            pitch: value.pitch,
        }
    }
}
