use std::hint::black_box;
use std::time::Instant;

#[inline(always)]
fn track(numbers: &mut [u64], largest: &mut [(u64,u64);3], smallest: &mut u64, current: usize) {
    numbers[current] += 1;
    let count = numbers[current];
    let last = current as u64;
    if count > *smallest {
        if let Some(index) = largest.iter().position(|&x| x.1 == last) {
            largest[index] = (count, last);
            if index > 0 && largest[index - 1].0 < count { largest.swap(index, index - 1); }
        } else if let Some(index) = largest.iter().position(|&x| x.0 < count) {
            if index < 2 { largest[index..3].rotate_right(1); }
            largest[index] = (count, last);
        }
        *smallest = largest[2].0;
    }
}

// The user's old part1 (Vec-based tracking, as written)
fn old(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let max_size = memchr_nl(bytes);
    let mut numbers: Vec<u64> = vec![0; 10_usize.pow(max_size as u32)];
    let mut largest_array: Vec<(u64, u64)> = vec![(u64::MIN, 0); 3];
    let mut smallest = 0u64; let mut current = 0usize; let mut has = false;
    for &byte in bytes {
        if byte.is_ascii_digit() { current = current * 10 + (byte - b'0') as usize; has = true; }
        else if byte == b'\n' && has {
            numbers[current] += 1; let count = numbers[current]; let last = current as u64;
            if count > smallest {
                let index = largest_array.iter().position(|&x| x.1 == last);
                if let Some(index) = index { largest_array[index] = (count, last);
                    if index > 0 && largest_array[index - 1].0 < count { largest_array.swap(index, index - 1); }
                } else if let Some(index) = largest_array.iter().position(|&x| x.0 < count) {
                    if index < 2 { largest_array[index..3].rotate_right(1); }
                    largest_array[index] = (count, last);
                }
                smallest = largest_array[2].0;
            }
            current = 0; has = false;
        }
    }
    largest_array.into_iter().fold(1, |a, e| a * e.1)
}

