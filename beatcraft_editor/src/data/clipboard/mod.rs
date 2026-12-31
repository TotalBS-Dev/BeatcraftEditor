//! Clipboard implementation goals:
//!
//! multiple channels of clipboard,
//! i.e.
//! user can copy a position, a rotation, and a scale
//! and then go paste those in other places without
//! having to re-copy the source value
//!
//!

use std::any::{Any, TypeId};
use ahash::HashMap;

#[derive(Default)]
pub struct Clipboard {
    values: HashMap<TypeId, Box<dyn Any + Send + Sync>>,
}

impl Clipboard {
    pub fn new() -> Self {
        Self::default()
    }

    /// It is best to use thin wrapper types for best usage.
    /// i.e.
    /// `struct Position(Vec3);`
    /// is better than a plain `Vec3` because then you can also have
    /// `struct Scale(Vec3);`
    /// stored at the same time.
    pub fn set<T: Any + Send + Sync>(&mut self, value: T) {
        let id = TypeId::of::<T>();
        self.values.insert(id, Box::new(value));
    }
    
    pub fn get<T: Any + Send + Sync>(&self) -> Option<&T> {
        let id = TypeId::of::<T>();
        self.values.get(&id)?
            .downcast_ref()
    }
}
