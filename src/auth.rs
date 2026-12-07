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
