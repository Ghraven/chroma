pub(crate) mod config;
mod distribution;
mod state;
pub mod types;
mod work_queue_manager;

pub use types::*;

// Export WorkQueueManager for tests and future integration
pub use work_queue_manager::WorkQueueManager;

pub mod work_queue_client;
pub mod work_queue_server;

#[cfg(test)]
mod tests;
