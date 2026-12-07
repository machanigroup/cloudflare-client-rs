// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! Cloudflare's GraphQL Analytics API (not in the OpenAPI spec), for daily
//! Worker requests against the Workers Free limit and R2 usage against the
//! R2 free tier. Hand-written: three typed queries and the free-tier sums.
//!
//! ```no_run
//! # async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
//! use cloudflare_client::graphql::{Analytics, WORKERS_FREE_DAILY_REQUESTS, daily_requests};
//! use cloudflare_client::{Auth, DEFAULT_BASE_URL, http_client};
//!
//! let http = http_client(&Auth::ApiToken(std::env::var("CLOUDFLARE_API_TOKEN")?))?;
//! let analytics = Analytics::new(DEFAULT_BASE_URL, http);
//! let (since, until) = cloudflare_client::graphql::last_days(7, chrono::Utc::now());
//! let rows = analytics.workers_daily("<account id>", since, until).await?;
//! for (day, requests) in daily_requests(&rows) {
//!     let used = requests as f64 / WORKERS_FREE_DAILY_REQUESTS as f64;
//!     println!("{day}: {requests} requests, {:.0}% of the Free limit", used * 100.0);
//! }
//! # Ok(()) }
//! ```

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, NaiveTime, SecondsFormat, Utc};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Workers Free: requests per account per day. The day resets at 00:00 UTC.
pub const WORKERS_FREE_DAILY_REQUESTS: u64 = 100_000;
/// R2 free tier: storage, in bytes per month (10 GB-month).
pub const R2_FREE_STORAGE_BYTES: u64 = 10 * 1_000_000_000;
/// R2 free tier: Class A operations per month.
pub const R2_FREE_CLASS_A_PER_MONTH: u64 = 1_000_000;
/// R2 free tier: Class B operations per month.
pub const R2_FREE_CLASS_B_PER_MONTH: u64 = 10_000_000;

/// Most rows one query returns; Cloudflare's limit for these datasets.
pub const ROW_LIMIT: u32 = 10_000;

/// Worker invocations, per script per day.
pub const WORKERS_DAILY_QUERY: &str = r"query WorkersDaily($accountTag: string, $since: Time, $until: Time, $limit: uint64) {
  viewer {
    accounts(filter: {accountTag: $accountTag}) {
      workersInvocationsAdaptive(
        limit: $limit
        filter: {datetime_geq: $since, datetime_lt: $until}
        orderBy: [date_ASC, scriptName_ASC]
      ) {
        sum { requests errors subrequests }
        dimensions { date scriptName }
      }
    }
  }
}";

/// R2 operations, per bucket, action and day.
pub const R2_OPERATIONS_QUERY: &str = r"query R2Operations($accountTag: string, $since: Time, $until: Time, $limit: uint64) {
  viewer {
    accounts(filter: {accountTag: $accountTag}) {
      r2OperationsAdaptiveGroups(
        limit: $limit
        filter: {datetime_geq: $since, datetime_lt: $until}
        orderBy: [date_ASC]
      ) {
        sum { requests }
        dimensions { date bucketName actionType }
      }
    }
  }
}";

/// R2 storage, the largest value per bucket and day.
pub const R2_STORAGE_QUERY: &str = r"query R2Storage($accountTag: string, $since: Time, $until: Time, $limit: uint64) {
  viewer {
    accounts(filter: {accountTag: $accountTag}) {
      r2StorageAdaptiveGroups(
        limit: $limit
        filter: {datetime_geq: $since, datetime_lt: $until}
        orderBy: [date_ASC]
      ) {
        max { objectCount uploadCount payloadSize metadataSize }
        dimensions { date bucketName }
      }
    }
  }
}";

/// What went wrong.
#[derive(Debug)]
pub enum Error {
    /// The request failed, or the body was not the expected JSON.
    Http(reqwest::Error),
    /// HTTP status other than 2xx, with the body.
    Status(u16, String),
    /// The API answered with GraphQL errors.
    GraphQl(Vec<String>),
    /// The response did not have the expected shape.
    Shape(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Http(e) => write!(f, "graphql request failed: {e}"),
            Self::Status(s, body) => write!(f, "graphql request returned {s}: {body}"),
            Self::GraphQl(m) => write!(f, "graphql errors: {}", m.join("; ")),
            Self::Shape(m) => write!(f, "unexpected graphql response: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        Self::Http(e)
    }
}

/// One script on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkerDay {
    /// The day, `YYYY-MM-DD` (UTC).
    pub date: String,
    /// The Worker script.
    pub script_name: String,
    /// Requests (invocations).
    pub requests: u64,
    /// Invocations that errored.
    pub errors: u64,
    /// Subrequests the script made.
    pub subrequests: u64,
}