// The user's current SWAR part1
fn swar_cur(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let max_size = memchr_nl(bytes);
    let mut numbers: Vec<u64> = vec![0; 10_usize.pow(max_size as u32)];
    let mut largest_array: Vec<(u64, u64)> = vec![(u64::MIN, 0); 3];
    let mut smallest = 0u64;
    let mut start = 0; let end_input = bytes.len(); let mut buffer = [0u8; 4];
    while start < end_input {
        let end = start + max_size;
        buffer[..max_size].copy_from_slice(&bytes[start..end]);
        let mut value = u32::from_le_bytes(buffer) ^ 0x3030_3030;
        value <<= (4 - max_size) * 8;
        let check = (value | value.wrapping_add(0x0606_0606)) & 0xF0F0_F0F0;
        assert!(check == 0);
        value = value.wrapping_mul(10) + (value >> 8);
        value = ((value & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16;
        start += max_size + 1;
        let index = value as usize;
        numbers[index] += 1; let count = numbers[index]; let last = index as u64;
        if count > smallest {
            let index = largest_array.iter().position(|&x| x.1 == last);
            if let Some(index) = index { largest_array[index] = (count, last);
                if index > 0 && largest_array[index - 1].0 < count { largest_array.swap(index, index - 1); }
            } else if let Some(index) = largest_array.iter().position(|&x| x.0 < count) {
                if index < 2 { largest_array[index..3].rotate_right(1); }
                largest_array[index] = (count, last);
            }
            smallest = largest_array[2].0;
        }
    }
    largest_array.into_iter().fold(1, |a, e| a * e.1)
}

// SWAR, fixed 4-byte load per line (line + '\n' is 4 bytes; mask/shift away the newline), array tracking
fn swar_fast(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let w = memchr_nl(bytes);
    let stride = w + 1;
    let shift = ((4 - w) * 8) as u32;
    let mut numbers = vec![0u64; 10_usize.pow(w as u32)];
    let mut largest = [(0u64, 0u64); 3]; let mut smallest = 0;
    let mut chunks = bytes.chunks_exact(stride);
    let mut buf = [b'0'; 4];
    for line in &mut chunks {
        buf[..w].copy_from_slice(&line[..w]);
        let mut v = u32::from_le_bytes(buf) ^ 0x3030_3030;
        v <<= shift;
        debug_assert!((v | v.wrapping_add(0x0606_0606)) & 0xF0F0_F0F0 == 0);
        v = v.wrapping_mul(10) + (v >> 8);
        v = ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16;
        track(&mut numbers, &mut largest, &mut smallest, v as usize);
    }
    largest.iter().fold(1, |a, e| a * e.1)
}

// Specialised for width 3: hard-coded, plain arithmetic
fn w3_scalar(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let mut numbers = vec![0u64; 1000];
    let mut largest = [(0u64, 0u64); 3]; let mut smallest = 0;
    for l in bytes.chunks_exact(4) {
        let v = (l[0] - b'0') as usize * 100 + (l[1] - b'0') as usize * 10 + (l[2] - b'0') as usize;
        track(&mut numbers, &mut largest, &mut smallest, v);
    }
    largest.iter().fold(1, |a, e| a * e.1)
}

// Parse-only variants: just sum the numbers, to isolate parse cost
fn parse_old(input: &str) -> u64 {
    let mut s = 0u64; let mut c = 0u64;
    for &b in input.as_bytes() { if b.is_ascii_digit() { c = c*10 + (b-b'0') as u64 } else if b == b'\n' { s += c; c = 0; } }
    s
}
fn parse_swar_cur(input: &str) -> u64 {
    let bytes = input.as_bytes(); let max_size = memchr_nl(bytes);
    let mut s = 0u64; let mut start = 0; let mut buffer = [0u8; 4];
    while start < bytes.len() {
        buffer[..max_size].copy_from_slice(&bytes[start..start+max_size]);
        let mut v = u32::from_le_bytes(buffer) ^ 0x3030_3030; v <<= (4 - max_size) * 8;
        assert!((v | v.wrapping_add(0x0606_0606)) & 0xF0F0_F0F0 == 0);
        v = v.wrapping_mul(10) + (v >> 8); v = ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16;
        s += v as u64; start += max_size + 1;
    }
    s
}
fn parse_swar_fast(input: &str) -> u64 {
    let bytes = input.as_bytes(); let w = memchr_nl(bytes); let shift = ((4 - w) * 8) as u32;
    let mut s = 0u64; let mut buf = [b'0'; 4];
    for line in bytes.chunks_exact(w + 1) {
        buf[..w].copy_from_slice(&line[..w]);
        let mut v = u32::from_le_bytes(buf) ^ 0x3030_3030; v <<= shift;
        v = v.wrapping_mul(10) + (v >> 8); v = ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16;
        s += v as u64;
    }
    s
}

fn memchr_nl(b: &[u8]) -> usize { b.iter().position(|&c| c == b'\n').unwrap_or(b.len()) }

fn bench(name: &str, f: fn(&str) -> u64, input: &str) {
    let r = f(input);
    let mut best = f64::MAX;
    for _ in 0..50 { let t = Instant::now(); for _ in 0..200 { black_box(f(black_box(input))); } best = best.min(t.elapsed().as_secs_f64() / 200.0); }
    println!("{name:16} {:7.2} us   -> {r}", best * 1e6);
}

fn main() {
    let input = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    bench("old", old, &input);
    bench("swar_cur", swar_cur, &input);
    bench("swar_fast", swar_fast, &input);
    bench("w3_scalar", w3_scalar, &input);
    bench("parse_old", parse_old, &input);
    bench("parse_swar_cur", parse_swar_cur, &input);
    bench("parse_swar_fast", parse_swar_fast, &input);
    main2(&input);
    main3(&input);
    main4(&input);
}

// Fixed-size copy: the compiler knows W, so no memcpy call
fn parse_swar_const<const W: usize>(input: &str) -> u64 {
    let bytes = input.as_bytes(); let shift = ((4 - W) * 8) as u32;
    let mut s = 0u64;
    for line in bytes.chunks_exact(W + 1) {
        let mut buf = [b'0'; 4];
        buf[..W].copy_from_slice(&line[..W]);
        let mut v = u32::from_le_bytes(buf) ^ 0x3030_3030; v <<= shift;
        v = v.wrapping_mul(10) + (v >> 8); v = ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16;
        s += v as u64;
    }
    s
}
// Load all 4 bytes (digits + '\n') with one u32 read; shift the '\n' out the top
fn parse_swar_load4(input: &str) -> u64 {
    let bytes = input.as_bytes(); let w = memchr_nl(bytes);
    let lo = ((4 - w) * 8) as u32;
    let mut s = 0u64;
    for line in bytes.chunks_exact(w + 1) {
        // w+1 == 4 for this input; general case would need a padded tail
        let raw = u32::from_le_bytes(line[..4].try_into().unwrap());
        let mut v = (raw ^ 0x3030_3030) << lo; // with w=3 the '\n' is byte 3 -> shifted out
        v = v.wrapping_mul(10) + (v >> 8); v = ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16;
        s += v as u64;
    }
    s
}
fn main2(input: &str) {
    bench("parse_swar_const", parse_swar_const::<3>, input);
    bench("parse_swar_load4", parse_swar_load4, input);
}

#[inline(always)]
fn swar4(raw: u32, shift: u32) -> u32 {
    let mut v = (raw ^ 0x3030_3030) << shift;
    v = v.wrapping_mul(10) + (v >> 8);
    ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16
}
// Full part1: one unaligned u32 load per line, any width 1..=4, padded tail
pub fn part1_new(input: &str) -> u64 {
    let bytes = input.as_bytes();
    let w = memchr_nl(bytes);
    let stride = w + 1;
    let shift = ((4 - w) * 8) as u32;
    let mut numbers = vec![0u64; 10_usize.pow(w as u32)];
    let mut largest = [(0u64, 0u64); 3]; let mut smallest = 0;
    let mut start = 0;
    while start + 4 <= bytes.len() {
        let raw = u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap());
        track(&mut numbers, &mut largest, &mut smallest, swar4(raw, shift) as usize);
        start += stride;
    }
    while start + w <= bytes.len() { // last line(s) where 4 bytes aren't available
        let mut buf = [0u8; 4];
        buf[..w].copy_from_slice(&bytes[start..start + w]);
        track(&mut numbers, &mut largest, &mut smallest, swar4(u32::from_le_bytes(buf), shift) as usize);
        start += stride;
    }
    largest.iter().fold(1, |a, e| a * e.1)
}
fn main3(input: &str) {
    bench("part1_new", part1_new, input);
    for t in ["57\n12\n57\n12\n33\n57\n33\n", "57\n12\n57\n12\n33\n57\n33", "5\n1\n5\n2\n3\n5\n3\n3\n1\n", "1234\n0042\n1234\n0042\n0007\n9999\n9999\n9999\n"] {
        println!("  {:?} new={} old={}", t, part1_new(t), old(t));
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn simd_numbers_w3(bytes: &[u8], out: &mut Vec<u32>) {
    use std::arch::x86_64::*;
    // 16 bytes = 4 lines of "ddd\n"
    let zero = _mm_set1_epi8(b'0' as i8);
    // per line: weights 100, 10, 1, 0 (newline byte gets weight 0)
    let w8 = _mm_setr_epi8(100,10,1,0, 100,10,1,0, 100,10,1,0, 100,10,1,0);
    let ones = _mm_set1_epi16(1);
    let mut chunks = bytes.chunks_exact(16);
    for c in &mut chunks {
        let v = _mm_loadu_si128(c.as_ptr() as *const __m128i);
        let d = _mm_sub_epi8(v, zero);              // digits 0..9 ('\n' becomes junk, weighted 0)
        let p = _mm_maddubs_epi16(d, w8);           // [100a+10b, c+0] per line (i16 pairs)
        let n = _mm_madd_epi16(p, ones);            // add the pair -> one i32 per line
        let mut a = [0u32; 4];
        _mm_storeu_si128(a.as_mut_ptr() as *mut __m128i, n);
        out.extend_from_slice(&a);
    }
    for l in chunks.remainder().chunks_exact(4) {
        out.push((l[0]-b'0') as u32*100 + (l[1]-b'0') as u32*10 + (l[2]-b'0') as u32);
    }
}
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn simd_part1_inner(bytes: &[u8]) -> u64 {
    use std::arch::x86_64::*;
    let zero = _mm_set1_epi8(b'0' as i8);
    let w8 = _mm_setr_epi8(100,10,1,0, 100,10,1,0, 100,10,1,0, 100,10,1,0);
    let ones = _mm_set1_epi16(1);
    let mut numbers = vec![0u64; 1000];
    let mut largest = [(0u64, 0u64); 3]; let mut smallest = 0;
    let mut chunks = bytes.chunks_exact(16);
    for c in &mut chunks {
        let v = _mm_loadu_si128(c.as_ptr() as *const __m128i);
        let n = _mm_madd_epi16(_mm_maddubs_epi16(_mm_sub_epi8(v, zero), w8), ones);
        let mut a = [0u32; 4];
        _mm_storeu_si128(a.as_mut_ptr() as *mut __m128i, n);
        for x in a { track(&mut numbers, &mut largest, &mut smallest, x as usize); }
    }
    for l in chunks.remainder().chunks_exact(4) {
        let x = (l[0]-b'0') as usize*100 + (l[1]-b'0') as usize*10 + (l[2]-b'0') as usize;
        track(&mut numbers, &mut largest, &mut smallest, x);
    }
    largest.iter().fold(1, |a, e| a * e.1)
}
fn simd_part1(input: &str) -> u64 { unsafe { simd_part1_inner(input.as_bytes()) } }
fn simd_parse(input: &str) -> u64 {
    let mut v = Vec::with_capacity(input.len() / 4);
    unsafe { simd_numbers_w3(input.as_bytes(), &mut v) };
    v.iter().map(|&x| x as u64).sum()
}
fn main4(input: &str) {
    bench("simd_parse", simd_parse, input);
    bench("simd_part1", simd_part1, input);
}
