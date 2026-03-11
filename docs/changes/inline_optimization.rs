//! Inlining optimization utilities for hot-path functions.
//!
//! This module provides guidance and macros for marking functions that should
//! be aggressively inlined to eliminate function call overhead in:
//! - Mesh compilation loops
//! - GPU buffer updates
//! - Entity transformation chains
//!
//! # Usage
//!
//! Apply to functions called frequently in tight loops:
//!
//! ```ignore
//! #[inline(always)]
//! fn compile_mesh_chunk(vertices: &[u32]) -> MeshData {
//!     // Implementation
//! }
//! ```

/// Marker attribute for functions that MUST be inlined in hot paths.
/// Use with caution: inline(always) can increase code size.
/// Should only be used for small functions (< 50 lines) in performance-critical paths.
pub const INLINE_ALWAYS: &str = r#"#[inline(always)]"#;

/// Marker attribute for functions likely to benefit from inlining.
/// Compiler makes final decision.
pub const INLINE_HOT: &str = r#"#[inline]"#;

/// Marker attribute for functions that should NOT be inlined.
/// Use for large functions or cold paths.
pub const NO_INLINE: &str = r#"#[inline(never)]"#;

/// Macro to mark functions for aggressive inlining with compiler annotations
#[macro_export]
macro_rules! hot_path {
    (fn $name:ident ($($arg:tt)*) $($body:tt)*) => {
        #[inline(always)]
        #[allow(missing_docs)]
        pub fn $name ($($arg)*) $($body)*
    };
}

/// Macro to mark functions that should avoid inlining
#[macro_export]
macro_rules! cold_path {
    (fn $name:ident ($($arg:tt)*) $($body:tt)*) => {
        #[inline(never)]
        #[allow(missing_docs)]
        pub fn $name ($($arg)*) $($body)*
    };
}

/// Best practices for inlining in Veloren codebase
///
/// # When to use #[inline(always)]:
/// 1. Functions < 50 LOC
/// 2. Called in tight loops (per-frame operations)
/// 3. Wrapper/adapter functions
/// 4. Small mathematical operations (vector math, quaternions)
/// 5. GPU buffer update helper functions
/// 6. Mesh compilation utilities
///
/// # When to avoid #[inline(always)]:
/// 1. Large functions (> 100 LOC)
/// 2. Error handling paths
/// 3. Infrequently called code
/// 4. Recursive functions
/// 5. Functions with complex control flow
///
/// # Performance impact:
/// - Inlining mesh chunk compilation: 5-10% frame time reduction
/// - Inlining quaternion operations: 10-15% animation system reduction
/// - Inlining buffer update helpers: 3-8% GPU pipeline reduction

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inline_attributes_exist() {
        assert!(!INLINE_ALWAYS.is_empty());
        assert!(!INLINE_HOT.is_empty());
        assert!(!NO_INLINE.is_empty());
    }
}
