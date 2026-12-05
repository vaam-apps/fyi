#[macro_use]
extern crate log;

use crate::shared::cli::{Command, Opt};
use crate::shared::config::{ResolvedClient, load_client_config, resolve_client};
use clap::Parser;
use env_logger::{Builder, Env};
use vym_fyi_client::schema::{self, procedures::shorten};
use vym_fyi_client::{api_url, build_client};
use vym_fyi_model::models::errors::{AppError, AppResult};
use vym_fyi_model::services::http_client::HttpClient;

pub mod shared;

/// Entry point: configures logging and runs the app workflow.
#[tokio::main]
async fn main() {
    Builder::from_env(Env::default().default_filter_or("info")).init();

    info!("starting up");

    match app().await {
        Ok(_) => {
            info!("Done!");
        }
        Err(e) => {
            error!("An error occurred during execution: {}", e);
            std::process::exit(1);
        }
    }
}

fn select_api_key(client: &ResolvedClient, use_master: bool) -> &str {
    if use_master {
        client
            .master_api_key
            .as_deref()
            .unwrap_or(&client.entry.api_key)
    } else {
        &client.entry.api_key
    }
}

fn parse_instant(label: &str, raw: &str) -> AppResult<cratestack::DateTime> {
    cratestack::DateTime::parse_rfc3339(raw.trim())
        .map_err(|e| AppError::Config(format!("{label} is not an RFC 3339 timestamp: {e}")))
}

fn call_failed(what: &str, error: impl std::fmt::Display) -> AppError {
    AppError::Server(format!("{what} failed: {error}"))
}

fn print_json<T: serde::Serialize>(value: &T) -> AppResult<()> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|e| AppError::Server(format!("cannot print the answer: {e}")))?;
    println!("{text}");
    Ok(())
}

async fn app() -> AppResult<()> {
    let opt = Opt::try_parse()?;

    let config = load_client_config(&opt.config)?;
    let resolved = resolve_client(&config, &opt.client)?;
    let api_key = select_api_key(&resolved, opt.use_master).to_owned();

    if let Command::Ping = opt.command {
        return ping(&resolved, &api_key).await;
    }

    let base = api_url(&resolved.base_url)
        .map_err(|e| AppError::Config(format!("server.base_url is not a URL: {e}")))?;
    let client = build_client(base, &api_key, &resolved.id);
    let links = client.links();

    match opt.command {
        Command::Ping => Ok(()),
        Command::LinksCreate {
            slug,
            target,
            expires_at,
            tag,
        } => {
            let args = shorten::Args {
                args: schema::ShortenInput {
                    slug,
                    targetUrl: target,
                    expiresAt: expires_at
                        .as_deref()
                        .map(|raw| parse_instant("--expires-at", raw))
                        .transpose()?,
                    tag,
                },
            };
            let link = client
                .procedures()
                .shorten(&args, &[])
                .await
                .map_err(|e| call_failed("create", e))?;
            print_json(&link)
        }
        Command::LinksList {
            limit,
            offset,
            tag,
            active,
        } => {
            let mut query: Vec<(&str, String)> = Vec::new();
            if let Some(limit) = limit {
                query.push(("limit", limit.to_string()));
            }
            if let Some(offset) = offset {
                query.push(("offset", offset.to_string()));
            }
            if let Some(tag) = tag {
                query.push(("tag", tag));
            }
            if let Some(active) = active {
                query.push(("isActive", active.to_string()));
            }
            let query: Vec<(&str, &str)> = query.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let listed = links
                .list(&query, &[])
                .await
                .map_err(|e| call_failed("list", e))?;
            print_json(&listed)
        }
        Command::LinksUpdate {
            slug,
            target,
            expires_at,
            no_expiry,
            tag,
            clear_tag,
            active,
        } => {
            // Absent leaves a field as it is; `Some(None)` clears it.
            let expires_at = match (expires_at.as_deref(), no_expiry) {
                (Some(raw), _) => Some(Some(parse_instant("--expires-at", raw)?)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let tag = match (tag, clear_tag) {
                (Some(tag), _) => Some(Some(tag)),
                (None, true) => Some(None),
                (None, false) => None,
            };
            let input = schema::UpdateLinkInput {
                targetUrl: target,
                isActive: active,
                expiresAt: expires_at,
                tag,
            };
            let link = links
                .update(&slug, &input, &[])
                .await
                .map_err(|e| call_failed("update", e))?;
            print_json(&link)
        }
        Command::LinksDelete { slug } => {
            links
                .delete(&slug, &[])
                .await
                .map_err(|e| call_failed("delete", e))?;
            info!("Deleted {slug}");
            Ok(())
        }
    }
}

async fn ping(client: &ResolvedClient, api_key: &str) -> AppResult<()> {
    let http = HttpClient::global()?;
    let url = format!("{}/health", client.base_url.trim_end_matches('/'));

    info!("Pinging CRUD server at {}", url);

    let response = http
        .client()
        .get(&url)
        .header("X-API-Key", api_key)
        .header("X-Client-Id", &client.id)
        .send()
        .await?;
    info!("Received status: {}", response.status());

    Ok(())
}
