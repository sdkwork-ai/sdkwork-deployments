# Common seed scripts

Locale-agnostic, OEM-neutral seed SQL referenced from
`seeds/seed.manifest.json` profiles.

- `015_deploy_application_scaffold_categories.sql` — baseline deployment marketplace
  categories for the platform tenant. It is part of every profile (including
  `minimal`) because the publish API requires a category before a tenant can
  create its first template.

OEM-specific download catalog data lives under `seeds/oems/<key>/` and is
declared by `seeds/seed.manifest.json` profile `oems` entries. The BirdCoder
download catalog is the `birdcoder` OEM seed set (`010` core plus `011..014`
environment overrides); an OEM binding without authored catalog rows runs only
the shared seeds above.

OEM and environment profile selection follows `DATABASE_FRAMEWORK_SPEC.md`
sections 6.4/8.5: pass `--oem-domain <domain>` or set `SDKWORK_OEM_DOMAIN`, and
select the environment profile with `SDKWORK_DATABASE_SEED_PROFILE`.
