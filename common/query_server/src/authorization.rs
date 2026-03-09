/// Authorization and permission verification for RPC handlers
use std::io;

/// Represents RPC operation capabilities
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RpcCapability {
    Read,
    Write,
    Admin,
}

/// Represents a principal making RPC requests
#[derive(Debug, Clone)]
pub struct RpcPrincipal {
    pub id: String,
    pub capabilities: Vec<RpcCapability>,
}

impl RpcPrincipal {
    /// Verify the principal has required capability
    pub fn has_capability(&self, required: RpcCapability) -> io::Result<()> {
        if self.capabilities.contains(&required) {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("principal {} lacks {:?} capability", self.id, required),
            ))
        }
    }

    /// Verify the principal has all required capabilities
    pub fn has_all_capabilities(&self, required: &[RpcCapability]) -> io::Result<()> {
        for cap in required {
            self.has_capability(*cap)?;
        }
        Ok(())
    }
}

/// Verify read permission before executing query
pub fn check_read_permission(principal: &RpcPrincipal) -> io::Result<()> {
    principal.has_capability(RpcCapability::Read)
}

/// Verify write permission before executing mutation
pub fn check_write_permission(principal: &RpcPrincipal) -> io::Result<()> {
    principal.has_capability(RpcCapability::Write)
}

/// Verify admin permission before executing privileged operation
pub fn check_admin_permission(principal: &RpcPrincipal) -> io::Result<()> {
    principal.has_capability(RpcCapability::Admin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_capability() {
        let principal = RpcPrincipal {
            id: "test_user".to_string(),
            capabilities: vec![RpcCapability::Read],
        };
        assert!(principal.has_capability(RpcCapability::Read).is_ok());
        assert!(principal.has_capability(RpcCapability::Write).is_err());
    }

    #[test]
    fn test_check_permissions() {
        let read_principal = RpcPrincipal {
            id: "reader".to_string(),
            capabilities: vec![RpcCapability::Read],
        };
        assert!(check_read_permission(&read_principal).is_ok());
        assert!(check_write_permission(&read_principal).is_err());
    }
}
