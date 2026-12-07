// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The generated clients end to end against a local mock server (wiremock)
//! answering with recorded responses (tests/fixtures, example values): the
//! request each method sends (path, Bearer token, query) and the typed value
//! it returns. No live API calls.

#![cfg(all(
    feature = "workers",
    feature = "hyperdrive",
    feature = "zones",
    feature = "dns"
))]

use std::num::NonZeroU64;

use cloudflare_client::{Auth, Page, ResultInfo, dns, http_client, hyperdrive, workers, zones};
use serde_json::Value;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ACCOUNT: &str = "01a7362d577a6c3019a474fd6f485823";
const ZONE: &str = "023e105f4ecef8ad9ca31a8372d0c353";
const TOKEN: &str = "test-token";

fn fixture(name: &str) -> String {
    let p = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn ok(name: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(fixture(name), "application/json")
}

/// A GET mock for `route` that only answers with the token.
async fn get(server: &MockServer, route: &str, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path(route))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .respond_with(response)
        .expect(1)
        .mount(server)
        .await;
}

fn http() -> reqwest::Client {
    http_client(&Auth::ApiToken(TOKEN.into())).unwrap()
}

fn json<T: serde::Serialize>(v: &T) -> Value {
    serde_json::to_value(v).unwrap()
}

#[tokio::test]
async fn worker_scripts_list() {
    let server = MockServer::start().await;
    get(
        &server,
        &format!("/accounts/{ACCOUNT}/workers/scripts"),
        ok("workers_scripts_list.json"),
    )
    .await;
    let c = workers::Client::new_with_client(&server.uri(), http());
    let acc: workers::types::WorkersIdentifier = ACCOUNT.parse().unwrap();
    let r = c
        .worker_script_list_workers(&acc, None)
        .await
        .unwrap()
        .into_inner();
    assert_eq!(json(&r)["result"][0]["id"], "my-worker");
}

#[tokio::test]
async fn worker_script_settings_and_bindings() {
    let server = MockServer::start().await;
    get(
        &server,
        &format!("/accounts/{ACCOUNT}/workers/scripts/my-worker/settings"),
        ok("workers_script_settings.json"),
    )
    .await;
    let c = workers::Client::new_with_client(&server.uri(), http());
    let acc: workers::types::WorkersIdentifier = ACCOUNT.parse().unwrap();
    let script: workers::types::WorkersScriptName = "my-worker".parse().unwrap();
    let r = c
        .worker_script_get_settings(&acc, &script)
        .await
        .unwrap()
        .into_inner();
    let bindings = json(&r)["result"]["bindings"].clone();
    let types: Vec<&str> = bindings
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["type"].as_str().unwrap())
        .collect();
    assert!(types.contains(&"images") && types.contains(&"ratelimit") && types.contains(&"json"));
}

#[tokio::test]
async fn custom_domains_with_null_messages() {
    let server = MockServer::start().await;
    get(
        &server,
        &format!("/accounts/{ACCOUNT}/workers/domains"),
        ok("workers_domains_list_messages_null.json"),
    )
    .await;
    let c = workers::Client::new_with_client(&server.uri(), http());
    let acc: workers::types::WorkersIdentifier = ACCOUNT.parse().unwrap();
    let r = c
        .workers_domains_list(&acc, None, None, None, None, None, None, None)
        .await
        .unwrap()
        .into_inner();
    assert_eq!(json(&r)["result"][0]["hostname"], "app.example.com");
}

#[tokio::test]
async fn workers_dev_subdomain() {
    let server = MockServer::start().await;
    get(
        &server,
        &format!("/accounts/{ACCOUNT}/workers/subdomain"),
        ok("workers_subdomain.json"),
    )
    .await;
    let c = workers::Client::new_with_client(&server.uri(), http());
    let acc: workers::types::WorkersIdentifier = ACCOUNT.parse().unwrap();
    let r = c
        .worker_subdomain_get_subdomain(&acc)
        .await
        .unwrap()
        .into_inner();
    assert_eq!(json(&r)["result"]["subdomain"], "example-subdomain");
}

#[tokio::test]
async fn zones_send_integer_pagination() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/zones"))
        .and(query_param("page", "2"))
        .and(query_param("per_page", "50"))
        .and(header("authorization", format!("Bearer {TOKEN}").as_str()))
        .respond_with(ok("zones_list_minimal.json"))
        .expect(1)
        .mount(&server)
        .await;
    let c = zones::Client::new_with_client(&server.uri(), http());
    let r = c
        .zones_get(
            None,
            None,
            None,
            None,
            None,
            None,
            NonZeroU64::new(2),
            Some(50),
            None,
            None,
        )
        .await
        .unwrap()
        .into_inner();
    assert_eq!(json(&r)["result"][0]["name"], "example.com");
}

