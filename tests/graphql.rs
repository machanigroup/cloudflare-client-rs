// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The GraphQL analytics queries against a local mock server answering with
//! recorded responses (tests/fixtures/graphql, example values). No live calls.

#![cfg(feature = "graphql-analytics")]

use chrono::{TimeZone, Utc};
use cloudflare_client::graphql::{
    Analytics, Error, R2_FREE_CLASS_A_PER_MONTH, R2Class, WORKERS_FREE_DAILY_REQUESTS,
    daily_requests, last_days, r2_latest_storage_bytes, r2_operations_by_class,
};
use cloudflare_client::{Auth, http_client};
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ACCOUNT: &str = "023e105f4ecef8ad9ca31a8372d0c353";

fn fixture(name: &str) -> String {
    let p = format!(
        "{}/tests/fixtures/graphql/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

/// A mock that answers `fixture` to a query for `dataset`, only with the
/// token and the account's variables.
async fn serve(dataset: &str, fixture_name: &str) -> (MockServer, Analytics) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/client/v4/graphql"))
        .and(header("authorization", "Bearer test-token"))
        .and(body_partial_json(serde_json::json!({
            "variables": {
                "accountTag": ACCOUNT,
                "since": "2026-03-14T00:00:00Z",
                "until": "2026-03-16T00:00:00Z",
                "limit": 10000
            }
        })))
        .and(QueryNames(dataset.to_string()))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(fixture(fixture_name), "application/json"),
        )
        .expect(1)
        .mount(&server)
        .await;
    let http = http_client(&Auth::ApiToken("test-token".into())).unwrap();
    let base = format!("{}/client/v4", server.uri());
    (server, Analytics::new(&base, http))
}

/// Matches a GraphQL body whose query names the dataset.
struct QueryNames(String);
impl wiremock::Match for QueryNames {
    fn matches(&self, request: &wiremock::Request) -> bool {
        serde_json::from_slice::<serde_json::Value>(&request.body)
            .ok()
            .and_then(|b| b["query"].as_str().map(|q| q.contains(&self.0)))
            .unwrap_or(false)
    }
}

fn window() -> (chrono::DateTime<Utc>, chrono::DateTime<Utc>) {
    last_days(2, Utc.with_ymd_and_hms(2026, 3, 15, 13, 45, 0).unwrap())
}

#[tokio::test]
async fn workers_requests_per_script_per_day_against_the_free_limit() {
    let (_server, analytics) = serve("workersInvocationsAdaptive", "workers_daily.json").await;
    let (since, until) = window();
    let rows = analytics
        .workers_daily(ACCOUNT, since, until)
        .await
        .unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0].script_name, "example-site");
    assert_eq!(
        (rows[0].requests, rows[0].errors, rows[0].subrequests),
        (61234, 12, 30411)
    );
    let days = daily_requests(&rows);
    assert_eq!(days["2026-03-14"], 81_745);
    assert_eq!(days["2026-03-15"], 108_007);
    let over: Vec<&String> = days
        .iter()
        .filter(|(_, r)| **r > WORKERS_FREE_DAILY_REQUESTS)
        .map(|(d, _)| d)
        .collect();
    assert_eq!(over, ["2026-03-15"]);
}

#[tokio::test]
async fn r2_operations_summed_by_billing_class() {
    let (_server, analytics) = serve("r2OperationsAdaptiveGroups", "r2_operations.json").await;
    let (since, until) = window();
    let rows = analytics
        .r2_operations(ACCOUNT, since, until)
        .await
        .unwrap();
    assert_eq!(rows.len(), 5);
    let by = r2_operations_by_class(&rows);
    assert_eq!(by[&R2Class::A], 1_550);
    assert_eq!(by[&R2Class::B], 48_002);
    assert_eq!(by[&R2Class::Free], 30);
    assert!(by[&R2Class::A] < R2_FREE_CLASS_A_PER_MONTH);
}

#[tokio::test]
async fn r2_storage_latest_day() {
    let (_server, analytics) = serve("r2StorageAdaptiveGroups", "r2_storage.json").await;
    let (since, until) = window();
    let rows = analytics.r2_storage(ACCOUNT, since, until).await.unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(r2_latest_storage_bytes(&rows), 2_100_151_000 + 900_004_000);
}

#[tokio::test]
async fn graphql_errors_are_reported() {
    let (_server, analytics) = serve("workersInvocationsAdaptive", "errors.json").await;
    let (since, until) = window();
    let err = analytics
        .workers_daily(ACCOUNT, since, until)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::GraphQl(m) if m == ["not authorized for that account"]));
}

#[tokio::test]
async fn an_account_the_token_cannot_see_has_no_rows() {
    let (_server, analytics) = serve("r2StorageAdaptiveGroups", "no_account.json").await;
    let (since, until) = window();
    assert!(
        analytics
            .r2_storage(ACCOUNT, since, until)
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn http_errors_keep_the_status() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(403).set_body_string("forbidden"))
        .mount(&server)
        .await;
    let http = http_client(&Auth::OAuth("oauth-token".into())).unwrap();
    let analytics = Analytics::new(&server.uri(), http);
    let (since, until) = window();
    let err = analytics
        .workers_daily(ACCOUNT, since, until)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Status(403, ref b) if b == "forbidden"));
}
