#![feature(portable_simd)]
use std::{fs::File, io::Read, ops::Sub, time::Instant};

mod search;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::options().read(true).open("file.txt")?;

    let mut buffer = Vec::with_capacity(500*1024*1024);
    let read_bytes = file.read_to_end(&mut buffer)?;
    let buffer1 = buffer.clone();
    println!("read {} bytes", read_bytes);
    let needle = 0x5A; // Z

    let start_time = Instant::now();
    let naive_count = search::ascii_search_single_naive(buffer, needle);
    let naive_time = start_time.elapsed().as_nanos() as i64;

    let start_time = Instant::now();
    let simd_count = search::ascii_search_single_simd(buffer1, needle);
    let simd_time = start_time.elapsed().as_nanos() as i64;

    assert_eq!(naive_count, simd_count);

    println!("naive time:\t{}ns", naive_time);
    println!("simd time:\t{}ns", simd_time);
    println!("simd speedup:\t{}x", simd_time as f64 / naive_time as f64);
    Ok(())
}
