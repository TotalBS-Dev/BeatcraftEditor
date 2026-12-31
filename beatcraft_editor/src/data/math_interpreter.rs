use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt::Debug;
use std::iter::Peekable;
use std::sync::LazyLock;
use glam::{Vec2, Vec3, Vec3A, Vec4};
use indexmap::IndexMap;
use regex::{Matches, Regex};
use crate::data::DB_LOGIC;

pub trait MapIndexable {
    fn get(&self, key: &str) -> Option<&f64>;
    fn get_mut(&mut self, key: &str) -> Option<&mut f64>;
    fn insert(&mut self, key: String, val: f64);
}

impl MapIndexable for HashMap<String, f64> {
    fn get(&self, key: &str) -> Option<&f64> {
        HashMap::get(self, key)
    }
    fn get_mut(&mut self, key: &str) -> Option<&mut f64> {
        HashMap::get_mut(self, key)
    }
    fn insert(&mut self, key: String, val: f64) {
        HashMap::insert(self, key, val);
    }
}

impl MapIndexable for IndexMap<String, f64> {
    fn get(&self, key: &str) -> Option<&f64> {
        IndexMap::get(self, key)
    }
    fn get_mut(&mut self, key: &str) -> Option<&mut f64> {
        IndexMap::get_mut(self, key)
    }
    fn insert(&mut self, key: String, val: f64) {
        IndexMap::insert(self, key, val);
    }
}

impl MapIndexable for ahash::HashMap<String, f64> {
    fn get(&self, key: &str) -> Option<&f64> {
        HashMap::get(self, key)
    }
    fn get_mut(&mut self, key: &str) -> Option<&mut f64> {
        HashMap::get_mut(self, key)
    }
    fn insert(&mut self, key: String, val: f64) {
        HashMap::insert(self, key, val);
    }
    
}


#[derive(Copy, Clone, Default, Debug, PartialEq)]
pub enum NamingScheme<'a> {
    /// elements are `t`, `t1`, ...
    Time,
    /// elements are `dx`, `dy`, `dz`, `dw`, `d4`, ...
    Delta,
    /// elements are `x`, `y`, `z`, `w,`, `p4`, ...
    #[default]
    Vector,
    /// with names `["a", "b", "c", "d"]`:
    /// elements are `a`, `b`, `c`, `d`, `a1`, `b1`, `c1`, `d1`, ...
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

pub mod component {
    pub const T: usize = 0;

    pub const X: usize = 0;
    pub const Y: usize = 1;
    pub const Z: usize = 2;
    pub const W: usize = 3;

}

fn format_number(value: f64, decimals: usize) -> String {
    let mut text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
    }
    if text == "-0" { "0".into() } else { text }
}

pub trait MathUnit {
    type Value: MathValue;
    fn iter(&self) -> impl Iterator<Item = &Self::Value>;
    fn iter_mut(&mut self) -> impl Iterator<Item = &mut Self::Value>;
    fn set_from_expr<'a>(&mut self, expr: &str, names: NamingScheme<'a>, component: usize) -> bool {
        let mut map = ahash::HashMap::default();
        let mut ok = true;
        for value in self.iter_mut() {
            map.clear();
            names.set_map(&mut map, value.iter_components());

            let Some(target) = value.iter_components_mut().nth(component) else {
                ok = false;
                continue;
            };
            match eval(expr, &mut map) {
                Some(result) if result.is_finite() => *target = MathNumber::from_f64(result),
                _ => ok = false,
            }
        }
        ok
    }
    /// Summary of one component, sized to roughly `max_chars`.
    fn display(&self, names: NamingScheme<'_>, component: usize, decimals: usize, max_chars: usize) -> String {
        let limit = (max_chars / 3).max(2);

        let values: Vec<String> = self
            .iter()
            .filter_map(|v| v.iter_components().nth(component))
            .take(limit + 1)
            .map(|n| format_number(n.to_f64(), decimals))
            .collect();

        match values.as_slice() {
            [] => return "\u{2014}".into(),
            [only] => return only.clone(),
            _ => {}
        }

        let name = names.name(component);
        if values.len() > limit {
            return name.into_owned();
        }
        if values.iter().all(|v| *v == values[0]) {
            return format!("{}...", values[0]);
        }

        // Add values while they fit, leaving room for ", ...]".
        let mut text = format!("{name} [{}", values[0]);
        for (i, value) in values.iter().enumerate().skip(1) {
            let reserve = if i + 1 == values.len() { 1 } else { 6 };
            if text.chars().count() + 2 + value.len() + reserve > max_chars {
                text.push_str(", ...");
                break;
            }
            text.push_str(", ");
            text.push_str(value);
        }
        text.push(']');
        text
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
    )*};
}


