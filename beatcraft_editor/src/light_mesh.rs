use beatcraft_renderlib::light_mesh::{
    LightMesh, Part, Placement, TextureEntry, Vertices,
};
use glam::Vec3;

use crate::config::LocaleCache;
use beatcraft_renderlib::mesh::{
    BloomfogStyle, MaterialData, VertexId,
};
use beatcraft_renderlib::named_set::{Named, NamedSet};

pub trait VerticesExt {
    fn get_vec(&self, part: &Part, include_compute: bool) -> Vec<(VertexId, Vec3)>;
    fn get_mut_vec(&mut self) -> Vec<(VertexId, &mut Vec3)>;
}

impl VerticesExt for Vertices {
    fn get_vec(&self, part: &Part, include_compute: bool) -> Vec<(VertexId, Vec3)> {
        let mut out = Vec::new();

        for (id, vert) in self.indexed.iter().enumerate() {
            out.push((VertexId::Index(id), *vert))
        }

        for Named { name, data: vert } in self.named.iter() {
            out.push((VertexId::Named(name.clone()), *vert));
        }

        if include_compute {
            for Named { name, data: comp } in self.compute.iter() {
                out.push((VertexId::Named(name.clone()), comp.compute(part).unwrap()))
            }
        }

        out
    }

    fn get_mut_vec(&mut self) -> Vec<(VertexId, &mut Vec3)> {
        let mut out = Vec::new();
        for (id, vert) in self.indexed.iter_mut().enumerate() {
            out.push((VertexId::Index(id), vert));
        }

        for (name, vert) in self.named.iter_mut() {
            out.push((VertexId::Named(name.to_string()), vert))
        }

        out
    }
}

pub trait BloomfogStyleExt {
    fn label<'l>(&self, locale: &'l mut LocaleCache) -> &'l str;
}

impl BloomfogStyleExt for BloomfogStyle {
    fn label<'l>(&self, locale: &'l mut LocaleCache) -> &'l str {
        locale.get(match self {
            BloomfogStyle::BloomOnly => "bloomfog-style-bloom",
            BloomfogStyle::Everything => "bloomfog-style-everything",
            BloomfogStyle::Nothing => "bloomfog-style-nothing",
        })
    }
}

pub trait LightMeshExt {
    #[cfg(feature = "mesh-editor")]
    fn snapshot_mesh_meta(&self, id: String) -> LightMeshMetaSnapshot;
}

impl LightMeshExt for LightMesh {
    #[cfg(feature = "mesh-editor")]
    fn snapshot_mesh_meta(&self, id: String) -> LightMeshMetaSnapshot {
        LightMeshMetaSnapshot {
            id,
            credits: self.credits.clone(),
            textures: self.textures.clone(),
            data: self.data.clone(),
            cull: self.cull,
        }
    }
}

#[cfg(feature = "mesh-editor")]
#[derive(Clone, Debug)]
pub struct LightMeshSnapshot {
    pub id: String,
    pub mesh: Box<LightMesh>,
}

#[cfg(feature = "mesh-editor")]
#[derive(Clone, Debug)]
pub struct LightMeshPartSnapshot {
    pub id: String,
    pub name: String,
    pub part: Box<Part>,
}

#[cfg(feature = "mesh-editor")]
#[derive(Clone, Debug)]
pub struct LightMeshPlacementSnapshot {
    pub view_id: String,
    pub placements: Vec<Placement>,
}

#[cfg(feature = "mesh-editor")]
#[derive(Clone, Debug)]
pub struct LightMeshMetaSnapshot {
    pub id: String,
    pub credits: Vec<String>,
    pub textures: Vec<TextureEntry>,
    pub data: NamedSet<MaterialData>,
    pub cull: bool,
}