#[tokio::test]
async fn api_errors_come_back_typed() {
    let server = MockServer::start().await;
    get(
        &server,
        "/zones",
        ResponseTemplate::new(403)
            .set_body_raw(fixture("error_authentication.json"), "application/json"),
    )
    .await;
    let c = zones::Client::new_with_client(&server.uri(), http());
    let err = c
        .zones_get(None, None, None, None, None, None, None, None, None, None)
        .await
        .unwrap_err();
    match err {
        progenitor_client::Error::ErrorResponse(r) => {
            assert_eq!(r.status().as_u16(), 403);
            let body = json(&r.into_inner());
            assert_eq!(body["errors"][0]["code"], 10000);
        }
        other => panic!("expected an error response, got {other:?}"),
    }
}

#[tokio::test]
async fn hyperdrive_pages_through_result_info() {
    let server = MockServer::start().await;
    let route = format!("/accounts/{ACCOUNT}/hyperdrive/configs");
    for (page, file) in [
        ("1", "hyperdrive_list_page1.json"),
        ("2", "hyperdrive_list_page2.json"),
    ] {
        Mock::given(method("GET"))
            .and(path(route.as_str()))
            .and(query_param("page", page))
            .respond_with(ok(file))
            .expect(1)
            .mount(&server)
            .await;
    }
    let c = hyperdrive::Client::new_with_client(&server.uri(), http());
    let acc: hyperdrive::types::HyperdriveIdentifier = ACCOUNT.parse().unwrap();
    let mut names = Vec::new();
    let mut page = NonZeroU64::new(1);
    while let Some(p) = page {
        let r = match c.list_hyperdrive(&acc, Some(p), None).await {
            Ok(r) => json(&r.into_inner()),
            Err(e) => {
                let seen: Vec<String> = server
                    .received_requests()
                    .await
                    .unwrap_or_default()
                    .iter()
                    .map(|r| r.url.to_string())
                    .collect();
                panic!("{e}; requests: {seen:?}");
            }
        };
        names.extend(
            r["result"]
                .as_array()
                .unwrap()
                .iter()
                .map(|h| h["name"].as_str().unwrap().to_string()),
        );
        let info: ResultInfo = serde_json::from_value(r["result_info"].clone()).unwrap();
        page = match info.next() {
            Some(Page::Number(n)) => NonZeroU64::new(n),
            _ => None,
        };
    }
    assert_eq!(names, ["example-hyperdrive", "example-hyperdrive-2"]);
}

#[tokio::test]
async fn dns_records_with_caa_https_svcb() {
    let server = MockServer::start().await;
    get(
        &server,
        &format!("/zones/{ZONE}/dns_records"),
        ok("dns_records_caa_https_svcb.json"),
    )
    .await;
    let c = dns::Client::new_with_client(&server.uri(), http());
    let zone: dns::types::DnsRecordsIdentifier = ZONE.parse().unwrap();
    let r = c
        .dns_records_for_a_zone_list_dns_records(
            &zone, None, None, None, None, None, None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None, None, None, None,
        )
        .await
        .unwrap()
        .into_inner();
    let types: Vec<String> = json(&r)["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["type"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(types, ["CAA", "HTTPS", "SVCB", "A"]);
}

#[cfg(feature = "workers-builds")]
#[tokio::test]
async fn workers_builds_triggers() {
    use cloudflare_client::workers_builds;
    let server = MockServer::start().await;
    let script = "2f3c9b1e6d4a4f0e8b7c5a9d1e2f3a4b";
    get(
        &server,
        &format!("/accounts/{ACCOUNT}/builds/workers/{script}/triggers"),
        ok("workers_builds_triggers_by_script.json"),
    )
    .await;
    let c = workers_builds::Client::new_with_client(&server.uri(), http());
    let acc: workers_builds::types::BuildsAccountId = ACCOUNT.parse().unwrap();
    let id: workers_builds::types::BuildsExternalScriptId = script.parse().unwrap();
    let r = c
        .list_triggers_by_script(&acc, &id)
        .await
        .unwrap()
        .into_inner();
    assert_eq!(json(&r)["result"][0]["trigger_name"], "Deploy production");
}
