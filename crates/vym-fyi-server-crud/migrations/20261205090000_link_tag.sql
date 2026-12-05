-- A caller-supplied label on a short link, so a tenant can list and filter its own links by it.
ALTER TABLE short_links ADD COLUMN IF NOT EXISTS tag text;

-- Listing a tenant's links by tag; the redirect path (by slug) is unchanged.
CREATE INDEX IF NOT EXISTS short_links_tenant_tag_idx ON short_links (tenant_id, tag);