base_num!(std::convert::identity => f32, f64);
base_num!(f64::round => u8, u16, u32, u64, usize, i8, i16, i32, i64, isize);

impl MathValue for Vec2 {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().iter_mut()
    }
}

impl MathValue for Vec3 {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().iter_mut()
    }
}

impl MathValue for Vec3A {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().iter_mut()
    }
}

impl MathValue for Vec4 {
    type Number = f32;
    fn iter_components(&self) -> impl Iterator<Item=&Self::Number> {
        self.as_ref().iter()
    }
    fn iter_components_mut(&mut self) -> impl Iterator<Item=&mut Self::Number> {
        self.as_mut().iter_mut()
    }
}

impl<T: MathValue> MathUnit for T {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        [self].into_iter()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        [self].into_iter()
    }
}

impl<T: MathValue> MathUnit for [T] {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        self.iter()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        self.iter_mut()
    }
}

impl<T: MathValue, const N: usize> MathUnit for [T; N] {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        self.as_slice().iter()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        self.as_mut_slice().iter_mut()
    }
}

impl<T: MathValue> MathUnit for Vec<T> {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        self.as_slice().iter()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        self.as_mut_slice().iter_mut()
    }
}

impl<K, T: MathValue, R> MathUnit for HashMap<K, T, R> {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        self.values()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        self.values_mut()
    }
}

impl<K, T: MathValue> MathUnit for IndexMap<K, T> {
    type Value = T;
    fn iter(&self) -> impl Iterator<Item=&Self::Value> {
        self.values()
    }
    fn iter_mut(&mut self) -> impl Iterator<Item=&mut Self::Value> {
        self.values_mut()
    }
}

/// Available expression syntax:
/// ```markdown
/// Numbers: 0, 1., 2.5
/// Operators: +, -, *, /, %
/// Negatives: -x, -4
/// Variables: (requires the names to be present in the var_table)
/// - x
/// - y
/// - z * x
/// Assignment:
/// - x = 3        (output = 3 too)
/// - (x = 3) + 2  (output = 5, x is set to 3 in the var_table)
/// Constants: pi, e
/// Functions:
/// - cos(x)
/// - sin(x)
/// - tan(x)
/// - sqrt(x)
/// - pow(x, e)  : x to the power of e
/// - sign(x)    : returns -1 or 1
/// - abs(x)     : |x|
/// - floor(x)   : rounds down towards -INFINITY
/// - ceil(x)    : rounds up towards +INFINITY
/// - ln(x)      : natural logarithm
/// - radians(x) : treats the input as degrees, converting it to radians
/// - degrees(x) : treats the input as radians, converting it to degrees
/// ```
pub fn eval<M>(expr: &str, var_table: &mut M) -> Option<f64>
where
    M: MapIndexable + Debug,
{
    tracing::debug!(target: DB_LOGIC, "Evaluating expression: {expr}");
    eval_inner(expr, var_table)
}

static TOKENS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\d*\.\d+|\d+\.\d*|\d+|\w+|\S").unwrap());

pub fn eval_inner(expr: &str, var_table: &mut impl MapIndexable) -> Option<f64> {

    let mut tokens = TOKENS.find_iter(expr).peekable();

    tracing::debug!(target: DB_LOGIC, "Evaluating expression from tokens");
    let res = eval_expr(&mut tokens, var_table)?;
    if tokens.next().is_some() || res.is_nan() {
        None
    } else {
        Some(res)
    }
}

type PeekMatch<'a> = Peekable<Matches<'a, 'a>>;

