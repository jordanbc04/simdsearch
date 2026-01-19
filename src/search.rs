use std::simd::{u8x64, cmp::SimdPartialEq};

pub fn ascii_search_single_naive(buffer: Vec<u8>, needle: u8) -> u32 {
    let mut count = 0;
    for item in buffer.iter() {
        if *item == needle {
            count += 1;
        }
    }

    count
}

pub fn ascii_search_single_simd(buffer: Vec<u8>, needle: u8) -> u32 {
    let mut count = 0;
    let (chunks, remainder) = buffer.as_chunks::<64>();

    for chunk in chunks {
        let vec = u8x64::from_array(*chunk);
        let mask = vec.simd_eq(u8x64::splat(needle));
        count += mask.to_bitmask().count_ones();
    }

    for item in remainder {
        if *item == needle {
            count += 1;
        }
    }

    count
}