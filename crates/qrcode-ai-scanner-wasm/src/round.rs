//! The module's own `round`, on `wasm32-unknown-unknown` only.
//!
//! WebAssembly has no instruction that rounds half away from zero
//! (`f64.nearest` rounds half to even), so `f64::round` compiles to a call to
//! the math library's `round` there, and the standard library's version is a
//! general routine. rqrr called `f64::round` twice for every module it sampled,
//! on every candidate grid of every pass, which made that call show up in
//! profiles of a QR Code scan in this module. The scanner's own reader, which
//! replaced it, rounds those with a cast (`whole` in `engine/qr_grids.rs`);
//! the calls that are left are few.
//!
//! This `round` gives the same value for every input with `trunc`, `abs` and
//! `copysign`, which are each one WebAssembly instruction. Native builds round
//! with their platform's instruction or library and are not concerned.
//!
//! Remove this file once every `f64::round` the module calls in a hot path
//! compiles to instructions.

/// `f64::round`, built from `trunc`, `abs` and `copysign`.
///
/// It returns the same value as `f64::round` for every input:
/// - For `|x| < 2^52`, the fraction `x - x.trunc()` is exactly representable,
///   so the comparison with one half is exact, and `t ± 1` is an integer of at
///   most `2^52`, also exact.
/// - For `|x| >= 2^52`, `x` is already an integer: the fraction is zero and
///   `x` comes back.
/// - Signed zeros keep their sign (`-0.3` gives `-0.0`), infinities come back
///   unchanged (`inf - inf` is NaN, which compares false), and NaN stays NaN.
#[cfg(any(test, all(target_arch = "wasm32", target_os = "unknown")))]
fn round_half_away_from_zero(x: f64) -> f64 {
    let t = x.trunc();
    if (x - t).abs() >= 0.5 {
        t + 1.0f64.copysign(x)
    } else {
        t
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod symbols {
    /// C's `round`. The linker prefers this definition to the standard
    /// library's weak one, for every caller in the module.
    #[unsafe(no_mangle)]
    pub extern "C" fn round(x: f64) -> f64 {
        super::round_half_away_from_zero(x)
    }
}

#[cfg(test)]
mod tests {
    use super::round_half_away_from_zero;

    /// The same bits as `f64::round` (any NaN for a NaN).
    fn assert_same_as_round(x: f64) {
        let expected = x.round();
        let actual = round_half_away_from_zero(x);
        if expected.is_nan() {
            assert!(actual.is_nan(), "{x:e} ({:#x})", x.to_bits());
        } else {
            assert_eq!(
                actual.to_bits(),
                expected.to_bits(),
                "{x:e} ({:#x}): got {actual:e}, f64::round gives {expected:e}",
                x.to_bits()
            );
        }
    }

    #[test]
    fn edge_values_round_as_f64_round_does() {
        let two_52 = 4_503_599_627_370_496.0f64;
        let values = [
            0.0,
            -0.0,
            0.3,
            -0.3,
            0.5,
            -0.5,
            0.7,
            -0.7,
            1.5,
            -1.5,
            2.5,
            -2.5,
            0.5 - f64::EPSILON / 4.0,
            -(0.5 - f64::EPSILON / 4.0),
            two_52 - 0.5,
            -(two_52 - 0.5),
            two_52 - 1.5,
            two_52,
            two_52 + 1.0,
            2.0 * two_52,
            f64::MAX,
            f64::MIN,
            f64::MIN_POSITIVE,
            -f64::MIN_POSITIVE,
            f64::from_bits(1),
            f64::from_bits(1 | (1 << 63)),
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NAN,
            -f64::NAN,
            f64::from(i32::MAX) + 0.5,
            f64::from(i32::MIN) - 0.5,
        ];
        for x in values {
            assert_same_as_round(x);
        }
    }

    #[test]
    fn random_values_round_as_f64_round_does() {
        // splitmix64 with a fixed seed: the same values on every run.
        let mut state: u64 = 0x5eed_2026_1205_0001;
        let mut next = move || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        for _ in 0..200_000 {
            let bits = next();
            // Any bit pattern: NaNs, infinities, subnormals and huge values included.
            assert_same_as_round(f64::from_bits(bits));
            // A half integer below 2^28 and its neighbours one unit in the last
            // place away, of both signs: where two roundings could disagree.
            let half = f64::from(u32::try_from(bits >> 44).unwrap_or(0)) * 256.0
                + f64::from(u32::try_from(bits & 0xff).unwrap_or(0))
                + 0.5;
            let above = f64::from_bits(half.to_bits() + 1);
            let below = f64::from_bits(half.to_bits() - 1);
            for x in [half, above, below, -half, -above, -below] {
                assert_same_as_round(x);
            }
            // A value in the range of image coordinates, -10 000 to 10 000.
            let unit = f64::from(u32::try_from(bits >> 32).unwrap_or(0)) / 4_294_967_296.0;
            assert_same_as_round((unit - 0.5) * 20_000.0);
        }
    }
}
