pub mod camera;


#[derive(thiserror::Error, Debug)]
pub enum RenderError {

}


pub struct Renderer {

}

impl Renderer {
    pub fn new() -> Result<Self, RenderError> {

        Ok(Self {

        })
    }
}



