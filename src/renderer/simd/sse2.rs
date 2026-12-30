use crate::renderer::color::Color;

use std::arch::x86_64::*;

const _: () = assert!(
    std::mem::size_of::<Color>() == 4
);

#[target_feature(enable = "sse2")]
pub(super) unsafe fn fill(
    pixels: &mut [Color],
    color: Color,
) {
    let packed: i32 = bytemuck::cast(color);

    let vector = _mm_set1_epi32(packed);

    let len = pixels.len();
    let ptr = pixels.as_mut_ptr();

    let mut i = 0usize;

    // 16 pixels per iteration
    while len - i >= 16 {
        unsafe {
            _mm_storeu_si128(
                ptr.add(i).cast::<__m128i>(),
                vector,
            );

            _mm_storeu_si128(
                ptr.add(i + 4).cast::<__m128i>(),
                vector,
            );

            _mm_storeu_si128(
                ptr.add(i + 8).cast::<__m128i>(),
                vector,
            );

            _mm_storeu_si128(
                ptr.add(i + 12).cast::<__m128i>(),
                vector,
            );
        }

        i += 16;
    }

    while len - i >= 4 {
        unsafe {
            _mm_storeu_si128(
                ptr.add(i).cast::<__m128i>(),
                vector,
            );
        }

        i += 4;
    }

    pixels[i..].fill(color);
}