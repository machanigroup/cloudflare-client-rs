// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! Authentication and base URL.

/// Cloudflare API v4's base URL.
pub const DEFAULT_BASE_URL: &str = "https://api.cloudflare.com/client/v4";

/// How requests authenticate. Both are sent as a Bearer token.
#[derive(Clone)]
pub enum Auth {
    /// An API token.
    ApiToken(String),
    /// An OAuth access token.
    OAuth(String),
}

impl Auth {
    /// The `Authorization` header value.
    #[must_use]
    pub fn header_value(&self) -> String {
        match self {
            Self::ApiToken(t) | Self::OAuth(t) => format!("Bearer {t}"),
        }
    }
}

impl std::fmt::Debug for Auth {
    // Never prints the token.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ApiToken(_) => f.write_str("Auth::ApiToken(..)"),
            Self::OAuth(_) => f.write_str("Auth::OAuth(..)"),
        }
    }
}

/// A reqwest client that sends `auth` on every request, for a generated
/// area's `Client::new_with_client(base_url, http)`. The base URL is the
/// caller's: [`DEFAULT_BASE_URL`] or any other (a mock server, say).
///
/// # Errors
/// When the token is not a valid header value, or the client cannot be built.
pub fn http_client(
    auth: &Auth,
) -> Result<reqwest::Client, Box<dyn std::error::Error + Send + Sync>> {
    let mut value = reqwest::header::HeaderValue::from_str(&auth.header_value())?;
    value.set_sensitive(true);
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert(reqwest::header::AUTHORIZATION, value);
    Ok(reqwest::Client::builder()
        .default_headers(headers)
        .user_agent(concat!("cloudflare-client-rs/", env!("CARGO_PKG_VERSION")))
        .build()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearer_and_redacted_debug() {
        let a = Auth::ApiToken("abc".into());
        assert_eq!(a.header_value(), "Bearer abc");
        assert_eq!(Auth::OAuth("x".into()).header_value(), "Bearer x");
        assert!(!format!("{a:?}").contains("abc"));
    }
}
