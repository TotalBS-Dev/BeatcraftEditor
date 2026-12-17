use std::fs;
use std::path::Path;
use glam::{Quat, Vec2, Vec3};
use indexmap::IndexMap;
use crate::mesh::{BillboardData, BloomfogStyle, ComputeNormalData, ComputeVertexData, LightMeshData, MaterialData, MeshType, NormalId, PartData, PlacementData, ShaderSettingsData, StateSet, TriangleData, TriangleEntry, UvId, VertRefData, VertexId};
use crate::shader_data::MaterialFlags;

#[derive(thiserror::Error, Debug)]
pub enum ResolveError {
    #[error("Invalid index {0} for Vertices of length {1}")]
    InvalidIndex(usize, usize),
    #[error("Invalid vertex name '{0}'")]
    InvalidName(String),
}

#[derive(Clone, Debug, Default)]
pub struct Named<T> {
    pub name: String,
    pub data: T,
}

#[derive(Clone, Debug, Default)]
pub struct Vertices {
    pub indexed: Vec<Vec3>,
    pub named: Vec<Named<Vec3>>,
    pub compute: Vec<Named<ComputeVertexData>>,
}

#[derive(Clone, Debug, Default)]
pub struct UVs {
    pub indexed: Vec<Vec2>,
    pub named: Vec<Named<Vec2>>,
}

#[derive(Clone, Debug, Default)]
pub struct Normals {
    pub indexed: Vec<Vec3>,
    pub named: Vec<Named<Vec3>>,
    pub compute: Vec<Named<ComputeNormalData>>,
}

#[derive(Clone, Debug)]
pub struct Vertex {
    pub vertex: VertexId,
    pub uv: UvId,
    pub normal: NormalId,
    pub flags: MaterialFlags,
}

