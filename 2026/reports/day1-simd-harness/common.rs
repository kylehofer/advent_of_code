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
fn memchr_nl(b: &[u8]) -> usize { b.iter().position(|&c| c == b'\n').unwrap_or(b.len()) }
fn bench(name: &str, f: fn(&str) -> u64, input: &str) {
    let r = f(input);
    let mut best = f64::MAX;
    for _ in 0..50 { let t = Instant::now(); for _ in 0..200 { black_box(f(black_box(input))); } best = best.min(t.elapsed().as_secs_f64() / 200.0); }
    println!("{name:16} {:7.2} us   -> {r}", best * 1e6);
}
