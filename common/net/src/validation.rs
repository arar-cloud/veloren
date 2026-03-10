/// Network packet validation utilities for enforcing bounds and structure checks
use std::io;

/// Maximum allowed payload size to prevent DoS attacks (16 MB)
const MAX_PAYLOAD_SIZE: usize = 16 * 1024 * 1024;

/// Maximum message size for individual network messages (1 MB)
const MAX_MESSAGE_SIZE: usize = 1024 * 1024;

/// Validates packet header and payload bounds
pub fn validate_packet_bounds(header_size: usize, payload_size: usize, max_payload: usize) -> io::Result<()> {
    if header_size == 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "empty packet header"));
    }
    if payload_size > max_payload {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("payload size {} exceeds maximum {}", payload_size, max_payload),
        ));
    }
    if payload_size > MAX_PAYLOAD_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("payload size {} exceeds global maximum {}", payload_size, MAX_PAYLOAD_SIZE),
        ));
    }
    Ok(())
}

/// Validates message length before deserializing
pub fn validate_message_length(len: usize, max_len: usize) -> io::Result<()> {
    if len > max_len {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("message length {} exceeds maximum {}", len, max_len),
        ));
    }
    if len > MAX_MESSAGE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("message length {} exceeds global maximum {}", len, MAX_MESSAGE_SIZE),
        ));
    }
    Ok(())
}

/// Validates array/collection size to prevent memory exhaustion
pub fn validate_collection_size(item_count: usize, max_items: usize, item_size: usize) -> io::Result<()> {
    if item_count > max_items {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("collection size {} exceeds maximum {}", item_count, max_items),
        ));
    }
    // Check for integer overflow in total size calculation
    if let Some(total) = item_count.checked_mul(item_size) {
        if total > MAX_MESSAGE_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("collection total size exceeds maximum {}", MAX_MESSAGE_SIZE),
            ));
        }
    } else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "collection size calculation overflowed",
        ));
    }
    Ok(())
}

/// Validates UTF-8 string bounds for protocol messages
pub fn validate_string_bounds(data: &[u8], max_len: usize) -> io::Result<()> {
    if data.len() > max_len {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("string data {} exceeds maximum {}", data.len(), max_len),
        ));
    }
    std::str::from_utf8(data).map_err(|_| {
        io::Error::new(io::ErrorKind::InvalidData, "invalid utf-8 in protocol message")
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_packet_bounds() {
        assert!(validate_packet_bounds(1, 100, 1000).is_ok());
        assert!(validate_packet_bounds(0, 100, 1000).is_err());
        assert!(validate_packet_bounds(1, 1001, 1000).is_err());
    }

    #[test]
    fn test_validate_message_length() {
        assert!(validate_message_length(100, 1000).is_ok());
        assert!(validate_message_length(1001, 1000).is_err());
    }
}
