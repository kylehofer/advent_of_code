//! * Puts `memory.x` where cortex-m-rt's `link.x` can find it (Pico builds).
//! * Generates the list of days for the criterion benchmarks, so a new
//!   `src/bin/dayN` is benchmarked without editing benches/benchmarks.rs.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn main() {
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());

    std::fs::copy("memory.x", out.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");

    write_bench_days(&manifest_dir.join("src/bin"), &out.join("bench_days.rs"));
    println!("cargo:rerun-if-changed=src/bin");
    println!("cargo:rerun-if-changed=build.rs");
}

fn write_bench_days(bin_dir: &Path, dest: &Path) {
    let mut days: Vec<u32> = std::fs::read_dir(bin_dir)
        .unwrap()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let day = entry.file_name().to_str()?.strip_prefix("day")?.parse().ok()?;
            entry.path().join("main.rs").is_file().then_some(day)
        })
        .collect();
    days.sort();

    let mut code = String::new();
    for day in &days {
        let main_rs = bin_dir.join(format!("day{day}/main.rs"));
        writeln!(
            code,
            "#[path = {path:?}]\nmod day{day};\nfn day{day}(crit: &mut Criterion) {{\n    \
             benchmark(crit, \"day{day}\", day{day}::INPUT, day{day}::part1, day{day}::part2);\n}}\n",
            path = main_rs.display().to_string(),
        )
        .unwrap();
    }
    if days.is_empty() {
        // No days yet: an empty group keeps the bench compiling.
        code.push_str("fn no_days(_: &mut Criterion) {}\ncriterion_group!(benches, no_days);\n");
    } else {
        let names: Vec<String> = days.iter().map(|d| format!("day{d}")).collect();
        writeln!(code, "criterion_group!(benches, {});", names.join(", ")).unwrap();
    }
    std::fs::write(dest, code).unwrap();
}