#[derive(Clone, Debug)]
pub struct Triangle {
    pub vertices: [Vertex; 3],
    pub material: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Triangles(pub Vec<Triangle>);

#[derive(Clone, Debug, Default)]
pub struct Part {
    pub vertices: Vertices,
    pub uvs: UVs,
    pub normals: Normals,
    pub triangles: Triangles,
}

#[derive(Clone, Debug)]
pub struct TextureEntry {
    pub index: u8,
    pub identifier: String,
}

#[derive(Clone, Debug)]
pub struct PlacementDataRemap {
    pub from: String,
    pub to: String,
}

#[derive(Clone, Debug)]
pub struct Placement {
    pub part: String,
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    pub billboard: Option<BillboardData>,
    pub shader_settings: Option<ShaderSettingsData>,
    pub remap_data: Vec<PlacementDataRemap>,
}

#[derive(Clone, Debug, Default)]
pub struct LightMesh {
    pub mesh_type: MeshType,
    pub credits: Vec<String>,
    pub parts: Vec<Named<Part>>,
    pub placements: Vec<Placement>,
    pub textures: Vec<TextureEntry>,
    pub data: Vec<Named<MaterialData>>,
    pub cull: bool,
    pub do_bloom: bool,
    pub do_mirroring: bool,
    pub bloomfog_style: BloomfogStyle,
    pub do_solid: bool,
}


impl From<Vec<TriangleEntry>> for Triangles {
    fn from(value: Vec<TriangleEntry>) -> Self {
        let mut defaults = (UvId::Index(0), NormalId::Index(0));
        let mut tris = Vec::new();

        for tri in value {
            match tri {
                TriangleEntry::StateSet(StateSet { uv, normal }) => {
                    if let Some(uv) = uv {
                        defaults.0 = uv;
                    }
                    if let Some(normal) = normal {
                        defaults.1 = normal;
                    }
                }
                TriangleEntry::Triangle(
                    TriangleData {
                        verts: [a, b, c],
                        mat,
                    }
                ) => tris.push(Triangle {
                    vertices: [
                        a.resolve(&defaults),
                        b.resolve(&defaults),
                        c.resolve(&defaults),
                    ],
                    material: mat,
                })
            }
        }

        Self(tris)
    }
}

impl From<Triangles> for Vec<TriangleEntry> {
    fn from(value: Triangles) -> Self {
        #[cfg(feature = "tracing")]
        let span = tracing::debug_span!("mesh-optimizer");
        #[cfg(feature = "tracing")]
        let _guard = span.enter();
        let mut sections = IndexMap::new();

        #[cfg(feature = "tracing")]
        tracing::debug!(?value, "Starting with {} triangles", value.0.len());
        // Data size optimization loop
        for Triangle {
            vertices:
            [
            Vertex {
                vertex: v0,
                uv: u0,
                normal: n0,
                flags: f0,
            },
            Vertex {
                vertex: v1,
                uv: u1,
                normal: n1,
                flags: f1,
            },
            Vertex {
                vertex: v2,
                uv: u2,
                normal: n2,
                flags: f2,
            },
            ],
            material,
        } in value.0
        {
            let f0 = if f0.is_empty() {
                None
            } else {
                Some(f0)
            };
            let f1 = if f1.is_empty() {
                None
            } else {
                Some(f1)
            };
            let f2 = if f2.is_empty() {
                None
            } else {
                Some(f2)
            };
            let matching_normals = n0 == n1 && n1 == n2;
            let matching_uvs = u0 == u1 && u1 == u2;
            if matching_uvs && matching_normals {
                let key = (u0.clone(), n0.clone());
                if !sections.contains_key(&key) {
                    sections.insert(key.clone(), Vec::new());
                }
                let list = unsafe { sections.get_mut(&key).unwrap_unchecked() };

                list.push(TriangleData {
                    verts: [
                        VertRefData::Bare(v0, f0),
                        VertRefData::Bare(v1, f1),
                        VertRefData::Bare(v2, f2),
                    ],
                    mat: material,
                });
            } else if !matching_uvs && matching_normals {
                let common = if u1 == u2 { &u1 } else { &u0 };

                let key = (common.clone(), n0.clone());
                if !sections.contains_key(&key) {
                    sections.insert(key.clone(), Vec::new());
                }
                let list = unsafe { sections.get_mut(&key).unwrap_unchecked() };

                let v2 = if u2 == *common {
                    VertRefData::Bare(v2, f2)
                } else {
                    VertRefData::WithUv(v2, u2, f2)
                };
                let v0_m = u0 == *common;
                let v1 = if u1 == *common {
                    VertRefData::Bare(v1, f1)
                } else {
                    VertRefData::WithUv(v1, u1, f1)
                };
                let v0 = if v0_m {
                    VertRefData::Bare(v0, f0)
                } else {
                    VertRefData::WithUv(v0, u0, f0)
                };

                list.push(TriangleData {
                    verts: [v0, v1, v2],
                    mat: material,
                });
            } else {
                let uc = if u1 == u2 { &u1 } else { &u0 };
                let nc = if n1 == n2 { &n1 } else { &n0 };

                let key = (uc.clone(), nc.clone());
                if !sections.contains_key(&key) {
                    sections.insert(key.clone(), Vec::new());
                }
                let list = unsafe { sections.get_mut(&key).unwrap_unchecked() };

                let v2 = if u2 == *uc {
                    if n2 == *nc {
                        VertRefData::Bare(v2, f2)
                    } else {
                        VertRefData::Full(v2, u2, n2, f2)
                    }
                } else if n2 == *nc {
                    VertRefData::WithUv(v2, u2, f2)
                } else {
                    VertRefData::Full(v2, u2, n2, f2)
                };
                let v0_u = u0 == *uc;
                let v0_n = n0 == *nc;
                let v1 = if u1 == *uc {
                    if n1 == *nc {
                        VertRefData::Bare(v1, f1)
                    } else {
                        VertRefData::Full(v1, u1, n1, f1)
                    }
                } else if n1 == *nc {
                    VertRefData::WithUv(v1, u1, f1)
                } else {
                    VertRefData::Full(v1, u1, n1, f1)
                };
                let v0 = if v0_u {
                    if v0_n {
                        VertRefData::Bare(v0, f0)
                    } else {
                        VertRefData::Full(v0, u0, n0, f0)
                    }
                } else if v0_n {
                    VertRefData::WithUv(v0, u0, f0)
                } else {
                    VertRefData::Full(v0, u0, n0, f0)
                };
                list.push(TriangleData {
                    verts: [v0, v1, v2],
                    mat: material,
                });
            }
        }

        #[cfg(feature = "tracing")]
        tracing::debug!(?sections, "Optimized to {} sections", sections.len());

        // Final data packing
        let mut entries = Vec::new();
        let mut current = (UvId::Index(0), NormalId::Index(0));

        for (section, tris) in sections {
            let uv = if section.0 == current.0 {
                None
            } else {
                current.0 = section.0.clone();
                Some(section.0)
            };
            let normal = if section.1 == current.1 {
                None
            } else {
                current.1 = section.1.clone();
                Some(section.1)
            };

            let set = StateSet { uv, normal };

            entries.push(TriangleEntry::StateSet(set));

            for tri in tris {
                entries.push(TriangleEntry::Triangle(tri));
            }
        }
        #[cfg(feature = "tracing")]
        tracing::debug!(?entries, "Packed to {} entries", entries.len());
        entries
    }
}

impl From<PartData> for Part {
    fn from(value: PartData) -> Self {
        Self {
            vertices: Vertices {
                indexed: value.vertices,
                named: value.named_vertices
                    .into_iter()
                    .map(Into::into)
                    .collect(),
                compute: value.compute_vertices
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            },
            uvs: UVs {
                indexed: value.uvs,
                named: value.named_uvs
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            },
            normals: Normals {
                indexed: value.normals,
                named: value.named_normals
                    .into_iter()
                    .map(Into::into)
                    .collect(),
                compute: value.compute_normals
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            },
            triangles: value.triangles.into(),
        }
    }
}

impl From<Part> for PartData {
    fn from(value: Part) -> Self {
        let Vertices {
            indexed: vertices,
            named: nv,
            compute: cv,
        } = value.vertices;
        let UVs {
            indexed: uvs,
            named: nu,
        } = value.uvs;
        let Normals {
            indexed: normals,
            named: nn,
            compute: cn,
        } = value.normals;

        Self {
            vertices,
            named_vertices: nv.into_iter().map(Into::into).collect(),
            compute_vertices: cv.into_iter().map(Into::into).collect(),
            uvs,
            named_uvs: nu.into_iter().map(Into::into).collect(),
            normals,
            named_normals: nn.into_iter().map(Into::into).collect(),
            compute_normals: cn.into_iter().map(Into::into).collect(),
            triangles: vec![],
        }
    }
}

impl From<(String, String)> for PlacementDataRemap {
    fn from(value: (String, String)) -> Self {
        Self {
            from: value.0,
            to: value.1,
        }
    }
}

impl From<PlacementDataRemap> for (String, String) {
    fn from(value: PlacementDataRemap) -> Self {
        (value.from, value.to)
    }
}

impl From<(u8, String)> for TextureEntry {
    fn from(value: (u8, String)) -> Self {
        Self {
            index: value.0,
            identifier: value.1,
        }
    }
}

impl From<TextureEntry> for (u8, String) {
    fn from(value: TextureEntry) -> Self {
        (value.index, value.identifier)
    }
}

impl From<PlacementData> for Placement {
    fn from(value: PlacementData) -> Self {
        Self {
            part: value.part,
            position: value.position,
            rotation: value.rotation,
            scale: value.scale,
            billboard: value.billboard,
            shader_settings: value.shader_settings,
            remap_data: value.remap_data
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}

impl From<Placement> for PlacementData {
    fn from(value: Placement) -> Self {
        Self {
            part: value.part,
            position: value.position,
            rotation: value.rotation,
            scale: value.scale,
            billboard: value.billboard,
            shader_settings: value.shader_settings,
            remap_data: value.remap_data
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}

impl<T, I: Into<T>> From<(String, I)> for Named<T> {
    fn from(value: (String, I)) -> Self {
        Self {
            name: value.0,
            data: value.1.into(),
        }
    }
}

impl<T, F: From<T>> From<Named<T>> for (String, F) {
    fn from(value: Named<T>) -> Self {
        (value.name, F::from(value.data))
    }
}

impl From<LightMeshData> for LightMesh {
    fn from(value: LightMeshData) -> Self {
        Self {
            mesh_type: value.mesh_type,
            credits: value.credits,
            parts: value.parts
                .into_iter()
                .map(Into::into)
                .collect(),
            placements: value.mesh
                .into_iter()
                .map(Into::into)
                .collect(),
            textures: value.textures
                .into_iter()
                .map(Into::into)
                .collect(),
            data: value.data
                .into_iter()
                .map(Into::into)
                .collect(),
            cull: value.cull,
            do_bloom: value.bloom_pass,
            do_mirroring: value.mirror_pass,
            bloomfog_style: value.bloomfog_style,
            do_solid: value.solid_pass,
        }
    }
}

impl From<LightMesh> for LightMeshData {
    fn from(value: LightMesh) -> Self {
        Self {
            mesh_format: Default::default(),
            mesh_type: value.mesh_type,
            credits: value.credits,
            parts: value.parts
                .into_iter()
                .map(Into::into)
                .collect(),
            mesh: value.placements
                .into_iter()
                .map(Into::into)
                .collect(),
            textures: value.textures
                .into_iter()
                .map(Into::into)
                .collect(),
            data: value.data
                .into_iter()
                .map(Into::into)
                .collect(),
            cull: value.cull,
            bloom_pass: value.do_bloom,
            mirror_pass: value.do_mirroring,
            solid_pass: value.do_solid,
            bloomfog_style: value.bloomfog_style,
        }
    }
}

#[derive(thiserror::Error, Debug)]
pub enum LightMeshLoadError {
    #[error(transparent)]
    IoError(#[from] std::io::Error),
    #[error(transparent)]
    SerdeError(#[from] serde_json::Error),
}

impl LightMesh {

    fn get_data(&self, id: &str) -> Option<&MaterialData> {
        self.data.iter().find_map(|d| {
            (d.name == id).then(|| &d.data)
        })
    }

    pub fn load(path: &Path) -> Result<Self, LightMeshLoadError> {
        let raw = fs::read_to_string(path)?;
        let raw: LightMeshData = serde_json::from_str(&raw)?;
        Ok(raw.into())
    }

    pub fn resolve_data(&self, id: Option<impl AsRef<str>>) -> Option<&MaterialData> {
        let id = id.as_ref().map(AsRef::as_ref);
        self.get_data(id.unwrap_or("default"))
    }
}

#[cfg(feature = "renaming")]
impl LightMesh {

}
