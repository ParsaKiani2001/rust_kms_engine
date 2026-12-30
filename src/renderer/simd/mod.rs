use super::color::Color;
use std::sync::OnceLock;

#[cfg(target_arch = "x86_64")]
mod avx2;

#[cfg(target_arch = "x86_64")]
mod sse2;

pub mod blend;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimdBackend {
    Default,
    Sse2,
    Avx2,
}

static BACKEND: OnceLock<SimdBackend> =
    OnceLock::new();

static DISABLE_FILL: OnceLock<bool> =
    OnceLock::new();

pub fn detect() -> SimdBackend {
    *BACKEND.get_or_init(|| {
        if std::env::var_os("KMS_DISABLE_SIMD").is_some() {
            return SimdBackend::Default;
        }

        #[cfg(target_arch = "x86_64")]
        {
            if std::is_x86_feature_detected!("avx2") {
                return SimdBackend::Avx2;
            }

            if std::is_x86_feature_detected!("sse2") {
                return SimdBackend::Sse2;
            }
        }

        SimdBackend::Default
    })
}

#[inline]
pub fn fill_enabled() -> bool {
    !*DISABLE_FILL.get_or_init(|| {
        std::env::var_os("KMS_DISABLE_FILL").is_some()
    }) && detect() != SimdBackend::Default
}

pub fn initialize() {
    println!("==============================");

    println!(
        "SIMD Backend : {:?}",
        detect()
    );

    println!(
        "SIMD Fill    : {}",
        if fill_enabled() {
            "Enabled"
        } else {
            "Default"
        }
    );

    println!(
        "SIMD Alpha   : {}",
        if blend::enabled() {
            "AVX2"
        } else {
            "Scalar"
        }
    );

    println!("==============================");
}

pub trait SimdFill {
    fn simd_fill(&mut self, color: Color);
}

impl SimdFill for [Color] {
    #[inline]
    fn simd_fill(&mut self, color: Color) {
        if self.len() < 16 || !fill_enabled() {
            self.fill(color);
            return;
        }

        match detect() {
            #[cfg(target_arch = "x86_64")]
            SimdBackend::Avx2 => {
                unsafe {
                    avx2::fill(self, color);
                }
            }

            #[cfg(target_arch = "x86_64")]
            SimdBackend::Sse2 => {
                unsafe {
                    sse2::fill(self, color);
                }
            }

            _ => {
                self.fill(color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simd_matches_default() {
        let color = Color::new(52, 124, 219, 137);

        for len in 0..=1025 {
            for offset in 0..8 {
                let mut expected =
                    vec![Color::BLACK; len + offset + 8];

                let mut actual = expected.clone();

                expected[offset..offset + len]
                    .fill(color);

                actual[offset..offset + len]
                    .simd_fill(color);

                assert_eq!(
                    actual,
                    expected,
                    "len={}, offset={}",
                    len,
                    offset
                );
            }
        }
    }
}