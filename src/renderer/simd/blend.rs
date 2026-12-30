use crate::renderer::color::Color;

use super::{detect, SimdBackend};

use std::sync::OnceLock;

static ENABLED: OnceLock<bool> = OnceLock::new();

pub fn enabled() -> bool {
    *ENABLED.get_or_init(|| {
        detect() == SimdBackend::Avx2
            && std::env::var_os("KMS_SCALAR_ALPHA").is_none()
    })
}

#[inline]
pub fn blend_opaque(
    pixels: &mut [Color],
    source: Color,
) {
    if source.a == 0 {
        return;
    }

    if source.a == 255 {
        pixels.fill(source);
        return;
    }

    #[cfg(target_arch = "x86_64")]
    if pixels.len() >= 16 && enabled() {
        // AVX2 support checked by enabled().
        unsafe {
            blend_avx2(pixels, source);
        }

        return;
    }

    blend_scalar(pixels, source);
}

#[inline]
fn blend_scalar(
    pixels: &mut [Color],
    source: Color,
) {
    let a = source.a as u32;
    let inv = 255 - a;

    for dst in pixels {
        dst.r = (
            (source.r as u32 * a
                + dst.r as u32 * inv
                + 127) / 255
        ) as u8;

        dst.g = (
            (source.g as u32 * a
                + dst.g as u32 * inv
                + 127) / 255
        ) as u8;

        dst.b = (
            (source.b as u32 * a
                + dst.b as u32 * inv
                + 127) / 255
        ) as u8;

        dst.a = 255;
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn blend_avx2(
    pixels: &mut [Color],
    source: Color,
) {
    use std::arch::x86_64::*;

    let alpha = source.a as i16;

    let source_opaque = Color::new(
        source.r,
        source.g,
        source.b,
        255,
    );

    let packed: i32 =
        bytemuck::cast(source_opaque);

    let src = _mm256_set1_epi32(packed);

    let zero = _mm256_setzero_si256();

    let a = _mm256_set1_epi16(alpha);
    let inv = _mm256_set1_epi16(255 - alpha);

    let rounding = _mm256_set1_epi16(128);
    let multiplier = _mm256_set1_epi16(257);

    let src_lo = _mm256_mullo_epi16(
        _mm256_unpacklo_epi8(src, zero),
        a,
    );

    let src_hi = _mm256_mullo_epi16(
        _mm256_unpackhi_epi8(src, zero),
        a,
    );

    let mut chunks = pixels.chunks_exact_mut(8);

    for chunk in &mut chunks {
        let ptr = chunk.as_mut_ptr().cast::<__m256i>();

        // The chunk contains exactly 8 four-byte pixels.
        let dst = unsafe {
            _mm256_loadu_si256(ptr)
        };

        let dst_lo = _mm256_unpacklo_epi8(
            dst,
            zero,
        );

        let dst_hi = _mm256_unpackhi_epi8(
            dst,
            zero,
        );

        let sum_lo = _mm256_add_epi16(
            src_lo,
            _mm256_mullo_epi16(dst_lo, inv),
        );

        let sum_hi = _mm256_add_epi16(
            src_hi,
            _mm256_mullo_epi16(dst_hi, inv),
        );

        let result_lo = _mm256_mulhi_epu16(
            _mm256_add_epi16(sum_lo, rounding),
            multiplier,
        );

        let result_hi = _mm256_mulhi_epu16(
            _mm256_add_epi16(sum_hi, rounding),
            multiplier,
        );

        let result = _mm256_packus_epi16(
            result_lo,
            result_hi,
        );

        unsafe {
            _mm256_storeu_si256(ptr, result);
        }
    }

    blend_scalar(chunks.into_remainder(), source);
}

const _: () = assert!(
    std::mem::size_of::<Color>() == 4
);