fn eval_expr(
    tokens: &mut PeekMatch<'_>,
    vars: &mut impl MapIndexable,
) -> Option<f64> {
    let span = tracing::debug_span!("eval-expr");
    let _guard = span.enter();
    let mut left = eval_term(tokens, vars)?;
    while let Some(token) = tokens.peek() {
        match token.as_str() {
            "+" => {
                left += {
                    tokens.next();
                    tracing::debug!(target: DB_LOGIC, "ADD");
                    eval_term(tokens, vars)?
                }
            }
            "-" => {
                left -= {
                    tokens.next();
                    tracing::debug!(target: DB_LOGIC, "SUBTRACT");
                    eval_term(tokens, vars)?
                }
            }
            _ => break,
        }
    }
    tracing::debug!(target: DB_LOGIC, "Result: {}", left);
    Some(left)
}

fn eval_term(
    tokens: &mut PeekMatch<'_>,
    vars: &mut impl MapIndexable,
) -> Option<f64> {
    let span = tracing::debug_span!("eval-term");
    let _guard = span.enter();
    let mut left = eval_factor(tokens, vars)?;
    while let Some(token) = tokens.peek() {
        match token.as_str() {
            "*" => {
                left *= {
                    tokens.next();
                    tracing::debug!(target: DB_LOGIC, "MULTIPLY");
                    eval_factor(tokens, vars)?
                }
            }
            "/" => {
                left /= {
                    tokens.next();
                    tracing::debug!(target: DB_LOGIC, "DIVIDE");
                    eval_factor(tokens, vars)?
                }
            }
            "%" => {
                left %= {
                    tokens.next();
                    tracing::debug!(target: DB_LOGIC, "MODULUS");
                    eval_factor(tokens, vars)?
                }
            }
            _ => break,
        }
    }
    tracing::debug!(target: DB_LOGIC, "Result: {}", left);
    Some(left)
}

fn eval_factor(
    tokens: &mut PeekMatch<'_>,
    vars: &mut impl MapIndexable,
) -> Option<f64> {
    let span = tracing::debug_span!("eval-factor");
    let _guard = span.enter();
    if let Some(token) = tokens.peek() {
        let tk = token.as_str();
        if tk.starts_with(|c: char| c.is_ascii_digit() || c == '.')
            && let Ok(val) = tk.parse::<f64>() {
            tokens.next();
            tracing::debug!(target: DB_LOGIC, "Value: {}", val);
            return Some(val);
        }

        match tk {
            "-" => {
                tokens.next()?;
                let span = tracing::debug_span!("NEGATE");
                let _guard = span.enter();
                Some(-eval_factor(tokens, vars)?)
            }
            "pi" => {
                tokens.next()?;
                tracing::debug!("Constant: pi");
                Some(std::f64::consts::PI)
            }
            "e" => {
                tokens.next()?;
                tracing::debug!("Constant: e");
                Some(std::f64::consts::E)
            }

            "cos" => eval_fn(unary(f64::cos), tokens, vars),
            "sin" => eval_fn(unary(f64::sin), tokens, vars),
            "tan" => eval_fn(unary(f64::tan), tokens, vars),
            "sqrt" => eval_fn(unary(f64::sqrt), tokens, vars),
            "sign" => eval_fn(unary(f64::signum), tokens, vars),
            "abs" => eval_fn(unary(f64::abs), tokens, vars),
            "floor" => eval_fn(unary(f64::floor), tokens, vars),
            "ceil" => eval_fn(unary(f64::ceil), tokens, vars),
            "ln" => eval_fn(unary(f64::ln), tokens, vars),
            "radians" => eval_fn(unary(f64::to_radians), tokens, vars),
            "degrees" => eval_fn(unary(f64::to_degrees), tokens, vars),
            "pow" => eval_fn(
                |args| match args {
                    [x, y] => Some(x.powf(*y)),
                    _ => None,
                },
                tokens,
                vars,
            ),

            "(" => {
                let _ = tokens.next()?;

                let exp = eval_expr(tokens, vars)?;

                if let Some(t) = tokens.next()
                    && t.as_str() == ")"
                {
                    Some(exp)
                } else {
                    None
                }
            }

            _ => {
                let token = tokens.next()?;
                let tk = token.as_str().to_string();

                if !tk.starts_with(|c: char| c.is_alphabetic() || c == '_') {
                    return None;
                }

                if let Some(next) = tokens.peek()
                    && next.as_str() == "="
                {
                    tokens.next();
                    let assign = eval_expr(tokens, vars)?;
                    if let Some(val) = vars.get_mut(&tk) {
                        *val = assign;
                    } else {
                        vars.insert(tk.clone(), assign);
                    }
                }
                vars.get(&tk).copied()
            }
        }
    } else {
        None
    }
}

