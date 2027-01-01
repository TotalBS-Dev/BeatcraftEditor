pub mod camera;


#[derive(thiserror::Error, Debug)]
pub enum RenderError {

}

struct PipelineCache {
    format: wgpu::TextureFormat,
    pipelines: ()
}



pub struct Renderer {

}

impl Renderer {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, RenderError> {

        let state = cc.wgpu_render_state.as_ref().expect("eframe must be set up with wgpu");


        Ok(Self {

        })
    }
}



