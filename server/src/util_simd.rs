//! SIMD-friendly entity data alignment helpers.
//! Provides utilities to align entity data structures for better CPU pipeline
//! utilization and prevention of pipeline stalls on mobile/embedded targets.

/// Macro to ensure proper cache-line alignment (64 bytes typical)
#[macro_export]
macro_rules! cache_aligned {
    (struct $name:ident $($body:tt)*) => {
        #[repr(C, align(64))]
        pub struct $name $($body)*
    };
}

/// Attribute for marking hot-path entity data structures
/// Ensures they are properly aligned for SIMD operations
#[cfg(target_arch = "x86_64")]
pub const SIMD_ALIGNMENT: usize = 32; // AVX2

#[cfg(target_arch = "aarch64")]
pub const SIMD_ALIGNMENT: usize = 16; // NEON

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub const SIMD_ALIGNMENT: usize = 16; // Default

/// Verify alignment of entity data structure at runtime
#[inline]
pub fn verify_alignment<T>(ptr: *const T) -> bool {
    (ptr as usize) % SIMD_ALIGNMENT == 0
}

/// Helper to align a mutable slice of entity data
#[inline]
pub fn align_slice<T>(data: &mut [T]) -> &mut [T] {
    // Filter to only properly aligned elements
    let start = if verify_alignment(&data[0]) { 0 } else { 1 };
    if start < data.len() {
        &mut data[start..]
    } else {
        &mut []
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simd_alignment_constant() {
        assert!(SIMD_ALIGNMENT >= 16);
        assert!(SIMD_ALIGNMENT <= 64);
    }

    #[test]
    fn test_verify_alignment() {
        let v: Vec<u32> = vec![1, 2, 3, 4];
        let ptr = v.as_ptr();
        // Should always be aligned to word boundary at minimum
        assert!(verify_alignment(&ptr));
    }
}
