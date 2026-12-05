//! The CRUD service of vym.fyi: the `Link` schema served by CrateStack, behind an auth provider that
//! knows API keys and, optionally, a trusted upstream identity header.

pub mod app;
pub mod auth;
pub mod handlers;
pub mod models;
pub mod procedures;
pub mod request_checks;
pub mod schema;
pub mod trusted_identity;
