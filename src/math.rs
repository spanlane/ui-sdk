//! Pure-Rust IEEE-754-safe floating-point helpers supporting `#![no_std]`
//! without external math dependencies.
//!
//! When the default `std` feature is enabled, standard library float methods
//! are used directly. Under `#![no_std]`, guarded bit-exact / IEEE-754 helpers
//! preserve `NaN`, `+/-Inf`, `-0.0`, large integers (`|x| >= 2^52` / `2^23`),
//! and half-away-from-zero rounding semantics.

/// IEEE-754 `f64` integer-precision threshold (`2^52`).
/// Any finite `f64` with `|x| >= TWO_POW_52` is already an exact integer.
#[cfg(any(not(feature = "std"), test))]
const TWO_POW_52: f64 = 4_503_599_627_370_496.0;

/// IEEE-754 `f32` integer-precision threshold (`2^23`).
/// Any finite `f32` with `|x| >= TWO_POW_23` is already an exact integer.
#[cfg(any(not(feature = "std"), test))]
const TWO_POW_23: f32 = 8_388_608.0;

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn trunc_f64_pure(x: f64) -> f64 {
    if !x.is_finite() || x.abs() >= TWO_POW_52 || x == 0.0 {
        return x;
    }
    let truncated = (x as i64) as f64;
    if truncated == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        truncated
    }
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn floor_f64_pure(x: f64) -> f64 {
    if !x.is_finite() || x.abs() >= TWO_POW_52 || x == 0.0 {
        return x;
    }
    let t = trunc_f64_pure(x);
    if x < t { t - 1.0 } else { t }
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn ceil_f64_pure(x: f64) -> f64 {
    if !x.is_finite() || x.abs() >= TWO_POW_52 || x == 0.0 {
        return x;
    }
    let t = trunc_f64_pure(x);
    if x > t { t + 1.0 } else { t }
}

/// Half-away-from-zero rounding matching `f64::round` in Rust `std`.
#[inline]
#[cfg(any(not(feature = "std"), test))]
fn round_f64_pure(x: f64) -> f64 {
    if !x.is_finite() || x.abs() >= TWO_POW_52 || x == 0.0 {
        return x;
    }
    let sign = if x.is_sign_negative() { -1.0 } else { 1.0 };
    let abs = x.abs();
    let t = trunc_f64_pure(abs);
    let frac = abs - t;
    let rounded = if frac >= 0.5 { t + 1.0 } else { t };
    if rounded == 0.0 {
        if x.is_sign_negative() { -0.0 } else { 0.0 }
    } else {
        sign * rounded
    }
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn fract_f64_pure(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x.is_infinite() {
        return f64::NAN;
    }
    x - trunc_f64_pure(x)
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn powi_f64_pure(mut base: f64, exp: i32) -> f64 {
    if exp == 0 {
        return 1.0;
    }
    let mut n = exp.unsigned_abs();
    let mut acc = 1.0_f64;
    while n > 0 {
        if (n & 1) == 1 {
            acc *= base;
        }
        n >>= 1;
        if n > 0 {
            base *= base;
        }
    }
    if exp < 0 { 1.0 / acc } else { acc }
}

/// Pure-Rust IEEE-754 square root using Newton-Raphson iterations from an
/// exponent-halved initial seed.
#[inline]
#[cfg(any(not(feature = "std"), test))]
fn sqrt_f64_pure(x: f64) -> f64 {
    if x.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 || x.is_infinite() {
        return x;
    }
    // Scale subnormals into normal range so bit-level seed is accurate.
    let (scaled, post_scale) = if x < 2.225_073_858_507_201_4e-308 {
        (x * 1.801_439_850_948_198_4e16, 7.450_580_596_923_828e-9) // * 2^54, then * 2^-27
    } else {
        (x, 1.0)
    };
    let bits = scaled.to_bits();
    let seed_bits = ((bits >> 1) + (0x3ff0_0000_0000_0000 >> 1)) & 0x7fff_ffff_ffff_ffff;
    let mut g = f64::from_bits(seed_bits);
    // 6 Newton steps converge to full 53-bit IEEE-754 precision.
    for _ in 0..6 {
        g = 0.5 * (g + scaled / g);
    }
    g * post_scale
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn trunc_f32_pure(x: f32) -> f32 {
    if !x.is_finite() || x.abs() >= TWO_POW_23 || x == 0.0 {
        return x;
    }
    let truncated = (x as i32) as f32;
    if truncated == 0.0 && x.is_sign_negative() {
        -0.0
    } else {
        truncated
    }
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn round_f32_pure(x: f32) -> f32 {
    if !x.is_finite() || x.abs() >= TWO_POW_23 || x == 0.0 {
        return x;
    }
    let sign = if x.is_sign_negative() { -1.0_f32 } else { 1.0_f32 };
    let abs = x.abs();
    let t = trunc_f32_pure(abs);
    let frac = abs - t;
    let rounded = if frac >= 0.5 { t + 1.0 } else { t };
    if rounded == 0.0 {
        if x.is_sign_negative() { -0.0 } else { 0.0 }
    } else {
        sign * rounded
    }
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn floor_f32_pure(x: f32) -> f32 {
    if !x.is_finite() || x.abs() >= TWO_POW_23 || x == 0.0 {
        return x;
    }
    let t = trunc_f32_pure(x);
    if x < t { t - 1.0 } else { t }
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn ceil_f32_pure(x: f32) -> f32 {
    if !x.is_finite() || x.abs() >= TWO_POW_23 || x == 0.0 {
        return x;
    }
    let t = trunc_f32_pure(x);
    if x > t { t + 1.0 } else { t }
}

#[inline]
#[cfg(any(not(feature = "std"), test))]
fn powi_f32_pure(mut base: f32, exp: i32) -> f32 {
    if exp == 0 {
        return 1.0;
    }
    let mut n = exp.unsigned_abs();
    let mut acc = 1.0_f32;
    while n > 0 {
        if (n & 1) == 1 {
            acc *= base;
        }
        n >>= 1;
        if n > 0 {
            base *= base;
        }
    }
    if exp < 0 { 1.0 / acc } else { acc }
}

/// Floor of an `f64`.
#[inline]
pub fn floor_f64(x: f64) -> f64 {
    #[cfg(feature = "std")]
    {
        x.floor()
    }
    #[cfg(not(feature = "std"))]
    {
        floor_f64_pure(x)
    }
}

/// Ceiling of an `f64`.
#[inline]
pub fn ceil_f64(x: f64) -> f64 {
    #[cfg(feature = "std")]
    {
        x.ceil()
    }
    #[cfg(not(feature = "std"))]
    {
        ceil_f64_pure(x)
    }
}

/// Half-away-from-zero rounding of an `f64`.
#[inline]
pub fn round_f64(x: f64) -> f64 {
    #[cfg(feature = "std")]
    {
        x.round()
    }
    #[cfg(not(feature = "std"))]
    {
        round_f64_pure(x)
    }
}

/// Fractional part of an `f64` (`x - trunc(x)`).
#[inline]
pub fn fract_f64(x: f64) -> f64 {
    #[cfg(feature = "std")]
    {
        x.fract()
    }
    #[cfg(not(feature = "std"))]
    {
        fract_f64_pure(x)
    }
}

/// Integer power of an `f64`.
#[inline]
pub fn powi_f64(base: f64, exp: i32) -> f64 {
    #[cfg(feature = "std")]
    {
        base.powi(exp)
    }
    #[cfg(not(feature = "std"))]
    {
        powi_f64_pure(base, exp)
    }
}

/// Square root of an `f64`.
#[inline]
pub fn sqrt_f64(x: f64) -> f64 {
    #[cfg(feature = "std")]
    {
        x.sqrt()
    }
    #[cfg(not(feature = "std"))]
    {
        sqrt_f64_pure(x)
    }
}

/// Floor of an `f32`.
#[inline]
pub fn floor_f32(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.floor()
    }
    #[cfg(not(feature = "std"))]
    {
        floor_f32_pure(x)
    }
}

/// Ceiling of an `f32`.
#[inline]
pub fn ceil_f32(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.ceil()
    }
    #[cfg(not(feature = "std"))]
    {
        ceil_f32_pure(x)
    }
}

/// Half-away-from-zero rounding of an `f32`.
#[inline]
pub fn round_f32(x: f32) -> f32 {
    #[cfg(feature = "std")]
    {
        x.round()
    }
    #[cfg(not(feature = "std"))]
    {
        round_f32_pure(x)
    }
}

/// Integer power of an `f32`.
#[inline]
pub fn powi_f32(base: f32, exp: i32) -> f32 {
    #[cfg(feature = "std")]
    {
        base.powi(exp)
    }
    #[cfg(not(feature = "std"))]
    {
        powi_f32_pure(base, exp)
    }
}

/// Computes `sqrt(x^2 + y^2)` without undue overflow or underflow.
#[inline]
pub fn hypot_f64(x: f64, y: f64) -> f64 {
    #[cfg(feature = "std")]
    {
        x.hypot(y)
    }
    #[cfg(not(feature = "std"))]
    {
        hypot_f64_pure(x, y)
    }
}

#[cfg(any(not(feature = "std"), test))]
fn hypot_f64_pure(x: f64, y: f64) -> f64 {
    let ax = x.abs();
    let ay = y.abs();
    // IEEE 754: hypot(Inf, NaN) == Inf.
    if ax.is_infinite() || ay.is_infinite() {
        return f64::INFINITY;
    }
    if ax.is_nan() || ay.is_nan() {
        return f64::NAN;
    }
    let (hi, lo) = if ax >= ay { (ax, ay) } else { (ay, ax) };
    if hi == 0.0 {
        return 0.0;
    }
    let r = lo / hi;
    hi * sqrt_f64_pure(1.0 + r * r)
}

/// Rounds `value` to the nearest multiple of `step` offset from `min`, guarding
/// against non-finite inputs and subnormal/tiny scientific-notation steps (e.g.
/// `1e-309`) whose decimal scaling factor `10^decimals` would overflow to `Inf`.
pub fn round_value_to_step_f64(value: f64, step: f64, min: f64) -> f64 {
    if !value.is_finite() || !step.is_finite() || !min.is_finite() || step <= 0.0 {
        return value;
    }
    let steps = (value - min) / step;
    if !steps.is_finite() {
        return value;
    }
    let nearest = round_f64(steps) * step + min;
    if !nearest.is_finite() {
        return value;
    }
    // Bypass decimal scaling when `step < 1e-12` so tiny/subnormal steps (e.g.
    // `3e-309`) are never collapsed to `0.0` by a capped 12-place rounding factor.
    if step < 1e-12 {
        return normalize_negative_zero(nearest);
    }
    // Preserve precision of both `step` and `min` (e.g. `step = 0.1`, `min = 0.25`
    // -> `round_value_to_step_f64(0.35, 0.1, 0.25) == 0.35`), capped to 12 places.
    let decimals = decimal_places_capped(step, 12).max(decimal_places_capped(min.abs(), 12));
    if decimals == 0 {
        return normalize_negative_zero(nearest);
    }
    let factor = powi_f64(10.0, decimals as i32);
    let scaled = nearest * factor;
    if !scaled.is_finite() || scaled.abs() >= 4_503_599_627_370_496.0 {
        return normalize_negative_zero(nearest);
    }
    normalize_negative_zero(round_f64(scaled) / factor)
}

#[inline]
fn normalize_negative_zero(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x }
}

fn decimal_places_capped(step: f64, max_decimals: u32) -> u32 {
    if !step.is_finite() || step <= 0.0 {
        return 0;
    }
    let mut decimals = 0u32;
    let mut scaled = step;
    while decimals < max_decimals {
        let rounded = round_f64(scaled);
        if (scaled - rounded).abs() <= 1e-9 * rounded.abs().max(1.0) {
            break;
        }
        let next = scaled * 10.0;
        if !next.is_finite() {
            break;
        }
        scaled = next;
        decimals += 1;
    }
    decimals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_f64_round_floor_ceil_fract_edge_cases() {
        // NaN and infinities propagate cleanly (never saturate to i64::MAX).
        assert!(floor_f64_pure(f64::NAN).is_nan());
        assert!(ceil_f64_pure(f64::NAN).is_nan());
        assert!(round_f64_pure(f64::NAN).is_nan());
        assert!(fract_f64_pure(f64::NAN).is_nan());

        assert_eq!(floor_f64_pure(f64::INFINITY), f64::INFINITY);
        assert_eq!(floor_f64_pure(f64::NEG_INFINITY), f64::NEG_INFINITY);
        assert_eq!(ceil_f64_pure(f64::INFINITY), f64::INFINITY);
        assert_eq!(round_f64_pure(f64::NEG_INFINITY), f64::NEG_INFINITY);
        assert!(fract_f64_pure(f64::INFINITY).is_nan());
        assert!(fract_f64_pure(f64::NEG_INFINITY).is_nan());

        // -0.0 sign preservation.
        assert!(floor_f64_pure(-0.0).is_sign_negative() && floor_f64_pure(-0.0) == 0.0);
        assert!(ceil_f64_pure(-0.0).is_sign_negative() && ceil_f64_pure(-0.0) == 0.0);
        assert!(round_f64_pure(-0.0).is_sign_negative() && round_f64_pure(-0.0) == 0.0);
        assert!(round_f64_pure(-0.4).is_sign_negative() && round_f64_pure(-0.4) == 0.0);

        // Large values |x| >= 2^52 return unchanged without integer cast saturation.
        let large = TWO_POW_52 + 1024.0;
        assert_eq!(floor_f64_pure(large), large);
        assert_eq!(ceil_f64_pure(large), large);
        assert_eq!(round_f64_pure(large), large);
        assert_eq!(round_f64_pure(-large), -large);
        assert_eq!(floor_f64_pure(1e300), 1e300);

        // Half-away-from-zero tie breaking matches std::f64::round.
        assert_eq!(round_f64_pure(0.5), 1.0);
        assert_eq!(round_f64_pure(-0.5), -1.0);
        assert_eq!(round_f64_pure(2.5), 3.0);
        assert_eq!(round_f64_pure(-2.5), -3.0);
        assert_eq!(floor_f64_pure(-1.1), -2.0);
        assert_eq!(ceil_f64_pure(-1.1), -1.0);
        assert!((fract_f64_pure(-1.25) - (-0.25)).abs() < 1e-12);
    }

    #[test]
    fn pure_powi_and_sqrt_accuracy_and_edges() {
        assert_eq!(powi_f64_pure(10.0, 0), 1.0);
        assert_eq!(powi_f64_pure(10.0, 3), 1000.0);
        assert!((powi_f64_pure(10.0, -2) - 0.01).abs() < 1e-15);
        assert!((powi_f64_pure(0.999, 10) - 0.990_044_880_209_748_2).abs() < 1e-12);

        assert!(sqrt_f64_pure(-1.0).is_nan());
        assert!(sqrt_f64_pure(f64::NAN).is_nan());
        assert_eq!(sqrt_f64_pure(0.0), 0.0);
        assert_eq!(sqrt_f64_pure(f64::INFINITY), f64::INFINITY);
        assert!((sqrt_f64_pure(2.0) - core::f64::consts::SQRT_2).abs() < 1e-15);
        assert!((sqrt_f64_pure(1e-310) - 1e-155).abs() < 1e-165);
    }

    #[test]
    fn pure_f32_edge_cases() {
        assert!(round_f32_pure(f32::NAN).is_nan());
        assert_eq!(round_f32_pure(-0.5), -1.0);
        assert_eq!(floor_f32_pure(-1.2), -2.0);
        assert_eq!(ceil_f32_pure(1.2), 2.0);
        assert_eq!(round_f32_pure(TWO_POW_23 + 16.0), TWO_POW_23 + 16.0);
        assert_eq!(powi_f32_pure(2.0, 4), 16.0);
    }

    #[test]
    fn round_value_to_step_handles_scientific_and_subnormal_steps_without_nan() {
        // Normal decimal step cleans up IEEE-754 noise (0.1 + 0.2 = 0.30000000000000004).
        assert_eq!(round_value_to_step_f64(0.30000000000000004, 0.1, 0.0), 0.3);
        // Preserves finer precision from `min` offset (0.25 + 0.1 = 0.35).
        assert_eq!(round_value_to_step_f64(0.35, 0.1, 0.25), 0.35);
        assert_eq!(round_value_to_step_f64(-0.15, 0.1, -0.25), -0.15);
        // Tiny scientific step (1e-8) rounds cleanly.
        let tiny = round_value_to_step_f64(3.4e-8, 1e-8, 0.0);
        assert!((tiny - 3e-8).abs() < 1e-15);
        // Subnormal/extreme step (1e-309) must NOT collapse to 0.0 or overflow to NaN.
        let extreme = round_value_to_step_f64(3e-309, 1e-309, 0.0);
        assert!(extreme.is_finite());
        assert!(!extreme.is_nan());
        assert!(extreme > 0.0);
    }

    #[test]
    fn pure_hypot_f64_accuracy_and_overflow_guards() {
        assert!((hypot_f64_pure(3.0, 4.0) - 5.0).abs() < 1e-15);
        assert!((hypot_f64_pure(-3.0, 4.0) - 5.0).abs() < 1e-15);
        assert_eq!(hypot_f64_pure(0.0, 0.0), 0.0);
        assert_eq!(hypot_f64_pure(f64::INFINITY, f64::NAN), f64::INFINITY);
        assert_eq!(hypot_f64_pure(f64::NAN, f64::NEG_INFINITY), f64::INFINITY);
        assert!(hypot_f64_pure(f64::NAN, 1.0).is_nan());
        // Must not overflow on large values where x*x would be Inf.
        let large = hypot_f64_pure(3e200, 4e200);
        assert!((large - 5e200).abs() / 5e200 < 1e-15);
        // Public wrapper agrees.
        assert!((hypot_f64(3.0, 4.0) - 5.0).abs() < 1e-15);
    }
}
