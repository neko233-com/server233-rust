//! Reusable Axum foundations for neko233 services.

mod error;
mod response;
mod server;

pub use error::{ApiError, ApiResult};
pub use response::{ApiResponse, Page};
pub use server::{default_cors, default_trace, serve, shutdown_signal};
