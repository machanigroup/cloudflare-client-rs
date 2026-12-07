// Copyright 2026 Machani Group
// SPDX-License-Identifier: Apache-2.0

//! The generated clients, one module per area. Written by `cargo xtask generate`.

#[cfg(feature = "tokens")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod tokens;

#[cfg(feature = "members")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod members;

#[cfg(feature = "accounts")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod accounts;

#[cfg(feature = "dns")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod dns;

#[cfg(feature = "zones")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod zones;

#[cfg(feature = "workers-builds")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod workers_builds;

#[cfg(feature = "workers")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod workers;

#[cfg(feature = "r2")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod r2;

#[cfg(feature = "kv")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod kv;

#[cfg(feature = "hyperdrive")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod hyperdrive;

#[cfg(feature = "rulesets")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod rulesets;

#[cfg(feature = "pages")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod pages;

#[cfg(feature = "d1")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod d1;

#[cfg(feature = "queues")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod queues;

#[cfg(feature = "ssl")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod ssl;

#[cfg(feature = "zone-settings")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod zone_settings;

#[cfg(feature = "cache")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod cache;

#[cfg(feature = "registrar")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod registrar;

#[cfg(feature = "email-routing")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod email_routing;

#[cfg(feature = "waf")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod waf;

#[cfg(feature = "api-shield")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod api_shield;

#[cfg(feature = "load-balancers")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod load_balancers;

#[cfg(feature = "access")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod access;

#[cfg(feature = "gateway")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod gateway;

#[cfg(feature = "devices")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod devices;

#[cfg(feature = "tunnels")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod tunnels;

#[cfg(feature = "intel")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod intel;

#[cfg(feature = "magic")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod magic;

#[cfg(feature = "addressing")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod addressing;

#[cfg(feature = "ai")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod ai;

#[cfg(feature = "ai-gateway")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod ai_gateway;

#[cfg(feature = "email-security")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod email_security;

#[cfg(feature = "realtime")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod realtime;

#[cfg(feature = "stream")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod stream;

#[cfg(feature = "images")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod images;

#[cfg(feature = "workflows")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod workflows;

#[cfg(feature = "pipelines")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod pipelines;

#[cfg(feature = "containers")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod containers;

#[cfg(feature = "secrets-store")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod secrets_store;

#[cfg(feature = "logs")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod logs;

#[cfg(feature = "alerting")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod alerting;

#[cfg(feature = "analytics")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod analytics;

#[cfg(feature = "billing")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod billing;

#[cfg(feature = "radar")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod radar;

#[cfg(feature = "spectrum")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod spectrum;

#[cfg(feature = "waiting-rooms")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod waiting_rooms;

#[cfg(feature = "page-shield")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod page_shield;

#[cfg(feature = "bot-management")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod bot_management;

#[cfg(feature = "rules")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod rules;

#[cfg(feature = "custom-pages")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod custom_pages;

#[cfg(feature = "iam")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod iam;

#[cfg(feature = "web3")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod web3;

#[cfg(feature = "other")]
#[allow(warnings, clippy::all, clippy::pedantic, rustdoc::all)]
pub mod other;