fn unary(f: fn(f64) -> f64) -> impl Fn(&[f64]) -> Option<f64> {
    move |args| match args {
        [x] => Some(f(*x)),
        _ => None,
    }
}

fn eval_fn<'h>(
    func: impl Fn(&[f64]) -> Option<f64>,
    tokens: &mut PeekMatch<'h>,
    vars: &mut impl MapIndexable,
) -> Option<f64> {
    let name = tokens.next()?;
    let name = name.as_str();
    let span = tracing::debug_span!("eval-fn");
    let _guard = span.enter();
    tracing::debug!(target: DB_LOGIC, "evaluating function '{}'", name);

    if let Some(t) = tokens.peek()
        && t.as_str() == "("
    {
        tokens.next()?;

        let mut args = vec![eval_expr(tokens, vars)?];

        while let Some(t) = tokens.peek()
            && t.as_str() == ","
        {
            tokens.next()?;
            args.push(eval_expr(tokens, vars)?)
        }


        if let Some(t) = tokens.next()
            && t.as_str() == ")"
        {
            func(&args)
        } else {
            None
        }
    } else {
        None
    }
}


#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::f64::consts::PI;
    use glam::{Vec2, Vec3, Vec4};
    use indexmap::IndexMap;
    use super::{eval_inner, MathUnit, NamingScheme};

    #[test]
    fn test_plain_values() {
        let mut v1 = 1.;
        let mut v2 = Vec2::new(0., 1.);
        let mut v3 = Vec3::new(0., 1., 2.);

        let res = v1.set_from_expr("x + 2", NamingScheme::Vector, 0);
        assert!(res, "x + 2 failed");
        assert_eq!(v1, 3., "x + 2 failed");

        let res = v2.set_from_expr("x + 3", NamingScheme::Vector, 0);
        assert!(res, "x + 3 failed");
        let res = v2.set_from_expr("y / 3", NamingScheme::Vector, 1);
        assert!(res, "y / 3 failed");
        assert_eq!(v2, Vec2::new(3., 1./3.), "x+3, y/3 failed");

        let res = v3.set_from_expr("x - 5", NamingScheme::Vector, 0);
        assert!(res, "x - 5 failed");
        let res = v3.set_from_expr("sin(y)", NamingScheme::Vector, 1);
        assert!(res, "sin(y) failed");
        let res = v3.set_from_expr("(-x + 3)", NamingScheme::Vector, 2);
        assert!(res, "(-x + 3) failed");
        assert_eq!(v3, Vec3::new(-5., 1f32.sin(), 8.), "x-5, sin(y), (-x+3) failed");

    }

    #[test]
    fn test_arrays() {
        let mut vals = vec![Vec3::ZERO; 50];
        let mut vals_n = [Vec4::new(0., 1., -5., 82.); 50];

        vals.set_from_expr("x + 2", NamingScheme::Vector, 0);
        vals.set_from_expr("x * x", NamingScheme::Vector, 1);
        vals.set_from_expr("2*x + (y / 4.)", NamingScheme::Vector, 2);


        vals_n.set_from_expr("15", NamingScheme::Vector, 0);
        vals_n.set_from_expr("sin(pi)", NamingScheme::Vector, 1);
        vals_n.set_from_expr("x * y + 3", NamingScheme::Vector, 2);
        vals_n.set_from_expr("x*y + y*z", NamingScheme::Vector, 3);

        assert_eq!(vals[0], Vec3::new(2., 4., 5.), "Array math failed");
        assert!(vals.windows(2).all(|w| w[0] == w[1]), "Array elements do not all match");

        assert_eq!(
            vals_n[0],
            Vec4::new(
                15.,
                PI.sin() as f32,
                15. * (PI.sin() as f32) + 3.,
                15.*(PI.sin() as f32) + (PI.sin() as f32)*(15. * (PI.sin() as f32) + 3.)
            ),
            "Array N math failed"
        );
        assert!(vals_n.windows(2).all(|w| w[0] == w[1]), "Array N elements do not all match");

    }

    fn check(expr: &str, expected: f64) {
        let mut vars = HashMap::<String, f64>::new();
        let result = eval_inner(expr, &mut vars);
        assert!(
            result.is_some_and(|r| (r - expected).abs() < 1e-9),
            "{expr}: expected {expected}, got {result:?}"
        );
    }

    #[test]
    fn test_operators_and_constants() {
        for (expr, expected) in [
            ("2 + 3 * 4", 14.),
            ("(2 + 3) * 4", 20.),
            ("10 - 4 - 3", 3.),
            ("8 / 4 / 2", 1.),
            ("7 % 4", 3.),
            ("-3 + 5", 2.),
            ("--2", 2.),
            (".5 + 1.", 1.5),
            ("pi", PI),
            ("e", std::f64::consts::E),
        ] {
            check(expr, expected);
        }
    }

    #[test]
    fn test_functions() {
        for (expr, expected) in [
            ("cos(0)", 1.),
            ("sin(pi / 2)", 1.),
            ("tan(0)", 0.),
            ("sqrt(9)", 3.),
            ("pow(2, 3)", 8.),
            ("sign(-4)", -1.),
            ("abs(-4)", 4.),
            ("floor(-1.5)", -2.),
            ("ceil(-1.5)", -1.),
            ("ln(e)", 1.),
            ("radians(180)", PI),
            ("degrees(pi)", 180.),
        ] {
            check(expr, expected);
        }
    }

    #[test]
    fn test_invalid_expressions() {
        let mut vars = HashMap::<String, f64>::new();
        for expr in [
            "", "2 +", "(1", "1)", "2 3", "2x", "foo", "1 $+ 2", "2 ^ 3", "sin 1", "sin()",
            "sin(1, 2)", "pow(2)", "sqrt(-1)", "ln(-1)", "inf", "nan", "* = 3",
        ] {
            assert_eq!(eval_inner(expr, &mut vars), None, "{expr:?} should fail");
        }
    }

    #[test]
    fn test_assignment() {
        let mut vars = HashMap::<String, f64>::new();
        assert_eq!(eval_inner("x = 3", &mut vars), Some(3.));
        assert_eq!(eval_inner("(x = 4) + 2", &mut vars), Some(6.));
        assert_eq!(vars["x"], 4.);
    }

    #[test]
    fn test_naming_schemes() {
        assert_eq!(NamingScheme::Time.name(0), "t");
        assert_eq!(NamingScheme::Time.name(2), "t2");
        assert_eq!(NamingScheme::Delta.name(4), "d4");
        assert_eq!(NamingScheme::Vector.name(4), "p4");

        let names = NamingScheme::NamedVector(["a", "b", "c", "d"]);
        assert_eq!(names.name(5), "b1");

        let mut v = Vec2::new(2., 3.);
        assert!(v.set_from_expr("a + b", names, 0));
        assert_eq!(v, Vec2::new(5., 3.));
    }

    #[test]
    fn test_integers_round_and_saturate() {
        let mut v = 10u8;
        assert!(v.set_from_expr("x / 4", NamingScheme::Vector, 0));
        assert_eq!(v, 3);
        assert!(v.set_from_expr("x - 100", NamingScheme::Vector, 0));
        assert_eq!(v, 0);
        assert!(v.set_from_expr("1000", NamingScheme::Vector, 0));
        assert_eq!(v, 255);
    }

    #[test]
    fn test_failures_leave_values_alone() {
        let mut v = Vec2::ONE;
        assert!(!v.set_from_expr("x / 0", NamingScheme::Vector, 0));
        assert!(!v.set_from_expr("nope", NamingScheme::Vector, 0));
        assert!(!v.set_from_expr("5", NamingScheme::Vector, 2));
        assert_eq!(v, Vec2::ONE);
    }

    #[test]
    fn test_maps() {
        let mut hash = HashMap::from([("a", Vec2::ONE)]);
        assert!(hash.set_from_expr("x + 1", NamingScheme::Vector, 0));
        assert_eq!(hash["a"], Vec2::new(2., 1.));

        let mut index = IndexMap::<&str, f32>::from([("a", 1.), ("b", 2.)]);
        assert!(index.set_from_expr("x * 10", NamingScheme::Vector, 0));
        assert_eq!((index["a"], index["b"]), (10., 20.));
    }


}