/// One R2 action on one bucket on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct R2OperationsDay {
    /// The day, `YYYY-MM-DD` (UTC).
    pub date: String,
    /// The bucket.
    pub bucket_name: String,
    /// The S3-style action (`PutObject`, `GetObject`, ...).
    pub action_type: String,
    /// Requests.
    pub requests: u64,
}

/// One bucket's storage on one day (the day's largest values).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct R2StorageDay {
    /// The day, `YYYY-MM-DD` (UTC).
    pub date: String,
    /// The bucket.
    pub bucket_name: String,
    /// Objects stored.
    pub object_count: u64,
    /// Multipart uploads in progress.
    pub upload_count: u64,
    /// Bytes of object data.
    pub payload_size: u64,
    /// Bytes of object metadata.
    pub metadata_size: u64,
}

/// How R2 bills an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum R2Class {
    /// Class A: writes and lists.
    A,
    /// Class B: reads.
    B,
    /// Not billed (deletes, aborts).
    Free,
    /// An action this crate does not know.
    Unknown,
}

/// The billing class of an R2 action (Cloudflare's R2 pricing page).
#[must_use]
pub fn r2_class(action_type: &str) -> R2Class {
    match action_type {
        "ListBuckets"
        | "PutBucket"
        | "ListObjects"
        | "PutObject"
        | "CopyObject"
        | "CompleteMultipartUpload"
        | "CreateMultipartUpload"
        | "ListMultipartUploads"
        | "UploadPart"
        | "UploadPartCopy"
        | "ListParts"
        | "PutBucketEncryption"
        | "PutBucketCors"
        | "PutBucketLifecycleConfiguration"
        | "LifecycleStorageTierTransition" => R2Class::A,
        "HeadBucket"
        | "HeadObject"
        | "GetObject"
        | "UsageSummary"
        | "GetBucketEncryption"
        | "GetBucketLocation"
        | "GetBucketCors"
        | "GetBucketLifecycleConfiguration" => R2Class::B,
        "DeleteObject" | "DeleteBucket" | "AbortMultipartUpload" | "DeleteObjects" => R2Class::Free,
        _ => R2Class::Unknown,
    }
}

/// Requests per day across every script: what the Workers Free limit counts.
#[must_use]
pub fn daily_requests(rows: &[WorkerDay]) -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    for r in rows {
        *out.entry(r.date.clone()).or_insert(0) += r.requests;
    }
    out
}

/// R2 operations summed by billing class.
#[must_use]
pub fn r2_operations_by_class(rows: &[R2OperationsDay]) -> BTreeMap<R2Class, u64> {
    let mut out = BTreeMap::new();
    for r in rows {
        *out.entry(r2_class(&r.action_type)).or_insert(0) += r.requests;
    }
    out
}

/// Bytes stored (payload and metadata) on the latest day in `rows`, across
/// all buckets: what the R2 storage free tier compares against.
#[must_use]
pub fn r2_latest_storage_bytes(rows: &[R2StorageDay]) -> u64 {
    let Some(last) = rows.iter().map(|r| r.date.as_str()).max() else {
        return 0;
    };
    rows.iter()
        .filter(|r| r.date == last)
        .map(|r| r.payload_size + r.metadata_size)
        .sum()
}

/// The UTC day window `[since, until)` of the `days` days ending with the
/// day `now` falls in (today included).
#[must_use]
pub fn last_days(days: u32, now: DateTime<Utc>) -> (DateTime<Utc>, DateTime<Utc>) {
    let midnight = now.date_naive().and_time(NaiveTime::MIN).and_utc();
    let until = midnight + Duration::days(1);
    (until - Duration::days(i64::from(days.max(1))), until)
}

/// The first day of the month `now` falls in, 00:00 UTC, and the next
/// midnight: the window R2's monthly free tier counts.
#[must_use]
pub fn month_to_date(now: DateTime<Utc>) -> (DateTime<Utc>, DateTime<Utc>) {
    use chrono::Datelike;
    let first = now
        .date_naive()
        .with_day(1)
        .expect("day 1 exists")
        .and_time(NaiveTime::MIN)
        .and_utc();
    (first, last_days(1, now).1)
}

