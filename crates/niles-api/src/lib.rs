//! niles-api — HTTP API surface over the device registry.
//!
//! Provides read and write endpoints for device state, a
//! health check, a live WebSocket event stream, and a Linear webhook.
//!
//! ```text
//! GET  /healthz                 -> 200 "ok"
//! GET  /devices                 -> JSON array of all devices
//! GET  /rooms/{room}            -> JSON array of devices in that room
//! POST /rooms/{room}/{device}   -> 202 Accepted (set light state)
//! GET  /events/stream           -> WebSocket upgrade (live event stream)
//! GET  /config                  -> effective config + overrides + reload info
//! PATCH /config                 -> merge a partial config document
//! DELETE /config/{path}         -> drop one override (dotted path)
//! GET  /config/history          -> recorded changes, oldest first
//! POST /config/undo             -> walk back one change
//! POST /webhooks/linear         -> 200 OK (Linear webhook)
//! GET  /plugins                 -> installed plugins and how each is doing
//! POST /plugins/install/preview -> download and check a GitHub release (see `plugins`)
//! GET  /me/strava               -> the signed-in person's own Strava (see `training`)
//! GET  /me/approvals            -> what waits for their yes (see `approvals`)
//! ```

pub mod api_token;
pub mod approvals;
pub mod artifacts;
pub mod auth;
pub mod automations;
pub mod browser;
pub mod calendars;
pub mod captures;
pub mod chat;
pub mod chat_attachments;
pub mod chat_turns;
pub mod chatgpt;
pub mod climate;
pub mod config;
#[cfg(test)]
mod config_tests;
pub mod dto;
pub mod events;
pub mod groceries;
pub mod handlers;
pub mod household;
pub mod integrations;
pub mod login_icons;
pub mod logins;
pub mod logs;
pub mod me;
pub mod memory;
pub mod menus;
pub mod music;
pub mod notifications;
pub mod personal_servers;
pub mod places;
pub mod plugins;
pub mod podcasts;
pub mod presence;
pub mod publish;
pub mod push;
pub mod scenes;
pub mod schedules;
pub mod secrets;
pub mod server;
pub mod skills;
pub mod speakers;
pub mod state;
pub mod system;
pub mod tool_servers;
pub mod training;
pub mod tv;
pub mod update;
pub mod voices;
#[cfg(feature = "ui")]
pub mod web;
pub mod web_search;
pub mod webhook;

pub use publish::DevicePublisher;
pub use secrets::SecretStore;
pub use server::{router, serve};
pub use state::{AppState, LinearWebhookState};
pub use system::{Boot, CutShort, Restart, Supervisor, UnderWay};
