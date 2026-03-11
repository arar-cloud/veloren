//! Cached Quaternion utilities to reduce redundant rotation computations
//! in animation skeleton updates.

use vek::Quaternion;
use std::collections::HashMap;

/// Cache for intermediate Quaternion multiplications to avoid redundant computations
/// in tight animation loops.
pub struct QuaternionCache {
    cache: HashMap<u64, Quaternion<f32>>,
}

impl QuaternionCache {
    /// Create a new empty Quaternion cache
    pub fn new() -> Self {
        Self {
            cache: HashMap::with_capacity(32),
        }
    }

    /// Get or compute a cached Quaternion composition
    /// This avoids redundant multiplications when the same rotation sequence
    /// is needed multiple times in a skeleton update pass.
    #[inline]
    pub fn get_or_compute<F>(
        &mut self,
        key: u64,
        compute: F,
    ) -> Quaternion<f32>
    where
        F: FnOnce() -> Quaternion<f32>,
    {
        *self.cache.entry(key).or_insert_with(compute)
    }

    /// Clear cache for next frame
    #[inline]
    pub fn clear(&mut self) {
        self.cache.clear();
    }

    /// Pre-allocate cache capacity for known bone count
    #[inline]
    pub fn reserve(&mut self, capacity: usize) {
        self.cache.reserve(capacity);
    }
}

impl Default for QuaternionCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_reuse() {
        let mut cache = QuaternionCache::new();
        let q1 = Quaternion::identity();
        let q2 = Quaternion::rotation_x(1.57);
        let composed = q1 * q2;

        let result1 = cache.get_or_compute(1, || composed);
        let result2 = cache.get_or_compute(1, || panic!("Should use cached value"));

        assert_eq!(result1, result2);
    }
}
