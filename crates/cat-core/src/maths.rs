use std::f32::consts::PI;

pub const PI_F32: f32 = PI;

#[inline]
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
pub fn smooth(x: f32) -> f32 {
    let t = clamp01(x);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn frac(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
pub fn wrap_angle(a: f32) -> f32 {
    let two_pi = 2.0 * PI_F32;
    let mut x = a % two_pi;
    if x > PI_F32 {
        x -= two_pi;
    }
    if x < -PI_F32 {
        x += two_pi;
    }
    x
}

#[inline]
pub fn random_range(a: f64, b: f64) -> f64 {
    use rand::Rng;
    rand::thread_rng().gen_range(a..b)
}
