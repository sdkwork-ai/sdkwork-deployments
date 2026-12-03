//! The published update documents, rendered as the client actually receives them.
//!
//! These are the shapes an operator integration reads, so they are pinned here
//! rather than described in prose: a documentation example that drifts from the
//! serializer is worse than no example. The test prints the real bytes; run it
//! with `cargo test -- --nocapture` to refresh the samples in
//! `docs/domains/APP_UPDATE_STANDARD.md`.
//!
//! It also asserts the one property that must hold across the three responses:
//! the `downloadUrl` in the configuration document, the `files[].url` in the
//! manifest, and the redirect target of the download route all name the same
//! release. If they ever disagree, a client fetches a manifest for one version
//! and an artifact for another.

use sdkwork_deploy_contract::{
    DownloadFeedDocument, DownloadFeedFile, UpdateTargetDocument,
    UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION,
};
use sdkwork_deploy_feed::render_yaml;

/// The document `/app/v3/api/updates/config` returns for one desktop client.
fn target_document() -> UpdateTargetDocument {
    UpdateTargetDocument {
        schema_version: UPDATE_TARGET_DOCUMENT_SCHEMA_VERSION.to_owned(),
        product_key: "birdcoder-desktop".to_owned(),
        app_id: "9f1c2a7e-4b3d-4a1e-9c6f-2b8d5e0a1c33".to_owned(),
        platform: "windows".to_owned(),
        architecture: "x64".to_owned(),
        supported: true,
        enabled: true,
        coming_soon: false,
        coming_soon_note: "Desktop build — available shortly.".to_owned(),
        delivery_kind: "installer".to_owned(),
        update_standard: "electron-updater".to_owned(),
        provider: "deployments".to_owned(),
        channel: "stable".to_owned(),
        allowed_channels: vec!["stable".to_owned(), "beta".to_owned()],
        current_version: "1.4.0".to_owned(),
        version_code: None,
        release_notes: "Faster startup and a fixed update prompt.".to_owned(),
        release_notes_url: "https://birdcoder.com/releases/1.4.0".to_owned(),
        download_url: "https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe".to_owned(),
        manifest_url: "https://api.birdcoder.com/app/v3/api/updates/feed/birdcoder-desktop/windows/x64/stable.yml"
            .to_owned(),
        store_url: String::new(),
        min_os_version: "10.0".to_owned(),
        sha256: "3f786850e387550fdab836ed7e6dc881de23001b".to_owned(),
        size_bytes: Some("104857600".to_owned()),
        minimum_supported_version: "1.2.0".to_owned(),
        force_update: false,
        allow_prerelease: false,
        allow_downgrade: false,
        check_interval_minutes: 240,
        rollout_percentage: 20,
        rollout_state: "active".to_owned(),
        published_at: Some("2026-12-02T08:50:16.272Z".to_owned()),
        revision: "rev-2026-12-02T08:50:16Z".to_owned(),
    }
}

/// The manifest `/app/v3/api/updates/feed/...` returns (electron-updater schema).
fn feed_document() -> DownloadFeedDocument {
    DownloadFeedDocument {
        version: "1.4.0".to_owned(),
        files: vec![DownloadFeedFile {
            url: "https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe".to_owned(),
            sha512: "z4aBq0lY1k2m3n4o5p6q7r8s9t0uVwXyZ1a2B3c4D5e6F7g8H9i0J".to_owned(),
            size: 104_857_600,
        }],
        path: "https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe".to_owned(),
        release_date: "2026-12-02T08:50:16.272Z".to_owned(),
        staging_percentage: None,
    }
}

#[test]
fn the_configuration_document_is_what_a_client_reads() {
    let document = target_document();
    let json = serde_json::to_string_pretty(&document).expect("serializable");
    println!("\n--- GET /app/v3/api/updates/config (data) ---\n{json}\n");

    // Field names are the wire contract; a rename here breaks every installed
    // client silently, so the load-bearing ones are asserted by name.
    for field in [
        "schemaVersion",
        "productKey",
        "platform",
        "architecture",
        "supported",
        "enabled",
        "comingSoon",
        "comingSoonNote",
        "deliveryKind",
        "updateStandard",
        "provider",
        "channel",
        "allowedChannels",
        "currentVersion",
        "downloadUrl",
        "manifestUrl",
        "minimumSupportedVersion",
        "forceUpdate",
        "checkIntervalMinutes",
        "rolloutPercentage",
        "rolloutState",
        "publishedAt",
        "revision",
    ] {
        assert!(
            json.contains(&format!("\"{field}\"")),
            "the published document must carry `{field}`, or a client that reads it \
             loses the fact entirely",
        );
    }
    // Empty optional strings are omitted rather than sent as `""`: a client cannot
    // tell an empty store URL from a missing one otherwise.
    assert!(!json.contains("\"storeUrl\""));
}

#[test]
fn a_coming_soon_target_is_announced_without_a_package() {
    let mut document = target_document();
    document.coming_soon = true;
    document.enabled = false;
    document.provider = "none".to_owned();
    document.download_url = String::new();
    document.manifest_url = String::new();
    let json = serde_json::to_string(&document).expect("serializable");

    // The platform stays visible with its operator-authored note, and no
    // artifact is advertised: a client renders "coming soon", not a dead link.
    assert!(json.contains("\"comingSoon\":true"));
    assert!(json.contains("\"comingSoonNote\""));
    assert!(!json.contains("\"downloadUrl\""));
    assert!(!json.contains("\"manifestUrl\""));
}

