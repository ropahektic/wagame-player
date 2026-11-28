//! WA's fixed-point helpers (16.16): its table square root (0x5B3532 / 0x5B3581, a lookup on
//! 14 mantissa bits, not an exact integer root), ASM__length16 0x5B35EA and FixedDiv. Used by
//! the hand-written map generator (landgen.rs); the game itself runs WA's own.

/// WA's square-root tables (0x699860 / 0x69D860), 2^14 entries each: 256·sqrt(m) for the
/// mantissa m in [0.25, 0.5) and [0.5, 1). Generated: identical to WA's bytes, all 32768.
fn sqrt_tables() -> &'static ([u8; 16384], [u8; 16384]) {
    static T: std::sync::OnceLock<([u8; 16384], [u8; 16384])> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let isqrt = |v: u64| -> u64 {
            let mut r = (v as f64).sqrt() as u64;
            while r * r > v {
                r -= 1;
            }
            while (r + 1) * (r + 1) <= v {
                r += 1;
            }
            r
        };
        let mut a = [0u8; 16384];
        let mut b = [0u8; 16384];
        for i in 0..16384u64 {
            a[i as usize] = (isqrt((16384 + i) << 16) >> 8).min(255) as u8;
            b[i as usize] = (isqrt((16384 + i) << 17) >> 8).min(255) as u8;
        }
        (a, b)
    })
}

/// 0x5B3532: square root of a 32-bit value.
fn wa_sqrt32(v: u32) -> u32 {
    let (a, b) = sqrt_tables();
    if v == 0 {
        return 0;
    }
    let c = 31 - v.leading_zeros() as i32 - 14;
    if c < 0 {
        let s = -c;
        let idx = ((v << s) & 0x3fff) as usize;
        let s1 = s + 1;
        let sh = s1 >> 1;
        if s1 & 1 != 0 { (a[idx] as u32) >> sh } else { (b[idx] as u32) >> sh }
    } else {
        let idx = ((v >> c) & 0x3fff) as usize;
        let sh = c >> 1;
        if c & 1 != 0 { (b[idx] as u32) << sh } else { (a[idx] as u32) << sh }
    }
}

/// 0x5B3581: square root of a 64-bit value.
pub fn wa_sqrt64(v: u64) -> u32 {
    let (a, b) = sqrt_tables();
    let (lo, hi) = (v as u32, (v >> 32) as u32);
    if hi == 0 {
        return wa_sqrt32(lo);
    }
    let c = 31 - hi.leading_zeros() as i32 - 14;
    if c < 0 {
        let s = -c;
        let idx = (((hi << s) | (lo >> (32 - s))) & 0x3fff) as usize;
        let s1 = s + 1;
        let sh = s1 >> 1;
        let t = if s1 & 1 != 0 { a[idx] } else { b[idx] } as u32;
        (t << 16) >> sh
    } else {
        let idx = ((hi >> c) & 0x3fff) as usize;
        let sh = c >> 1;
        let t = if c & 1 != 0 { b[idx] } else { a[idx] } as u32;
        (t << 16) << sh
    }
}

/// `ASM__length16` 0x5B35EA: |(x, y)| of raw Fixed values (signed 64-bit squares).
pub fn wa_length16(x: i32, y: i32) -> u32 {
    let s = (x as i64 * x as i64).wrapping_add(y as i64 * y as i64) as u64;
    wa_sqrt64(s)
}

fn fixed_div(a: i32, b: i32) -> i32 {
    if b == 0 { 0 } else { (((a as i64) << 16) / b as i64) as i32 }
}

/// FixedDiv16_16 (0 for b = 0)
pub fn fixed_div_pub(a: i32, b: i32) -> i32 {
    fixed_div(a, b)
}
