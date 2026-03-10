//! Bounds checking for EGUI rendering buffers on mobile platforms

const MAX_VERTICES_PER_BUFFER: usize = 65536; // 64K vertices max
const MAX_INDICES_PER_BUFFER: usize = 131072; // 128K indices max
const VERTEX_SIZE_BYTES: usize = 20; // Position (8) + UV (8) + Color (4)
const MAX_BUFFER_SIZE_MB: usize = 32; // 32 MB max buffer size

/// Validates buffer allocation requests before allocation
pub struct BufferBoundsValidator;

impl BufferBoundsValidator {
    /// Check if a vertex buffer allocation is safe
    pub fn validate_vertex_allocation(vertex_count: usize) -> Result<(), String> {
        if vertex_count > MAX_VERTICES_PER_BUFFER {
            return Err(format!(
                "Vertex count {} exceeds maximum {}",
                vertex_count, MAX_VERTICES_PER_BUFFER
            ));
        }

        let buffer_size = vertex_count * VERTEX_SIZE_BYTES;
        if buffer_size > MAX_BUFFER_SIZE_MB * 1024 * 1024 {
            return Err(format!(
                "Vertex buffer size {} MB exceeds maximum {} MB",
                buffer_size / (1024 * 1024),
                MAX_BUFFER_SIZE_MB
            ));
        }

        Ok(())
    }

    /// Check if an index buffer allocation is safe
    pub fn validate_index_allocation(index_count: usize) -> Result<(), String> {
        if index_count > MAX_INDICES_PER_BUFFER {
            return Err(format!(
                "Index count {} exceeds maximum {}",
                index_count, MAX_INDICES_PER_BUFFER
            ));
        }

        let buffer_size = index_count * 4; // 4 bytes per index (u32)
        if buffer_size > MAX_BUFFER_SIZE_MB * 1024 * 1024 {
            return Err(format!(
                "Index buffer size {} MB exceeds maximum {} MB",
                buffer_size / (1024 * 1024),
                MAX_BUFFER_SIZE_MB
            ));
        }

        Ok(())
    }

    /// Check if combined allocation is safe (typical for immediate mode UI)
    pub fn validate_combined_allocation(
        vertex_count: usize,
        index_count: usize,
    ) -> Result<(), String> {
        Self::validate_vertex_allocation(vertex_count)?;
        Self::validate_index_allocation(index_count)?;

        let total_size = (vertex_count * VERTEX_SIZE_BYTES) + (index_count * 4);
        let max_size = MAX_BUFFER_SIZE_MB * 1024 * 1024;

        if total_size > max_size {
            return Err(format!(
                "Combined buffer size {} MB exceeds maximum {} MB",
                total_size / (1024 * 1024),
                MAX_BUFFER_SIZE_MB
            ));
        }

        Ok(())
    }

    /// Clamp vertex count to safe bounds
    pub fn clamp_vertex_allocation(requested: usize) -> usize {
        let max_from_count = MAX_VERTICES_PER_BUFFER;
        let max_from_size = (MAX_BUFFER_SIZE_MB * 1024 * 1024) / VERTEX_SIZE_BYTES;
        requested.min(max_from_count).min(max_from_size)
    }

    /// Clamp index count to safe bounds
    pub fn clamp_index_allocation(requested: usize) -> usize {
        let max_from_count = MAX_INDICES_PER_BUFFER;
        let max_from_size = (MAX_BUFFER_SIZE_MB * 1024 * 1024) / 4;
        requested.min(max_from_count).min(max_from_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vertex_allocation_limits() {
        assert!(BufferBoundsValidator::validate_vertex_allocation(1000).is_ok());
        assert!(BufferBoundsValidator::validate_vertex_allocation(MAX_VERTICES_PER_BUFFER).is_ok());
        assert!(
            BufferBoundsValidator::validate_vertex_allocation(MAX_VERTICES_PER_BUFFER + 1)
                .is_err()
        );
    }

    #[test]
    fn test_index_allocation_limits() {
        assert!(BufferBoundsValidator::validate_index_allocation(1000).is_ok());
        assert!(BufferBoundsValidator::validate_index_allocation(MAX_INDICES_PER_BUFFER).is_ok());
        assert!(
            BufferBoundsValidator::validate_index_allocation(MAX_INDICES_PER_BUFFER + 1).is_err()
        );
    }

    #[test]
    fn test_clamping() {
        assert_eq!(
            BufferBoundsValidator::clamp_vertex_allocation(MAX_VERTICES_PER_BUFFER * 2),
            MAX_VERTICES_PER_BUFFER
        );
        assert_eq!(
            BufferBoundsValidator::clamp_vertex_allocation(1000),
            1000
        );
    }
}