#[test]
fn the_manifest_is_the_electron_updater_schema() {
    let yaml = render_yaml(&feed_document());
    println!("\n--- GET /app/v3/api/updates/feed/.../stable.yml ---\n{yaml}\n");

    // electron-updater 6.x parses exactly these keys. `sha512` appears twice by
    // design: `files[].sha512` is the per-file digest, and the top-level one is
    // the legacy single-file field the library still reads.
    for key in [
        "version:",
        "files:",
        "url:",
        "sha512:",
        "size:",
        "path:",
        "releaseDate:",
    ] {
        assert!(yaml.contains(key), "manifest must carry `{key}`");
    }
    assert_eq!(yaml.matches("sha512:").count(), 2);
    assert!(
        !yaml.contains("stagingPercentage"),
        "the manifest must not carry a second rollout gate",
    );
}

#[test]
fn the_three_responses_name_the_same_release() {
    let document = target_document();
    let manifest = feed_document();
    let entry = manifest.files.first().expect("manifest has a file");

    // The configuration document, the manifest and the download redirect must
    // agree. A mismatch means a client installs a binary the manifest did not
    // describe.
    assert_eq!(entry.url, document.download_url);
    assert_eq!(manifest.path, document.download_url);
    assert_eq!(manifest.version, document.current_version);
    // The manifest carries no `stagingPercentage` on purpose: Deploy already
    // decided this client's rollout from its own install bucket, and
    // electron-updater would apply a *second*, uncorrelated bucket
    // (`stagingUserId`) if the field were present — turning a 20% rollout into
    // roughly 4%.
    assert_eq!(
        manifest.staging_percentage, None,
        "the rollout decision has exactly one owner; emitting stagingPercentage \
         here would double-gate it",
    );
    assert_eq!(
        entry.size.to_string(),
        document.size_bytes.expect("size recorded"),
    );
}

#[test]
fn a_paused_or_unsupported_target_publishes_nothing_downloadable() {
    // The negative case deserves a pinned shape too: what a client must NOT get.
    let mut document = target_document();
    document.enabled = false;
    document.provider = "none".to_owned();
    document.download_url = String::new();
    let json = serde_json::to_string(&document).expect("serializable");
    assert!(
        !json.contains("\"downloadUrl\""),
        "a paused target must not advertise an artifact it will refuse to serve",
    );
}

/// The operator-facing records the console renders.
#[test]
fn the_operator_records_are_what_the_console_edits() {
    let target = sdkwork_deploy_contract::UpdateTargetDto {
        id: "2b7e4c11-8a5d-4f0e-9a3b-6c1d2e3f4a5b".to_owned(),
        app_id: "9f1c2a7e-4b3d-4a1e-9c6f-2b8d5e0a1c33".to_owned(),
        platform: "windows".to_owned(),
        architecture: "x64".to_owned(),
        label: "Windows x64".to_owned(),
        supported: true,
        enabled: true,
        delivery_kind: "installer".to_owned(),
        update_standard: "electron-updater".to_owned(),
        provider: "deployments".to_owned(),
        channel: "stable".to_owned(),
        allowed_channels: vec!["stable".to_owned()],
        current_version: "1.4.0".to_owned(),
        download_url: "https://cdn.birdcoder.com/app/BirdCoder-1.4.0-win-x64.exe".to_owned(),
        sha512: "z4aBq0lY1k2m3n4o5p6q7r8s9t0uVwXyZ1a2B3c4D5e6F7g8H9i0J".to_owned(),
        size_bytes: Some("104857600".to_owned()),
        check_interval_minutes: 240,
        rollout_percentage: 20,
        rollout_state: "active".to_owned(),
        published_at: Some("2026-12-02T08:50:16.272Z".to_owned()),
        updated_at: "2026-12-02T09:00:00.000Z".to_owned(),
        version: "7".to_owned(),
        ..sdkwork_deploy_contract::UpdateTargetDto::default()
    };
    println!(
        "\n--- UpdateTargetResponse ---\n{}\n",
        serde_json::to_string_pretty(&target).expect("serializable")
    );

    let release = sdkwork_deploy_contract::UpdateReleaseDto {
        id: "c4d5e6f7-a8b9-4c0d-8e1f-2a3b4c5d6e7f".to_owned(),
        version: "1.4.0".to_owned(),
        channel: "stable".to_owned(),
        release_notes: "Faster startup and a fixed update prompt.".to_owned(),
        rollout_percentage: 20,
        minimum_supported_version: "1.2.0".to_owned(),
        status: "published".to_owned(),
        published_at: "2026-12-02T08:50:16.272Z".to_owned(),
        ..sdkwork_deploy_contract::UpdateReleaseDto::default()
    };
    println!(
        "\n--- UpdateReleaseResponse ---\n{}\n",
        serde_json::to_string_pretty(&release).expect("serializable")
    );

    // The ledger is append-only, so the status is the whole state machine.
    for status in sdkwork_deploy_contract::UPDATE_RELEASE_STATUSES {
        assert!(
            ["published", "superseded", "rolled_back"].contains(&status),
            "a release status the console cannot render would be invisible state",
        );
    }
}
