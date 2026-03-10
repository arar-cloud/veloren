//! Connection pooling and limit enforcement for backend connections
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Maximum simultaneous connections per client
const MAX_CONNECTIONS_PER_CLIENT: usize = 5;

/// Connection pool manager with limits and cleanup enforcement
pub struct ConnectionPoolManager {
    /// Track active connections: client_id -> connection_count
    active_connections: Arc<Mutex<HashMap<u64, usize>>>,
}

impl ConnectionPoolManager {
    pub fn new() -> Self {
        Self {
            active_connections: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Attempt to acquire a connection for a client
    /// Returns true if connection was granted, false if limit exceeded
    pub fn try_acquire_connection(&self, client_id: u64) -> bool {
        let mut connections = self.active_connections.lock().unwrap();
        let current_count = connections.entry(client_id).or_insert(0);
        
        if *current_count >= MAX_CONNECTIONS_PER_CLIENT {
            tracing::warn!(
                "Connection limit exceeded for client {}: {}/{}",
                client_id,
                current_count,
                MAX_CONNECTIONS_PER_CLIENT
            );
            return false;
        }
        
        *current_count += 1;
        true
    }

    /// Release a connection for a client (must be called on disconnect)
    pub fn release_connection(&self, client_id: u64) {
        let mut connections = self.active_connections.lock().unwrap();
        if let Some(count) = connections.get_mut(&client_id) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                connections.remove(&client_id);
            }
        }
    }

    /// Force cleanup of all connections for a client (emergency cleanup on ungraceful disconnect)
    pub fn force_cleanup_client(&self, client_id: u64) {
        let mut connections = self.active_connections.lock().unwrap();
        connections.remove(&client_id);
        tracing::info!("Forced cleanup of connections for client {}", client_id);
    }

    /// Get current connection count for a client
    pub fn get_connection_count(&self, client_id: u64) -> usize {
        let connections = self.active_connections.lock().unwrap();
        *connections.get(&client_id).unwrap_or(&0)
    }
}

impl Default for ConnectionPoolManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_connection_limit() {
        let manager = ConnectionPoolManager::new();
        let client_id = 123;

        // Should be able to acquire up to MAX_CONNECTIONS_PER_CLIENT
        for _ in 0..MAX_CONNECTIONS_PER_CLIENT {
            assert!(manager.try_acquire_connection(client_id));
        }

        // Next attempt should fail
        assert!(!manager.try_acquire_connection(client_id));
    }

    #[test]
    fn test_connection_release() {
        let manager = ConnectionPoolManager::new();
        let client_id = 456;

        manager.try_acquire_connection(client_id);
        manager.try_acquire_connection(client_id);
        assert_eq!(manager.get_connection_count(client_id), 2);

        manager.release_connection(client_id);
        assert_eq!(manager.get_connection_count(client_id), 1);

        manager.release_connection(client_id);
        assert_eq!(manager.get_connection_count(client_id), 0);
    }
}
