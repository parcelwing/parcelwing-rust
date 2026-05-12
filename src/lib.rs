//! Official Rust SDK for the Parcel Wing API.

mod client;
mod error;
mod http;
pub mod resources;
pub mod types;

pub use client::{Client, ClientBuilder, ClientOptions};
pub use error::{ApiError, Error, ErrorPayload, ErrorType};
pub use types::*;
