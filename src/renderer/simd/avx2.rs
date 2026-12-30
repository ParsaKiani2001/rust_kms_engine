use crate::renderer::color::Color;

use std::arch::x86_64::*;

const _: () = assert!(
    std::mem::size_of::<Color>() == 4
);

#[target_feature(enable = "avx2")]
pub(super) unsafe fn fill(
    pixels: &mut [Color],
    color: Color,
) {
    let packed: i32 = bytemuck::cast(color);

    let vector = _mm256_set1_epi32(packed);

    let len = pixels.len();
    let ptr = pixels.as_mut_ptr();

    let mut i = 0usize;

    // 32 pixels per iteration
    while len - i >= 32 {
        // Each store writes 8 pixels inside the slice.
        unsafe {
            _mm256_storeu_si256(
                ptr.add(i).cast::<__m256i>(),
                vector,
            );

            _mm256_storeu_si256(
                ptr.add(i + 8).cast::<__m256i>(),
                vector,
            );

            _mm256_storeu_si256(
                ptr.add(i + 16).cast::<__m256i>(),
                vector,
            );

            _mm256_storeu_si256(
                ptr.add(i + 24).cast::<__m256i>(),
                vector,
            );
        }

        i += 32;
    }

    // Remaining groups of 8 pixels
    while len - i >= 8 {
        unsafe {
            _mm256_storeu_si256(
                ptr.add(i).cast::<__m256i>(),
                vector,
            );
        }

        i += 8;
    }

    // Remaining pixels
    pixels[i..].fill(color);
}