//! Message routing with protocol validation and client isolation
use super::{ClientMsg, ServerMsg};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientType {
    Native,
    Web,
}

#[derive(Debug)]
pub struct ClientProtocolContext {
    pub client_type: ClientType,
    pub protocol_version: u32,
    pub client_id: u64,
}

/// Validates message compatibility with client protocol
pub struct MessageValidator;

impl MessageValidator {
    /// Check if a client message is valid for the given protocol context
    pub fn validate_client_msg(
        msg: &ClientMsg,
        context: &ClientProtocolContext,
    ) -> Result<(), String> {
        // Protocol version check
        if context.protocol_version != CURRENT_PROTOCOL_VERSION {
            return Err(format!(
                "Protocol version mismatch: client={}, expected={}",
                context.protocol_version, CURRENT_PROTOCOL_VERSION
            ));
        }

        // Web client message restrictions
        if context.client_type == ClientType::Web {
            match msg {
                // Web clients cannot use certain protocol features
                ClientMsg::Register(_) => {}
                ClientMsg::General(_) => {}
                ClientMsg::Ping(_) => {}
                _ => {
                    return Err(format!(
                        "Message type {:?} not supported for web clients",
                        msg
                    ));
                }
            }
        }

        Ok(())
    }

    /// Check if a server message is valid for the given protocol context
    pub fn validate_server_msg(
        msg: &ServerMsg,
        context: &ClientProtocolContext,
    ) -> Result<(), String> {
        // Web client response restrictions
        if context.client_type == ClientType::Web {
            match msg {
                ServerMsg::Register(_) => {}
                ServerMsg::General(_) => {}
                ServerMsg::Pong(_) => {}
                _ => {
                    return Err(format!(
                        "Message type {:?} not supported for web client {}",
                        msg, context.client_id
                    ));
                }
            }
        }

        Ok(())
    }
}

/// Current protocol version - increment when protocol changes
const CURRENT_PROTOCOL_VERSION: u32 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protocol_version_validation() {
        let context = ClientProtocolContext {
            client_type: ClientType::Web,
            protocol_version: 999, // Wrong version
            client_id: 1,
        };
        // This will test the validation logic when messages are added
    }
}
