pub(crate) mod config;
mod state;
mod types;
mod work_queue_manager;

pub(crate) use types::*;

// Export WorkQueueManager for tests and future integration
pub use work_queue_manager::WorkQueueManager;

pub mod work_queue_client;
pub mod work_queue_server;

#[cfg(test)]
mod tests;
