use std::hint::black_box;
use std::time::Instant;
include!("common.rs");

/// SSSE3 parse for any fixed width 1..=4. Calls `f` with each number in order.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn for_each_number_w<const W: usize>(bytes: &[u8], mut f: impl FnMut(usize)) {
    use std::arch::x86_64::*;
    let w = W;
    let s = W + 1;                      // stride: digits + '\n'
    let per = const { if 16 / (W + 1) < 4 { 16 / (W + 1) } else { 4 } };         // lines per 16-byte load: w=1..3 -> 4, w=4 -> 3
    // Shuffle mask: lane k byte j <- line k digit (j - (4-w)), right-aligned; 0x80 -> 0 (leading zero)
    let mut m = [0x80u8; 16];
    for k in 0..per { for j in (4 - w)..4 { m[k * 4 + j] = (k * s + j - (4 - w)) as u8; } }
    let mask = _mm_loadu_si128(m.as_ptr() as *const __m128i);
    let zero = _mm_set1_epi8(b'0' as i8);
    let w8 = _mm_setr_epi8(10,1,10,1, 10,1,10,1, 10,1,10,1, 10,1,10,1);
    let w16 = _mm_setr_epi16(100,1, 100,1, 100,1, 100,1);

    let kernel = |p: *const u8| -> [u32; 4] {
        let v = _mm_sub_epi8(_mm_loadu_si128(p as *const __m128i), zero); // subtract first, so 0x80 lanes stay 0
        let g = _mm_shuffle_epi8(v, mask);           // line k -> 4-byte lane k, right-aligned
        let x = _mm_madd_epi16(_mm_maddubs_epi16(g, w8), w16); // 100*(10a+b) + (10c+d)
        let mut a = [0u32; 4];
        _mm_storeu_si128(a.as_mut_ptr() as *mut __m128i, x);
        a
    };

    let mut start = 0;
    while start + 16 <= bytes.len() {
        for &x in &kernel(bytes.as_ptr().add(start))[..per] { f(x as usize); }
        start += per * s;
    }
    // Tail (< 16 bytes): copy into a padded buffer and run the same kernel
    let rest = &bytes[start..];
    let mut lines = (rest.len() + 1) / s;  // works with or without a trailing '\n'
    let mut buf = [0u8; 32];
    buf[..rest.len()].copy_from_slice(rest);
    let mut off = 0;
    while lines > 0 {
        let n = lines.min(per);
        for &x in &kernel(buf.as_ptr().add(off))[..n] { f(x as usize); }
        lines -= n; off += n * s;
    }
}

#[cfg(target_arch = "x86_64")]
unsafe fn for_each_number(bytes: &[u8], w: usize, f: impl FnMut(usize)) {
    match w {
        1 => for_each_number_w::<1>(bytes, f),
        2 => for_each_number_w::<2>(bytes, f),
        3 => for_each_number_w::<3>(bytes, f),
        4 => for_each_number_w::<4>(bytes, f),
        _ => panic!("width {w} not supported"),
    }
}

fn simd_any(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let w = memchr_nl(bytes);
    let mut numbers = vec![0u64; 10_usize.pow(w as u32)];
    let mut largest = [(0u64, 0u64); 3]; let mut smallest = 0;
    unsafe { for_each_number(bytes, w, |n| track(&mut numbers, &mut largest, &mut smallest, n)) };
    largest.iter().fold(1, |a, e| a * e.1)
}
fn simd_any_sum(input: &str) -> u64 {
    let bytes = input.as_bytes(); let mut s = 0u64;
    unsafe { for_each_number(bytes, memchr_nl(bytes), |n| s += n as u64) };
    s
}
fn naive_sum(input: &str) -> u64 { input.lines().map(|l| l.parse::<u64>().unwrap()).sum() }

fn main() {
    let input = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    bench("simd_any", simd_any, &input);
    bench("simd_any_sum", simd_any_sum, &input);
    // correctness across widths, lengths (tail handling), with/without trailing newline
    let mut seed = 12345u64; let mut fails = 0;
    for w in 1..=4usize { for n in 0..40usize { for nl in [true, false] {
        let mut t = String::new();
        for i in 0..n { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let v = (seed >> 33) % 10u64.pow(w as u32); t += &format!("{:0w$}", v, w = w);
            if i + 1 < n || nl { t.push('\n'); } }
        if n == 0 { continue; }
        let (a, b) = (simd_any_sum(&t), naive_sum(&t));
        if a != b { fails += 1; println!("FAIL w={w} n={n} nl={nl}: {a} vs {b}"); }
        if n >= 3 && nl { let (a, b) = (simd_any(&t), old(&t)); if a != b { fails += 1; println!("FAIL part1 w={w} n={n}: {a} vs {b}"); } }
    }}}
    println!("correctness failures: {fails}");
}
