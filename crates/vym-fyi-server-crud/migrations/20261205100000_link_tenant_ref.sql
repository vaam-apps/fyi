-- The CRUD API reads a link's tenant as text (`tenant_ref`): CrateStack's row policies compare text,
-- not uuid. `tenant_id` (uuid, foreign key to `tenants`) stays, so the redirect service and the
-- tenant sync see the table as before; a trigger keeps the two in step.
ALTER TABLE short_links ADD COLUMN IF NOT EXISTS tenant_ref text;

UPDATE short_links SET tenant_ref = COALESCE(tenant_id::text, '') WHERE tenant_ref IS NULL;
ALTER TABLE short_links ALTER COLUMN tenant_ref SET NOT NULL;

CREATE OR REPLACE FUNCTION short_links_tenant_ref() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    -- The cast fails on text that is not a uuid, and the foreign key then fails on an unknown tenant.
    NEW.tenant_id := NEW.tenant_ref::uuid;
    RETURN NEW;
END
$$;

DROP TRIGGER IF EXISTS short_links_tenant_ref ON short_links;
CREATE TRIGGER short_links_tenant_ref
    BEFORE INSERT OR UPDATE OF tenant_ref ON short_links
    FOR EACH ROW EXECUTE FUNCTION short_links_tenant_ref();

-- Listing a tenant's links by tag.
CREATE INDEX IF NOT EXISTS short_links_tenant_ref_tag_idx ON short_links (tenant_ref, tag);
