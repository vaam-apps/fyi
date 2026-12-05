//! The `shorten` procedure: create a link, choosing the slug when the caller gives none.

use cratestack::{CratestackContext, CratestackError};
use vym_fyi_model::services::slug::generate_slug;

use crate::schema::{self, CreateLinkInput, Link, procedures::ProcedureRegistry};

/// A slug is at least this long when the server picks it.
const GENERATED_SLUG_LEN: usize = 6;
/// A generated slug that collides with an existing one is drawn again, this many times at most.
const MAX_SLUG_ATTEMPTS: usize = 5;

/// What the procedures need: nothing (every call carries the database and the caller).
#[derive(Clone, Default)]
pub struct Procedures;

impl ProcedureRegistry for Procedures {
    async fn shorten(
        &self,
        db: &schema::Cratestack,
        ctx: &CratestackContext,
        args: schema::procedures::shorten::Args,
        _authorized: schema::procedures::shorten::Authorized,
    ) -> Result<Link, CratestackError> {
        let input = args.args;
        // An expiry that has passed would make a dead link: refuse it rather than create it.
        if input
            .expiresAt
            .is_some_and(|at| at <= cratestack::DateTime::now())
        {
            return Err(CratestackError::Validation(
                "expiresAt must be in the future".to_owned(),
            ));
        }
        let given = input
            .slug
            .as_deref()
            .map(str::trim)
            .filter(|slug| !slug.is_empty())
            .map(str::to_owned);

        // A slug the caller chose is created once: a taken slug is a conflict, never an overwrite.
        if let Some(slug) = given {
            return create(db, ctx, slug, &input).await;
        }
        let mut last = None;
        for _ in 0..MAX_SLUG_ATTEMPTS {
            match create(db, ctx, generate_slug(GENERATED_SLUG_LEN), &input).await {
                Err(CratestackError::Conflict(message)) => last = Some(message),
                other => return other,
            }
        }
        Err(CratestackError::Conflict(last.unwrap_or_else(|| {
            "no free slug after several attempts".to_owned()
        })))
    }
}

async fn create(
    db: &schema::Cratestack,
    ctx: &CratestackContext,
    slug: String,
    input: &schema::ShortenInput,
) -> Result<Link, CratestackError> {
    db.link()
        .create(CreateLinkInput {
            slug,
            targetUrl: input.targetUrl.clone(),
            expiresAt: input.expiresAt,
            tag: input.tag.clone(),
        })
        .run(ctx)
        .await
}
