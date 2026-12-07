// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! A Rust client for the Cloudflare API v4.
//!
//! One generated client per API area, each behind a cargo feature (see the
//! README for the list and the defaults), plus hand-written helpers: the
//! response envelope, pagination and authentication.
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
//! use cloudflare_client::{Auth, DEFAULT_BASE_URL, http_client};
//! let http = http_client(&Auth::ApiToken("...".into()))?;
//! let zones = cloudflare_client::zones::Client::new_with_client(DEFAULT_BASE_URL, http);
//! let page = zones.zones_get(None, None, None, None, None, None, None, None, None, None).await?;
//! # let _ = page; Ok(()) }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod auth;
pub mod envelope;
mod generated;
#[cfg(feature = "graphql-analytics")]
pub mod graphql;

#[allow(unused_imports)]
pub use generated::*;

pub use auth::{Auth, DEFAULT_BASE_URL, http_client};
pub use envelope::{ApiError, Envelope, Page, ResultInfo, unwrap};
