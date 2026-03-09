/// Network packet validation utilities for enforcing bounds and structure checks
use std::io;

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
