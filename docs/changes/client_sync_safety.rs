//! Client State Synchronization Safety Guide
//!
//! Prevents race conditions between backend message receipt and client state rendering,
//! with specific attention to WASM atomicity assumptions on web platform.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// State synchronization epoch counter to detect stale updates
///
/// Use pattern:
/// 1. Increment on receipt of server message
/// 2. Check before rendering to detect stale data
/// 3. Discard render passes with epoch < current
#[derive(Clone)]
pub struct SyncEpoch {
    current: Arc<AtomicUsize>,
}

impl SyncEpoch {
    pub fn new() -> Self {
        SyncEpoch {
            current: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Mark incoming update from server - increments epoch
    /// This should be called when backend message is received
    pub fn mark_server_update(&self) {
        self.current.fetch_add(1, Ordering::Release);
    }

    /// Get current epoch for state snapshot
    /// Call this when starting a render pass to capture the epoch
    pub fn snapshot(&self) -> usize {
        self.current.load(Ordering::Acquire)
    }

    /// Check if state is stale (newer update received)
    /// Use: if is_stale(captured_epoch) { skip_render } else { render }
    pub fn is_stale(&self, epoch_at_capture: usize) -> bool {
        self.current.load(Ordering::Acquire) > epoch_at_capture
    }
}

/// Protected state for high-frequency backend updates
/// Wraps mutable state with synchronization guarantees
pub struct SyncedState<T> {
    data: Arc<Mutex<T>>,
    epoch: SyncEpoch,
    /// Flag to indicate if renderer has consumed current state
    rendered: Arc<AtomicBool>,
}

impl<T> SyncedState<T> {
    pub fn new(initial: T) -> Self {
        SyncedState {
            data: Arc::new(Mutex::new(initial)),
            epoch: SyncEpoch::new(),
            rendered: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Update state from backend message
    /// Call this in network message handler
    pub fn update_from_backend(&self, f: impl FnOnce(&mut T)) {
        if let Ok(mut data) = self.data.lock() {
            f(&mut data);
            self.epoch.mark_server_update();
            self.rendered.store(false, Ordering::Release);
        }
    }

    /// Snapshot state for rendering
    /// Call this when beginning a frame render
    /// Returns (state_snapshot, epoch) to detect stale renders
    pub fn snapshot_for_render(&self) -> Option<(T, usize)>
    where
        T: Clone,
    {
        let epoch = self.epoch.snapshot();
        self.data
            .lock()
            .ok()
            .map(|guard| (guard.clone(), epoch))
    }

    /// Mark render as complete for current state
    pub fn mark_rendered(&self) {
        self.rendered.store(true, Ordering::Release);
    }
}

/// Guidelines for safe client state synchronization:
///
/// **Problem**: High-frequency backend updates can race with rendering,
/// causing stale data to be displayed. WASM doesn't have true threads but
/// has event-driven concurrency that violates atomicity assumptions.
///
/// **Solution**: Use epoch-based versioning and mutex-protected snapshots
///
/// **Implementation Pattern**:
/// ```ignore
/// // In message handler:
/// fn on_backend_message(msg: ServerMessage, state: &SyncedState<GameState>) {
///     match msg {
///         ServerMessage::PlayerUpdate(update) => {
///             state.update_from_backend(|s| {
///                 s.apply_update(update);
///             });
///         }
///         _ => {}
///     }
/// }
///
/// // In render loop:
/// fn render_frame(state: &SyncedState<GameState>) {
///     if let Some((snapshot, epoch)) = state.snapshot_for_render() {
///         // Check if this state is already stale (newer update arrived)
///         if state.epoch.is_stale(epoch) {
///             return; // Skip render, wait for next frame
///         }
///         
///         render_game_state(&snapshot);
///         state.mark_rendered();
///     }
/// }
/// ```
///
/// **WASM-Specific Considerations**:
/// - WASM uses cooperative multitasking (event loop)
/// - Network callbacks and render calls never truly execute concurrently
/// - BUT: Order of operations can vary based on event queue order
/// - Solution: Always use atomic loads/stores with Acquire/Release ordering
/// - This ensures visibility across the event loop boundary
///
/// **Key Ordering Rules**:
/// - `Ordering::Acquire` when reading state before render
/// - `Ordering::Release` when writing state from message handler
/// - This prevents instruction reordering across sync points
/// - Even in single-threaded WASM, compiler reordering is prevented

/// Per-entity state synchronization with version tracking
pub struct VersionedEntity<T> {
    pub version: u64,
    pub data: T,
}

impl<T> VersionedEntity<T> {
    /// Increment version on each update from server
    pub fn update(&mut self, new_data: T) {
        self.data = new_data;
        self.version = self.version.wrapping_add(1);
    }

    /// Discard update if version is older than current
    pub fn update_if_newer(&mut self, version: u64, new_data: T) -> bool {
        if version > self.version {
            self.update(new_data);
            true
        } else {
            false // Stale update, ignored
        }
    }
}