/// The analytics client: Cloudflare's GraphQL endpoint under a base URL.
#[derive(Clone, Debug)]
pub struct Analytics {
    endpoint: String,
    http: reqwest::Client,
}

impl Analytics {
    /// A client for `<base_url>/graphql`, sending requests with `http`
    /// (from [`crate::http_client`]).
    #[must_use]
    pub fn new(base_url: &str, http: reqwest::Client) -> Self {
        Self {
            endpoint: format!("{}/graphql", base_url.trim_end_matches('/')),
            http,
        }
    }

    /// Runs a query and returns its `data`.
    ///
    /// # Errors
    /// A transport error, a non-2xx status, or GraphQL errors.
    pub async fn query(&self, query: &str, variables: Value) -> Result<Value, Error> {
        let response = self
            .http
            .post(&self.endpoint)
            .json(&json!({ "query": query, "variables": variables }))
            .send()
            .await?;
        let status = response.status();
        let body = response.bytes().await?;
        if !status.is_success() {
            return Err(Error::Status(
                status.as_u16(),
                String::from_utf8_lossy(&body).into_owned(),
            ));
        }
        parse_data(&body)
    }

    async fn rows<T: DeserializeOwned>(
        &self,
        query: &str,
        dataset: &str,
        account_tag: &str,
        since: DateTime<Utc>,
        until: DateTime<Utc>,
    ) -> Result<Vec<T>, Error> {
        let data = self
            .query(query, variables(account_tag, since, until))
            .await?;
        groups(&data, dataset)
    }

    /// Requests, errors and subrequests per script per day, for
    /// `[since, until)` (at most [`ROW_LIMIT`] rows).
    ///
    /// # Errors
    /// As [`Analytics::query`].
    pub async fn workers_daily(
        &self,
        account_tag: &str,
        since: DateTime<Utc>,
        until: DateTime<Utc>,
    ) -> Result<Vec<WorkerDay>, Error> {
        let raw: Vec<RawWorker> = self
            .rows(
                WORKERS_DAILY_QUERY,
                "workersInvocationsAdaptive",
                account_tag,
                since,
                until,
            )
            .await?;
        Ok(raw.into_iter().map(Into::into).collect())
    }

    /// R2 requests per bucket, action and day, for `[since, until)`.
    ///
    /// # Errors
    /// As [`Analytics::query`].
    pub async fn r2_operations(
        &self,
        account_tag: &str,
        since: DateTime<Utc>,
        until: DateTime<Utc>,
    ) -> Result<Vec<R2OperationsDay>, Error> {
        let raw: Vec<RawR2Ops> = self
            .rows(
                R2_OPERATIONS_QUERY,
                "r2OperationsAdaptiveGroups",
                account_tag,
                since,
                until,
            )
            .await?;
        Ok(raw.into_iter().map(Into::into).collect())
    }

    /// R2 storage per bucket and day, for `[since, until)`.
    ///
    /// # Errors
    /// As [`Analytics::query`].
    pub async fn r2_storage(
        &self,
        account_tag: &str,
        since: DateTime<Utc>,
        until: DateTime<Utc>,
    ) -> Result<Vec<R2StorageDay>, Error> {
        let raw: Vec<RawR2Storage> = self
            .rows(
                R2_STORAGE_QUERY,
                "r2StorageAdaptiveGroups",
                account_tag,
                since,
                until,
            )
            .await?;
        Ok(raw.into_iter().map(Into::into).collect())
    }
}

/// The variables every query here takes.
#[must_use]
pub fn variables(account_tag: &str, since: DateTime<Utc>, until: DateTime<Utc>) -> Value {
    json!({
        "accountTag": account_tag,
        "since": since.to_rfc3339_opts(SecondsFormat::Secs, true),
        "until": until.to_rfc3339_opts(SecondsFormat::Secs, true),
        "limit": ROW_LIMIT,
    })
}

#[derive(Deserialize)]
struct GraphQlResponse {
    data: Option<Value>,
    #[serde(default)]
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
}

/// The `data` of a GraphQL response body, or its errors.
///
/// # Errors
/// GraphQL errors, or a body that is not a GraphQL response.
pub fn parse_data(body: &[u8]) -> Result<Value, Error> {
    let r: GraphQlResponse =
        serde_json::from_slice(body).map_err(|e| Error::Shape(e.to_string()))?;
    match (r.errors.filter(|e| !e.is_empty()), r.data) {
        (Some(errors), _) => Err(Error::GraphQl(
            errors.into_iter().map(|e| e.message).collect(),
        )),
        (None, Some(data)) if !data.is_null() => Ok(data),
        (None, _) => Err(Error::Shape("no data".into())),
    }
}

