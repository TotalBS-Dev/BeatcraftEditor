pub mod math_values;
pub mod float;

use std::borrow::Cow;
use ahash::HashMap;
use glam::{Quat, Vec2, Vec3, Vec3A, Vec4};
use crate::data::math_interpreter::{eval, MapIndexable};

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum NamingScheme<'a> {
    Time,
    Delta,
    Vector,
    NamedVector([&'a str; 4]),
}

impl<'a> NamingScheme<'a> {
    pub fn name(&self, index: usize) -> Cow<'a, str> {
        Cow::Borrowed(match self {
            Self::Time => match index {
                0 => "t",
                _ => return Cow::Owned(format!("t{index}")),
            },
            Self::Delta => match index {
                0 => "dx",
                1 => "dy",
                2 => "dz",
                3 => "dw",
                _ => return Cow::Owned(format!("d{index}")),
            }
            Self::Vector => match index {
                0 => "x",
                1 => "y",
                2 => "z",
                3 => "w",
                _ => return Cow::Owned(format!("p{index}")),
            }
            Self::NamedVector(names) => match index {
                0..4 => names[index],
                _ => return Cow::Owned(format!("{}{}", names[index % 4], index / 4)),
            }
        })
    }

    pub fn set_map<'b, I: Iterator<Item = &'b N>, N: 'b + MathNumber>(&self, map: &mut impl MapIndexable, vals: I) {
        for (i, val) in vals.enumerate() {
            let s = self.name(i).to_string();
            map.insert(s, val.to_f64());
        }
    }
}

pub trait MathNumber: Copy {
    fn to_f64(self) -> f64;
    fn from_f64(f: f64) -> Self;
}

pub trait MathValue {
    type Number: MathNumber;
    fn iter_components(&self) -> impl Iterator<Item = &Self::Number>;
    fn iter_components_mut(&mut self) -> impl Iterator<Item = &mut Self::Number>;
}

pub trait MathUnit {
    type Value: MathValue;
    fn iter(&self) -> impl Iterator<Item = &Self::Value>;
    fn iter_mut(&mut self) -> impl Iterator<Item = &mut Self::Value>;
    fn set_from_expr<'a>(&mut self, expr: &str, names: NamingScheme<'a>) {
        let mut map = HashMap::default();
        for v in self.iter_mut() {
            map.clear();
            names.set_map(&mut map, v.iter_components());
            for comp in v.iter_components_mut() {
                if let Some(res) = eval(expr, &mut map) {
                    *comp = MathNumber::from_f64(res);
                }
            }
        }
    }
}

macro_rules! base_num {
    ($round:path => $($t:ty),*) => {$(
        impl MathNumber for $t {
            fn to_f64(self) -> f64 { self as _ }
            fn from_f64(f: f64) -> Self { $round(f) as _ }
        }

        impl MathValue for $t {
            type Number = Self;
            fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
                [self].into_iter()
            }
            fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
                [self].into_iter()
            }
        }

        impl MathUnit for $t {
            type Value = Self;
            fn iter(&self) -> impl Iterator<Item=&Self::Value> {
                [self].into_iter()
            }
            fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
                [self].into_iter()
            }
        }
    )*};
}


base_num!(std::convert::identity => f32, f64);
base_num!(f64::round => u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

impl MathValue for Vec2 {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().into_iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().into_iter()
    }
}

impl MathValue for Vec3 {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().into_iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().into_iter()
    }
}

impl MathValue for Vec3A {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().into_iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().into_iter()
    }
}

impl MathValue for Vec4 {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().into_iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().into_iter()
    }
}


impl<T: MathValue> MathUnit for [T] {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        self.into_iter()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        self.into_iter()
    }
}

impl<T: MathValue> MathUnit for Vec<T> {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        self.into_iter()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        self.into_iter()
    }
}
