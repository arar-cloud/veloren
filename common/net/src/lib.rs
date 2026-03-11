#![expect(incomplete_features)]
#![feature(generic_const_exprs)]

//! Network protocol and message handling for Veloren
//!
//! # Security: Deserialization Bounds Checking
//!
//! All network messages must be validated BEFORE deserialization to prevent:
//! - Buffer overflows from oversized payloads
//! - Denial-of-service from malformed structures
//! - Memory exhaustion from unbounded collections
//!
//! ## Usage Pattern:
//! ```ignore
//! use common::net::validation::{validate_packet_bounds, validate_collection_size};
//!
//! // Before any deserialization:
//! validate_packet_bounds(header_size, payload_size, MAX_PAYLOAD)?;
//! 
//! // For collection types:
//! let item_count = read_count_from_packet();
//! validate_collection_size(item_count, MAX_ITEMS, std::mem::size_of::<Item>())?;
//! 
//! // Then safely deserialize
//! let msg = bincode::deserialize(&packet_data)?;
//! ```

pub mod msg;
pub mod msg_pool;
pub mod sync;
pub mod validation;
pub mod synced_components;
pub mod connection_limit;
pub mod msg_routing;

pub use self::{
    connection_limit::ConnectionPoolManager,
    msg_routing::{ClientType, ClientProtocolContext, MessageValidator},
};
