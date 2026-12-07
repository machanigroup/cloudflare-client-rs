// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! A Rust client for the Cloudflare API v4.
//!
//! This first release has the hand-written parts: the response envelope,
//! pagination and authentication. The progenitor-generated operations follow
//! (see the README).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod auth;
pub mod envelope;

pub use auth::{Auth, DEFAULT_BASE_URL};
pub use envelope::{ApiError, Envelope, Page, ResultInfo, unwrap};
