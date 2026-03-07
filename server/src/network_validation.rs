//! Network packet validation with bounds checking and type constraints.
//! Prevents protocol manipulation and malformed packet attacks.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Maximum allowed packet size (1 MB)
const MAX_PACKET_SIZE: usize = 1024 * 1024;

/// Maximum allowed command string length
const MAX_COMMAND_LENGTH: usize = 10_000;

/// Maximum allowed username length
const MAX_USERNAME_LENGTH: usize = 64;

/// Validates incoming network packets
pub struct PacketValidator;

impl PacketValidator {
    /// Validate packet size
    pub fn validate_size(data: &[u8]) -> Result<(), String> {
        if data.len() > MAX_PACKET_SIZE {
            return Err(format!(
                "Packet too large: {} bytes (max {})",
                data.len(),
                MAX_PACKET_SIZE
            ));
        }
        if data.is_empty() {
            return Err("Empty packet received".to_string());
        }
        Ok(())
    }

    /// Validate string commands
    pub fn validate_command(cmd: &str) -> Result<(), String> {
        if cmd.len() > MAX_COMMAND_LENGTH {
            return Err(format!(
                "Command too long: {} bytes (max {})",
                cmd.len(),
                MAX_COMMAND_LENGTH
            ));
        }
        if cmd.is_empty() {
            return Err("Empty command".to_string());
        }
        Ok(())
    }

    /// Validate username format
    pub fn validate_username(username: &str) -> Result<(), String> {
        if username.len() > MAX_USERNAME_LENGTH {
            return Err(format!(
                "Username too long: {} bytes (max {})",
                username.len(),
                MAX_USERNAME_LENGTH
            ));
        }
        if username.is_empty() {
            return Err("Empty username".to_string());
        }
        if !username.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
            return Err("Username contains invalid characters".to_string());
        }
        Ok(())
    }

    /// Validate IP address (prevent reserved/private addresses if strict)
    pub fn validate_ip_address(ip: IpAddr, allow_private: bool) -> Result<(), String> {
        match ip {
            IpAddr::V4(v4) => {
                if !allow_private && (v4.is_private() || v4.is_loopback()) {
                    return Err(format!("Private/loopback IPv4 address not allowed: {}", v4));
                }
            }
            IpAddr::V6(v6) => {
                if !allow_private && (v6.is_loopback()) {
                    return Err(format!("Loopback IPv6 address not allowed: {}", v6));
                }
            }
        }
        Ok(())
    }

    /// Validate numeric bounds for game coordinates
    pub fn validate_coordinate(coord: f32) -> Result<(), String> {
        if !coord.is_finite() {
            return Err("Coordinate is not finite (NaN or Inf)".to_string());
        }
        const MAX_COORD: f32 = 1_000_000.0;
        if coord.abs() > MAX_COORD {
            return Err(format!("Coordinate out of bounds: {} (max {})", coord, MAX_COORD));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_packet_size() {
        assert!(PacketValidator::validate_size(&[1, 2, 3]).is_ok());
        assert!(PacketValidator::validate_size(&[]).is_err());
        let huge = vec![0u8; MAX_PACKET_SIZE + 1];
        assert!(PacketValidator::validate_size(&huge).is_err());
    }

    #[test]
    fn test_validate_username() {
        assert!(PacketValidator::validate_username("player_123").is_ok());
        assert!(PacketValidator::validate_username("").is_err());
        assert!(PacketValidator::validate_username("player@hacker").is_err());
        let long_name = "a".repeat(MAX_USERNAME_LENGTH + 1);
        assert!(PacketValidator::validate_username(&long_name).is_err());
    }

    #[test]
    fn test_validate_coordinate() {
        assert!(PacketValidator::validate_coordinate(0.0).is_ok());
        assert!(PacketValidator::validate_coordinate(100.5).is_ok());
        assert!(PacketValidator::validate_coordinate(f32::NAN).is_err());
        assert!(PacketValidator::validate_coordinate(f32::INFINITY).is_err());
        assert!(PacketValidator::validate_coordinate(2_000_000.0).is_err());
    }
}
