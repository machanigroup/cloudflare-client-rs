// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! Cloudflare's response envelope: `{success, errors, messages, result, result_info}`.

use serde::Deserialize;
use serde::de::{DeserializeOwned, Deserializer};

/// One error or message in the envelope. Some APIs (Workers Builds) send
/// messages as plain strings: those read as `code` 0 with the string as
/// `message`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(from = "ApiErrorRepr")]
pub struct ApiError {
    /// Cloudflare's error code.
    #[serde(default)]
    pub code: i64,
    /// Human-readable text.
    #[serde(default)]
    pub message: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ApiErrorRepr {
    Text(String),
    Object {
        #[serde(default)]
        code: i64,
        #[serde(default)]
        message: String,
    },
}

impl From<ApiErrorRepr> for ApiError {
    fn from(r: ApiErrorRepr) -> Self {
        match r {
            ApiErrorRepr::Text(message) => Self { code: 0, message },
            ApiErrorRepr::Object { code, message } => Self { code, message },
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

/// Pagination info: page-based or cursor-based.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct ResultInfo {
    /// Current page.
    #[serde(default, deserialize_with = "count")]
    pub page: Option<u64>,
    /// Items per page.
    #[serde(default, deserialize_with = "count")]
    pub per_page: Option<u64>,
    /// Items on this page.
    #[serde(default, deserialize_with = "count")]
    pub count: Option<u64>,
    /// Items across all pages.
    #[serde(default, deserialize_with = "count")]
    pub total_count: Option<u64>,
    /// Number of pages.
    #[serde(default, deserialize_with = "count")]
    pub total_pages: Option<u64>,
    /// Cursor for the next page, when the endpoint is cursor-based.
    pub cursor: Option<String>,
}

/// Where the next page is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// Request this page number.
    Number(u64),
    /// Request with this cursor.
    Cursor(String),
}

impl ResultInfo {
    /// The next page to request, or `None` at the end.
    #[must_use]
    pub fn next(&self) -> Option<Page> {
        if let Some(c) = self.cursor.as_deref().filter(|c| !c.is_empty()) {
            return Some(Page::Cursor(c.to_owned()));
        }
        let page = self.page?;
        // Best evidence first: total_pages, then total_count with per_page,
        // then a full page (count == per_page) when neither total is given.
        match (
            self.total_pages,
            self.total_count,
            self.count,
            self.per_page,
        ) {
            (Some(total), ..) => (page < total).then_some(Page::Number(page + 1)),
            (None, Some(total), _, Some(per)) if per > 0 => {
                (page.saturating_mul(per) < total).then_some(Page::Number(page + 1))
            }
            (None, None, Some(count), Some(per)) if count >= per && count > 0 => {
                Some(Page::Number(page + 1))
            }
            _ => None,
        }
    }
}

/// The envelope. Null `errors` or `messages` read as empty.
#[derive(Debug, Clone, Deserialize)]
#[serde(bound = "T: DeserializeOwned")]
pub struct Envelope<T> {
    /// Whether the call succeeded.
    pub success: bool,
    /// Errors, empty on success.
    #[serde(default, deserialize_with = "null_as_empty")]
    pub errors: Vec<ApiError>,
    /// Informational messages.
    #[serde(default, deserialize_with = "null_as_empty")]
    pub messages: Vec<ApiError>,
    /// The payload.
    pub result: Option<T>,
    /// Pagination, on list calls.
    pub result_info: Option<ResultInfo>,
}

/// A count, written by Cloudflare (and by the spec's number types) as `20`
/// or `20.0`.
fn count<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
    Ok(Option::<f64>::deserialize(d)?
        .filter(|n| n.is_finite() && *n >= 0.0)
        .map(|n| n as u64))
}

fn null_as_empty<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<ApiError>, D::Error> {
    Ok(Option::<Vec<ApiError>>::deserialize(d)?.unwrap_or_default())
}

impl<T> Envelope<T> {
    /// The result and pagination, or the errors when `success` is false.
    ///
    /// # Errors
    /// The envelope's errors when it reports failure.
    pub fn into_result(self) -> Result<(Option<T>, Option<ResultInfo>), Vec<ApiError>> {
        if self.success {
            Ok((self.result, self.result_info))
        } else {
            Err(self.errors)
        }
    }
}

/// Parses a response body and unwraps the envelope to its result.
///
/// # Errors
/// A JSON error, or the API's errors when `success` is false.
pub fn unwrap<T: DeserializeOwned>(body: &[u8]) -> Result<(Option<T>, Option<ResultInfo>), String> {
    let env: Envelope<T> = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    env.into_result().map_err(|errs| {
        errs.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tolerates_null_messages() {
        let body = br#"{"success":true,"errors":[],"messages":null,"result":{"id":"x"}}"#;
        let (r, info) = unwrap::<serde_json::Value>(body).unwrap();
        assert_eq!(r.unwrap()["id"], "x");
        assert!(info.is_none());
    }

    #[test]
    fn reports_errors() {
        let body = br#"{"success":false,"errors":[{"code":10000,"message":"Authentication error"}],"messages":[],"result":null}"#;
        let err = unwrap::<serde_json::Value>(body).unwrap_err();
        assert_eq!(err, "10000: Authentication error");
    }

    #[test]
    fn string_messages() {
        let env: Envelope<serde_json::Value> =
            serde_json::from_str(r#"{"success":true,"errors":[],"messages":["ok"],"result":null}"#)
                .unwrap();
        assert_eq!(env.messages[0].message, "ok");
    }

    #[test]
    fn total_count_without_total_pages() {
        let more = ResultInfo {
            page: Some(1),
            per_page: Some(1),
            count: Some(1),
            total_count: Some(2),
            ..Default::default()
        };
        assert_eq!(more.next(), Some(Page::Number(2)));
        let last = ResultInfo {
            page: Some(2),
            ..more
        };
        assert_eq!(last.next(), None);
    }

    #[test]
    fn counts_as_floats() {
        let info: ResultInfo =
            serde_json::from_str(r#"{"page":1.0,"per_page":20.0,"total_pages":2.0}"#).unwrap();
        assert_eq!(info.next(), Some(Page::Number(2)));
    }

    #[test]
    fn page_and_cursor_pagination() {
        let p = ResultInfo {
            page: Some(1),
            per_page: Some(20),
            total_pages: Some(3),
            ..Default::default()
        };
        assert_eq!(p.next(), Some(Page::Number(2)));
        let last = ResultInfo {
            page: Some(3),
            total_pages: Some(3),
            ..Default::default()
        };
        assert_eq!(last.next(), None);
        let c = ResultInfo {
            cursor: Some("abc".into()),
            ..Default::default()
        };
        assert_eq!(c.next(), Some(Page::Cursor("abc".into())));
    }
}
