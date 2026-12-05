use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    version,
    name = "vym-fyi-client",
    about = "CLI client for the vymalo URL shortener"
)]
pub struct Opt {
    /// Path to config.yaml (can also be set via VYM_FYI_CONFIG).
    #[arg(long, short, env = "VYM_FYI_CONFIG", default_value = "config.yaml")]
    pub config: PathBuf,

    /// Client id to use from the `clients` map (can also be set via VYM_FYI_CLIENT).
    /// If omitted and --use-master is set, only the master_api_key is used.
    #[arg(long, short = 'i', env = "VYM_FYI_CLIENT")]
    pub client: String,

    /// Use the master API key instead of the client's API key when available.
    #[arg(long)]
    pub use_master: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Check connectivity to the CRUD server using the selected client.
    Ping,

    /// Create a short link; the server picks the slug when none is given.
    LinksCreate {
        /// Optional slug part of the short URL (e.g. 'promo-2025'). A slug that is taken is a conflict.
        #[arg(long)]
        slug: Option<String>,

        /// Target URL that the slug should redirect to.
        #[arg(long)]
        target: String,

        /// The link stops redirecting after this instant (RFC 3339, e.g. 2030-01-01T00:00:00Z).
        #[arg(long = "expires-at")]
        expires_at: Option<String>,

        /// A label of your own (at most 64 characters), to find your links by.
        #[arg(long)]
        tag: Option<String>,
    },

    /// List your short links, newest first, with optional filters.
    LinksList {
        /// The most links to return.
        #[arg(long)]
        limit: Option<u32>,

        /// How many links to skip.
        #[arg(long)]
        offset: Option<u32>,

        /// Only links with exactly this tag.
        #[arg(long)]
        tag: Option<String>,

        /// Only active (true) or deactivated (false) links.
        #[arg(long)]
        active: Option<bool>,
    },

    /// Change a link's target, expiry, tag or active flag. A flag left out stays as it is.
    LinksUpdate {
        /// The slug of the link to change.
        #[arg(long)]
        slug: String,

        #[arg(long)]
        target: Option<String>,

        /// A new expiry (RFC 3339).
        #[arg(long = "expires-at", conflicts_with = "no_expiry")]
        expires_at: Option<String>,

        /// Remove the expiry: the link never expires.
        #[arg(long = "no-expiry")]
        no_expiry: bool,

        #[arg(long, conflicts_with = "clear_tag")]
        tag: Option<String>,

        /// Remove the tag.
        #[arg(long = "clear-tag")]
        clear_tag: bool,

        #[arg(long)]
        active: Option<bool>,
    },

    /// Delete a link: its slug stops redirecting.
    LinksDelete {
        /// The slug of the link to delete.
        #[arg(long)]
        slug: String,
    },
}