/// The rows of `dataset` in `viewer.accounts[0]` (empty when the account
/// is not visible to the token).
fn groups<T: DeserializeOwned>(data: &Value, dataset: &str) -> Result<Vec<T>, Error> {
    let Some(account) = data["viewer"]["accounts"]
        .as_array()
        .and_then(|a| a.first())
    else {
        return Ok(Vec::new());
    };
    match &account[dataset] {
        Value::Null => Ok(Vec::new()),
        rows => serde_json::from_value(rows.clone())
            .map_err(|e| Error::Shape(format!("{dataset}: {e}"))),
    }
}

#[derive(Deserialize)]
struct RawWorker {
    sum: WorkerSum,
    dimensions: DateScript,
}
#[derive(Deserialize)]
struct WorkerSum {
    #[serde(default)]
    requests: u64,
    #[serde(default)]
    errors: u64,
    #[serde(default)]
    subrequests: u64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DateScript {
    date: String,
    script_name: String,
}
impl From<RawWorker> for WorkerDay {
    fn from(r: RawWorker) -> Self {
        Self {
            date: r.dimensions.date,
            script_name: r.dimensions.script_name,
            requests: r.sum.requests,
            errors: r.sum.errors,
            subrequests: r.sum.subrequests,
        }
    }
}

#[derive(Deserialize)]
struct RawR2Ops {
    sum: RequestsSum,
    dimensions: R2OpsDims,
}
#[derive(Deserialize)]
struct RequestsSum {
    #[serde(default)]
    requests: u64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct R2OpsDims {
    date: String,
    bucket_name: String,
    action_type: String,
}
impl From<RawR2Ops> for R2OperationsDay {
    fn from(r: RawR2Ops) -> Self {
        Self {
            date: r.dimensions.date,
            bucket_name: r.dimensions.bucket_name,
            action_type: r.dimensions.action_type,
            requests: r.sum.requests,
        }
    }
}

#[derive(Deserialize)]
struct RawR2Storage {
    max: R2StorageMax,
    dimensions: R2StorageDims,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct R2StorageMax {
    #[serde(default)]
    object_count: u64,
    #[serde(default)]
    upload_count: u64,
    #[serde(default)]
    payload_size: u64,
    #[serde(default)]
    metadata_size: u64,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct R2StorageDims {
    date: String,
    bucket_name: String,
}
impl From<RawR2Storage> for R2StorageDay {
    fn from(r: RawR2Storage) -> Self {
        Self {
            date: r.dimensions.date,
            bucket_name: r.dimensions.bucket_name,
            object_count: r.max.object_count,
            upload_count: r.max.upload_count,
            payload_size: r.max.payload_size,
            metadata_size: r.max.metadata_size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn windows_are_utc_days() {
        let now = Utc.with_ymd_and_hms(2026, 3, 15, 13, 45, 0).unwrap();
        let (since, until) = last_days(7, now);
        assert_eq!(since, Utc.with_ymd_and_hms(2026, 3, 9, 0, 0, 0).unwrap());
        assert_eq!(until, Utc.with_ymd_and_hms(2026, 3, 16, 0, 0, 0).unwrap());
        let (first, end) = month_to_date(now);
        assert_eq!(first, Utc.with_ymd_and_hms(2026, 3, 1, 0, 0, 0).unwrap());
        assert_eq!(end, until);
        assert_eq!(
            variables("acc", since, until)["since"],
            "2026-03-09T00:00:00Z"
        );
    }

    #[test]
    fn classes() {
        assert_eq!(r2_class("PutObject"), R2Class::A);
        assert_eq!(r2_class("GetObject"), R2Class::B);
        assert_eq!(r2_class("DeleteObject"), R2Class::Free);
        assert_eq!(r2_class("SomethingNew"), R2Class::Unknown);
    }

    #[test]
    fn graphql_errors_and_null_data() {
        let e = parse_data(
            br#"{"data":null,"errors":[{"message":"not authorized","path":["viewer"]}]}"#,
        )
        .unwrap_err();
        assert!(matches!(e, Error::GraphQl(m) if m == ["not authorized"]));
        assert!(matches!(
            parse_data(br#"{"data":null,"errors":null}"#),
            Err(Error::Shape(_))
        ));
    }
}
