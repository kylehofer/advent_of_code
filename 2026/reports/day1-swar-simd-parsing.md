# Parsing Fixed-Width Integers with SWAR and SIMD

*A case study from Advent of Code 2026, Day 1*

Day 1's input is about 2,000 lines, each holding a number with the same number of digits (3 in the real input, 2 in the test input):

```
794
804
857
...
```

Part 1 needs a count of how often each value appears and keeps a running top 3. These notes cover four ways to turn the ASCII digits into integers, why the first "clever" version ran **4× slower** than the simple loop, and how to write a real SIMD version that handles any width from 1 to 4 digits.

---

## Contents

1. [Results at a glance](#1-results-at-a-glance)
2. [Baseline: one byte at a time](#2-baseline-one-byte-at-a-time)
3. [SWAR: SIMD within a register](#3-swar-simd-within-a-register)
4. [Why the first SWAR version was slow](#4-why-the-first-swar-version-was-slow)
5. [The fix: always load 4 bytes](#5-the-fix-always-load-4-bytes)
6. [Real SIMD with SSSE3](#6-real-simd-with-ssse3)
7. [Making the SIMD version work for any width](#7-making-the-simd-version-work-for-any-width)
8. [Pitfalls found along the way](#8-pitfalls-found-along-the-way)
9. [What applies on the Pico 2 (Cortex-M33)](#9-what-applies-on-the-pico-2-cortex-m33)
10. [Takeaways](#10-takeaways)
11. [Reproducing the numbers](#11-reproducing-the-numbers)
12. [Further reading](#12-further-reading)

---

## 1. Results at a glance

Measured on the real input (2,012 lines of 3 digits). Each number is the best of 50 batches of 200 runs. Setup: AMD Ryzen AI 9 HX PRO 470, rustc 1.96, `-C opt-level=3 -C codegen-units=1`, default `x86-64` target (no `target-cpu=native`).

| Variant | Parse only (sum the numbers) | Full Part 1 (parse + top 3) |
|---|---:|---:|
| Byte at a time (`current * 10 + digit`) | 2.73 µs | 3.28 µs |
| First SWAR attempt (variable-length `copy_from_slice`) | 10.89 µs | 13.93 µs |
| SWAR with a fixed 4-byte load | 1.16 µs | 1.73 µs |
| SSSE3 SIMD, hardcoded to 3 digits | 0.35 µs | 0.77 µs |
| SSSE3 SIMD, any width 1–4 (const generic + `match`) | 0.27 µs | 1.1–1.7 µs (noisy) |

What the table shows:

- The SWAR arithmetic was never the problem. **A single `memcpy` call per line** cost more than everything else.
- Once parsing is fast, the **histogram and top-3 tracking take most of the time**. That part runs one item at a time and SIMD doesn't help with it.

---

## 2. Baseline: one byte at a time

```rust
for &byte in bytes {
    if byte.is_ascii_digit() {
        current = current * 10 + (byte - b'0') as usize;
        has_digits = true;
    } else if byte == b'\n' && has_digits {
        record(current);
        current = 0;
        has_digits = false;
    }
}
```

This is hard to beat by much:

- The branch is perfectly predictable. Every line is "digit, digit, digit, newline".
- `current * 10 + d` compiles to `lea` instructions (`x*10 = (x + x*4) * 2`), which take about 1 cycle each.
- Each multiply-add depends on the previous one, so the chain is serial. For 3 digits that's only 3 steps.

The weakness is that serial chain: one byte per step, each waiting on the last. SWAR and SIMD remove it.

---

## 3. SWAR: SIMD within a register

**SWAR** treats an ordinary 32- or 64-bit integer as a vector of small lanes, here four 8-bit lanes. One `mul` then does several small multiplications at once, *as long as no lane overflows into the next one*.

### 3.1 Loading the digits

Reading `"794\n"` as a little-endian `u32` puts the **first character in the lowest byte**:

```
memory:     '7'   '9'   '4'   '\n'
byte:        0     1     2     3
u32 (LE):  0x0A_34_39_37
```

So the **most significant digit sits in the least significant byte**. All of the arithmetic below depends on this ordering.

### 3.2 ASCII to digit values: `^ 0x3030_3030`

`'0'..='9'` are `0x30..=0x39`, so XOR with `0x30` gives `0..=9` in every byte. XOR is used instead of subtracting because XOR never borrows across byte boundaries. A subtraction would borrow if a byte were smaller than `0x30`, such as `'\n'`.

### 3.3 Right-aligning shorter numbers: `<<= (4 - w) * 8`

To convert a 4-digit number `abcd`, we want the lanes `[a, b, c, d]` in bytes 0..3. A 3-digit number `bcd` should be treated as `0bcd`, so the digits must sit in bytes 1..3 with a zero in byte 0. Shifting the `u32` left by one byte does that. It also pushes the unwanted top byte (the `'\n'`, or the next line's first character) off the end.

```
after XOR:      [7, 9, 4, 0x3A]     ('\n' ^ 0x30 = 0x3A)
after << 8:     [0, 7, 9, 4]        0x3A falls off the top
```

### 3.4 Combining digits: the two-step multiply

**Step 1: combine neighbouring digits into 2-digit values**

```rust
v = v.wrapping_mul(10) + (v >> 8);
```

`v >> 8` moves each byte down one lane, so lane *k* now holds `10·lane[k] + lane[k+1]`:

```
lane:            0        1        2        3
v:              [0,       7,       9,       4]
v*10:           [0,      70,      90,      40]
v>>8:           [7,       9,       4,       0]
sum:            [7,      79,      94,      40]
                 ^^               ^^
                "07"             "94"     <- lanes 0 and 2 hold the pairs we want
```

Each lane is at most `10·9 + 9 = 99`, which is less than 256, so **nothing carries into the next lane**. That check is the whole correctness argument for SWAR. Lanes 1 and 3 hold leftovers we throw away.

**Step 2: combine the two pairs**

```rust
v = ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16;
```

The mask keeps lanes 0 and 2, which now act as two 16-bit lanes: `lo = 7`, `hi = 94`. The multiplier `0x0064_0001` is `1 + (100 << 16)`:

```
(lo + hi<<16) * (1 + 100<<16)
  = lo  +  (100·lo + hi) << 16  +  (100·hi) << 32
                                   ^^^^^^^^^^^^^^ falls off a u32
bits 16..31 = 100·7 + 94 = 794
```

The largest possible result is `100·99 + 99 = 9999`, which fits in 16 bits, so again nothing carries. Two multiplies, one mask and one shift, for any width from 1 to 4.

### 3.5 Why a single multiply can't do 4 digits

A common shortcut multiplies once by `1 + (10<<8) + (100<<16)` = **`0x0064_0A01`** and takes the top byte. That works for **at most 3 digits**, and only if the product is computed in a wider type:

- For 4 digits you'd need a `1000 << 24` term. The partial sums in the lower bytes can reach 999, which carries into the byte you're reading.
- In a `u32`, `>> 24` leaves only 8 bits, so anything above 255 is cut off. This was a real bug in an early version: `794` came out as `794 mod 256 = 26`. The test input had only 2-digit numbers, so the tests didn't catch it.

The two-step version has a lane-size check that passes at every step, so use it.

### 3.6 Validation (optional)

```rust
let check = (v | v.wrapping_add(0x0606_0606)) & 0xF0F0_F0F0;
debug_assert_eq!(check, 0);
```

After the XOR, a real digit byte is `0x00..=0x09`. Adding 6 sends `0x0A..=0x0F` into the high nibble, and any other non-digit byte already has a high-nibble bit set. So **`check == 0` means every lane is a valid digit**. The first version had this test backwards (`check != 0`). Run it on the shifted value, because the raw value still contains the `'\n'` byte. In a hot loop, use `debug_assert!`.

---

## 4. Why the first SWAR version was slow

The first attempt:

```rust
let mut buffer = [0u8; 4];
while start < end_input {
    let end = start + max_size;
    buffer[..max_size].copy_from_slice(&bytes[start..end]);   // <-- here
    let mut value = u32::from_le_bytes(buffer) ^ 0x3030_3030;
    value <<= (4 - max_size) * 8;
    // ... two-step SWAR ...
    start += max_size + 1;
}
```

`max_size` comes from the input at runtime. When the compiler can't see the length of `copy_from_slice`, it can't turn it into a register load. It emits **`call memcpy`**, which showed up in the generated assembly:

```
callq   *memcpy@GOTPCREL(%rip)
```

That's a function call, with a length check and a small-copy branch inside libc, to move **3 bytes**, on every line. It added about 4–5 ns per line, far more than the five or so ALU operations of the SWAR math.

The test that confirmed it was making the width a compile-time constant (`fn parse<const W: usize>`). The copy then compiled to a single load, and parsing dropped from 10.9 µs to 1.1 µs with the SWAR code unchanged.

> **Lesson:** before blaming the arithmetic, check the assembly for calls in the hot loop: `memcpy`, `memset`, panic handlers, allocation. Use `cargo asm`, `--emit asm`, or godbolt.org.

---

## 5. The fix: always load 4 bytes

Every line is `w` digits plus `'\n'`, so reading **4 bytes from the start of a line** is always fine as long as 4 bytes remain. The shift from §3.3 already removes whatever comes after the digits:

| Width | The 4 loaded bytes | Shift | What gets shifted out |
|---|---|---|---|
| 4 | `a b c d` | 0 | nothing |
| 3 | `b c d \n` | 8 | `\n` |
| 2 | `c d \n x` | 16 | `\n` and the next line's first byte |
| 1 | `d \n x y` | 24 | `\n` and two bytes of the next line |

```rust
#[inline(always)]
fn swar4(raw: u32, shift: u32) -> u32 {
    let mut v = (raw ^ 0x3030_3030) << shift;
    v = v.wrapping_mul(10) + (v >> 8);
    ((v & 0x00FF_00FF).wrapping_mul(0x0064_0001)) >> 16
}

let w = memchr(b'\n', bytes).unwrap_or(bytes.len());
let (stride, shift) = (w + 1, ((4 - w) * 8) as u32);

let mut start = 0;
while start + 4 <= bytes.len() {
    // Fixed-size slice -> [u8; 4]: compiles to one unaligned `mov`
    let raw = u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap());
    record(swar4(raw, shift) as usize);
    start += stride;
}
// Last line(s), where fewer than 4 bytes remain: pad into a buffer
while start + w <= bytes.len() {
    let mut buf = [0u8; 4];
    buf[..w].copy_from_slice(&bytes[start..start + w]);
    record(swar4(u32::from_le_bytes(buf), shift) as usize);
    start += stride;
}
```

No compile-time width is needed. The load is always 4 bytes (known at compile time), and only the shift and stride depend on the input. The tail loop handles the last line or two, and the condition `start + w <= len` works whether or not the file ends with `'\n'`.

Tested against the byte-at-a-time version on 1-, 2-, 3- and 4-digit inputs, with and without a trailing newline.

**Result: 13.9 µs → 1.73 µs**, about twice as fast as the byte loop.

A related change: the top-3 list was a `Vec<(u64, u64)>` that always held 3 items. Making it a `[(u64, u64); 3]` removes a heap allocation and lets the compiler drop bounds checks. All the fast numbers above include this change.

---

## 6. Real SIMD with SSSE3

SWAR does about 4 lanes per instruction in a 32-bit register. A 128-bit SSE register holds 16 bytes, which for 3-digit lines is **exactly 4 lines** (`"ddd\n"` × 4). The question was: can each digit be multiplied by its place value in parallel and then summed? x86 has two instructions that do almost exactly that.

### 6.1 The two key instructions

**`pmaddubsw`** (`_mm_maddubs_epi16(a, b)`) multiplies **unsigned bytes** of `a` by **signed bytes** of `b`, then adds adjacent pairs into 16-bit lanes (with saturation):

```
a:      [ a0   a1 | a2   a3 | ... ]   u8
b:      [ b0   b1 | b2   b3 | ... ]   i8
result: [ a0·b0 + a1·b1 | a2·b2 + a3·b3 | ... ]   i16 × 8
```

**`pmaddwd`** (`_mm_madd_epi16(a, b)`) does the same one level up: 16-bit × 16-bit products, adjacent pairs added into **32-bit** lanes.

```
a:      [ a0   a1 | a2   a3 | ... ]   i16
b:      [ b0   b1 | b2   b3 | ... ]   i16
result: [ a0·b0 + a1·b1 | a2·b2 + a3·b3 | ... ]   i32 × 4
```

Each instruction multiplies every lane by its weight and adds neighbouring pairs. Two of them in a row reduce 4 bytes to one 32-bit number.

### 6.2 Hardcoded 3-digit version

```rust
let v = _mm_loadu_si128(chunk.as_ptr() as *const __m128i);      // "794\n804\n857\n..."
let d = _mm_sub_epi8(v, _mm_set1_epi8(b'0' as i8));              // digit values
let w = _mm_setr_epi8(100,10,1,0, 100,10,1,0, 100,10,1,0, 100,10,1,0);
let p = _mm_maddubs_epi16(d, w);       // per line: [100a + 10b,  c + 0]
let n = _mm_madd_epi16(p, _mm_set1_epi16(1));                    // per line: 100a + 10b + c
```

For one line:

```
bytes:        '7'   '9'   '4'   '\n'
- '0':         7     9     4    junk
× weights:   100    10     1     0          <- the '\n' gets weight 0
maddubs:     [  700 + 90  |   4 + 0  ]  =  [790, 4]
madd ×[1,1]: [      790 + 4          ]  =  794
```

`100` fits in an `i8`, so this works. Then store the 4 lanes and record each one. **0.35 µs** to parse the whole file.

### 6.3 Calling `#[target_feature]` functions

SSSE3 is not part of the baseline `x86_64` target, so the function needs:

```rust
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn parse_simd(bytes: &[u8]) { /* intrinsics */ }
```

It's `unsafe` because calling it on a CPU without SSSE3 is undefined behaviour. For production code, check once at runtime:

```rust
if is_x86_feature_detected!("ssse3") {
    unsafe { parse_simd(bytes) }
} else {
    parse_swar(bytes)
}
```

Or build with `-C target-cpu=native` (or `-C target-feature=+ssse3`) to enable it for the whole program. In practice every x86-64 CPU from the last ~15 years has SSSE3, but the check is what makes the code correct.

In edition 2024, the intrinsics inside an `unsafe fn` must also be wrapped in an `unsafe { }` block (lint `unsafe_op_in_unsafe_fn`).

---

## 7. Making the SIMD version work for any width

The weights `100,10,1,0` only work when every line is exactly 4 bytes. For widths 1–4, two things change.

### 7.1 Use a shuffle to line up the lanes

**`pshufb`** (`_mm_shuffle_epi8(v, mask)`) builds a new register where output byte *i* = `v[mask[i]]`. **If `mask[i]` has its top bit set (`0x80`), output byte *i* is 0.** This lets us:

- put line *k* into 4-byte lane *k*, wherever it starts in the input, and
- fill the unused high-order digits with zeros, which act as leading zeros.

For width `W` and stride `s = W + 1`, lane *k*, byte *j*:

```rust
let mut m = [0x80u8; 16];
for k in 0..per {
    for j in (4 - W)..4 {
        m[k * 4 + j] = (k * s + j - (4 - W)) as u8;
    }
}
```

Example, `W = 2` (`"57\n12\n33\n..."`, stride 3):

```
input bytes:  5  7 \n  1  2 \n  3  3 \n  9  9 \n ...
index:        0  1  2  3  4  5  6  7  8  9 10 11
mask:        [80 80 00 01 | 80 80 03 04 | 80 80 06 07 | 80 80 09 0A]
result:      [ 0  0  5  7 |  0  0  1  2 |  0  0  3  3 |  0  0  9  9]
```

**Subtract `'0'` before the shuffle, not after.** The `0x80` positions write 0. Subtracting afterwards would turn those zeros into `-48`.

### 7.2 Use the same weights for every width

With every lane now a right-aligned 4-digit value `abcd`, we'd want weights `1000,100,10,1`. But `1000` doesn't fit in an `i8`. Split the multiply the same way the SWAR version does (§3.4):

```rust
let w8  = _mm_setr_epi8(10,1,10,1, 10,1,10,1, 10,1,10,1, 10,1,10,1);
let w16 = _mm_setr_epi16(100,1, 100,1, 100,1, 100,1);

let x = _mm_madd_epi16(_mm_maddubs_epi16(g, w8), w16);
//            maddubs: [10a + b, 10c + d]     (each ≤ 99, no saturation)
//            madd:    100·(10a + b) + (10c + d)  =  abcd
```

The scalar SWAR and the SIMD version end up with the same structure: combine pairs, then combine the halves. SIMD just does it for 4 lines at once.

### 7.3 Lines per load

A 16-byte load holds `16 / (W + 1)` complete lines, capped at 4 output lanes:

| W | Stride | Lines per 16-byte load |
|---|---|---|
| 1 | 2 | 4 (8 lines would fit, but there are only 4 lanes) |
| 2 | 3 | 4 |
| 3 | 4 | 4 |
| 4 | 5 | 3 (lane 3 unused) |

### 7.4 Width as a const generic

The first version took `w` as a runtime value. It was correct but ran **4× slower** (1.64 µs parse vs 0.27 µs). With `per` and `s` unknown at compile time, the inner loop over `[..per]` can't be unrolled, and every step pays for a runtime length and bounds checks.

The fix: write the kernel generic over `const W: usize`, then **branch on the width once** at the top:

```rust
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "ssse3")]
unsafe fn for_each_number_w<const W: usize>(bytes: &[u8], mut f: impl FnMut(usize)) {
    use std::arch::x86_64::*;
    const { assert!(W >= 1 && W <= 4) };
    let s = W + 1;
    let per = const { if 16 / (W + 1) < 4 { 16 / (W + 1) } else { 4 } };

    let mut m = [0x80u8; 16];
    for k in 0..per { for j in (4 - W)..4 { m[k * 4 + j] = (k * s + j - (4 - W)) as u8; } }
    let mask = _mm_loadu_si128(m.as_ptr() as *const __m128i);
    let zero = _mm_set1_epi8(b'0' as i8);
    let w8   = _mm_setr_epi8(10,1,10,1, 10,1,10,1, 10,1,10,1, 10,1,10,1);
    let w16  = _mm_setr_epi16(100,1, 100,1, 100,1, 100,1);

    let kernel = |p: *const u8| -> [u32; 4] {
        let v = _mm_sub_epi8(_mm_loadu_si128(p as *const __m128i), zero);
        let g = _mm_shuffle_epi8(v, mask);
        let x = _mm_madd_epi16(_mm_maddubs_epi16(g, w8), w16);
        let mut a = [0u32; 4];
        _mm_storeu_si128(a.as_mut_ptr() as *mut __m128i, x);
        a
    };

    let mut start = 0;
    while start + 16 <= bytes.len() {
        for &x in &kernel(bytes.as_ptr().add(start))[..per] { f(x as usize); }
        start += per * s;
    }

    // Tail (< 16 bytes left): copy into a zero-padded buffer, run the same kernel
    let rest = &bytes[start..];
    let mut lines = (rest.len() + 1) / s;        // with or without a trailing '\n'
    let mut buf = [0u8; 32];
    buf[..rest.len()].copy_from_slice(rest);
    let mut off = 0;
    while lines > 0 {
        let n = lines.min(per);
        for &x in &kernel(buf.as_ptr().add(off))[..n] { f(x as usize); }
        lines -= n;
        off += n * s;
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
```

This pattern is common in SIMD code: **pick the specialised version at runtime, once, outside the hot loop.** Each `W` gets its own fully optimised copy of the loop.

Notes on the tail:

- The buffer is 32 bytes because with `W = 1` up to 15 leftover bytes may need more than one kernel call, and each call reads a full 16 bytes from `off`.
- `(rest.len() + 1) / s` counts complete lines whether or not the final `'\n'` is present.
- The callback `f` is a generic `impl FnMut`, so it gets inlined. An early draft passed `&mut dyn FnMut` and paid for an indirect call per number.

### 7.5 Verification

The width-generic version was tested with random inputs: widths 1–4, 1 to 39 lines (which covers every tail length for every width), with and without a trailing newline. Each result was compared with `str::parse` for parsing, and with the original byte loop for full Part 1 on inputs that end in a newline. No mismatches.

---

## 8. Pitfalls found along the way

| Pitfall | Symptom | Fix |
|---|---|---|
| Variable-length `copy_from_slice` in a hot loop | `call memcpy` per item, 10× slower | Load a fixed-size `[u8; N]` and mask or shift off the extra bytes |
| Single-multiply magic `0x0064_0A01` with a `u32` result | Values over 255 wrapped (`794 → 26`) | Two-step multiply, or compute in `u64` (3 digits at most) |
| Using the 3-digit magic number for 4 digits | Carries from lower lanes corrupt the result | Two-step multiply |
| Digit check written as `check != 0` | Panics on valid input | Valid digits give `check == 0` |
| Validating before shifting | The `'\n'` byte fails the check | Validate the shifted value |
| Subtracting `'0'` after `pshufb` | Zero-filled lanes become −48 | Subtract before the shuffle |
| Weight `1000` in `pmaddubsw` | Doesn't fit in `i8` | Split into `[10,1]` then `[100,1]` |
| Runtime width in the SIMD loop | Correct but 4× slower | Const generic + `match` dispatch |
| `&mut dyn FnMut` callback | Indirect call per number | `impl FnMut` (static dispatch) |
| Tests only on the small example | Bugs that only show up on 3-digit input | Test every width, every tail length, with and without a trailing newline |

---

## 9. What applies on the Pico 2 (Cortex-M33)

This repo also runs on an RP2350 (Cortex-M33). Not everything above carries over:

- **`std::arch::x86_64` doesn't exist there.** Wrap the SIMD path in `#[cfg(target_arch = "x86_64")]` and fall back to scalar SWAR elsewhere.
- **The M33 has no 128-bit vector unit.** Its DSP extension has 32-bit "packed" instructions: `SMLAD` (two 16×16 multiply-accumulates), `UADD8`/`USUB8` (four byte adds), `UXTB16`. There's no 8-bit multiply-add like `pmaddubsw`, so on this chip the SWAR version already is the SIMD version.
- **Unaligned 32-bit loads (`LDR`) are allowed on the M33**, so the "always load 4 bytes" fix applies unchanged. It probably matters even more there, because a `memcpy` call costs more cycles relative to a 150 MHz core's arithmetic.
- The M33's 32-bit `MUL` is single-cycle, so the two-step SWAR (two multiplies, a mask, a few shifts and adds) is cheap.

---

## 10. Takeaways

1. **Measure each part separately.** The parse-only benchmarks showed the problem was in parsing and not in the tracking code. Later they showed the reverse: tracking becomes the bottleneck once parsing is fast.
2. **Read the assembly when a "faster" version is slower.** One `call` in a tight loop can cost more than all the arithmetic around it.
3. **Fixed-size loads, variable shifts.** Let the input decide the *shift and stride*, never the *load size*.
4. **Check that no lane can overflow at every step.** SWAR and `pmaddubsw` are only correct if no lane can overflow or saturate. Write down the maximum value at each step (99, 9999).
5. **Split large weights into stages.** `10/1` then `100/1` reaches 4 digits with small lanes. Going further, `10000/1` in 32-bit lanes reaches 8 digits, the classic 8-digit SWAR parse.
6. **Choose the specialised version once, outside the loop.** Const generics plus one `match` give you a separately optimised loop for each case at no runtime cost.
7. **SIMD speeds up the part that can run in parallel.** The histogram update is inherently one-at-a-time, so it limits how much faster the whole thing can get (0.27 µs parse inside a 0.77–1.7 µs total).

---

## 11. Reproducing the numbers

The benchmark and test programs are in [`day1-simd-harness/`](day1-simd-harness/):

- `b.rs` has every scalar and SWAR variant plus the hardcoded 3-digit SIMD version.
- `g.rs` has the width-generic SIMD version and the randomised correctness tests (it `include!`s `common.rs`).

Run them from the harness directory:

```sh
cd reports/day1-simd-harness
rustc --edition 2024 -C opt-level=3 -C codegen-units=1 b.rs -o /tmp/b && /tmp/b ../../src/bin/day1/input
rustc --edition 2024 -C opt-level=3 -C codegen-units=1 g.rs -o /tmp/g && /tmp/g ../../src/bin/day1/input

# Look for memcpy calls in hot loops:
rustc --edition 2024 -C opt-level=3 --emit asm b.rs -o /tmp/b.s && grep -n memcpy /tmp/b.s
```

Expect some run-to-run noise in the sub-microsecond numbers, especially in the full Part 1 for the any-width version.

---

## 12. Further reading

- Daniel Lemire, *"SWAR explained: parsing eight digits"*: https://lemire.me/blog/2022/01/21/swar-explained-parsing-eight-digits/
- Kholdstare, *"Faster Integer Parsing"* (scalar → SWAR → SIMD, with the same `maddubs`/`madd` trick): https://kholdstare.github.io/technical/2020/05/26/faster-integer-parsing.html
- Intel Intrinsics Guide (search `_mm_maddubs_epi16`, `_mm_madd_epi16`, `_mm_shuffle_epi8`): https://www.intel.com/content/www/us/en/docs/intrinsics-guide/index.html
- Rust `core::arch::x86_64` docs: https://doc.rust-lang.org/core/arch/x86_64/index.html
- Rust's portable SIMD (`std::simd`, nightly), which lets you write lane-wise code without platform intrinsics.
- *simdjson* (Langdale & Lemire): a full-scale example of these techniques, including shuffle tables and number parsing.
