//! Coverage evidence for the composable domain management + certificate
//! management blocks (APP_SDK_INTEGRATION_SPEC §5 same-origin dependency
//! mounts): the block route inventory derived from the generated app API
//! manifest must match exactly the route registrations of the executable
//! blocks.

use sdkwork_routes_deploy_app_api::{
    domain_certificate_manifest::domain_certificate_route_manifest, paths,
};
use sdkwork_web_core::HttpMethod;

fn block_paths() -> Vec<(HttpMethod, &'static str)> {
    vec![
        (HttpMethod::Get, paths::DOMAIN_ZONES),
        (HttpMethod::Post, paths::DOMAIN_ZONES),
        (HttpMethod::Get, paths::DOMAIN_ZONE),
        (HttpMethod::Patch, paths::DOMAIN_ZONE),
        (HttpMethod::Delete, paths::DOMAIN_ZONE),
        (HttpMethod::Get, paths::DOMAIN_ZONE_HOSTNAMES),
        (HttpMethod::Post, paths::DOMAIN_ZONE_HOSTNAMES),
        (HttpMethod::Get, paths::DOMAIN_ZONE_HOSTNAME),
        (HttpMethod::Patch, paths::DOMAIN_ZONE_HOSTNAME),
        (HttpMethod::Delete, paths::DOMAIN_ZONE_HOSTNAME),
        (HttpMethod::Post, paths::DOMAIN_ZONE_HOSTNAME_VERIFY),
        (HttpMethod::Post, paths::DOMAIN_ZONE_HOSTNAME_CLAIMS),
        // Domain-ownership verification files are part of the zone block: the
        // block registers and serves them, so the inventory must list them.
        (HttpMethod::Get, paths::DOMAIN_ZONE_VERIFICATION_FILES),
        (HttpMethod::Post, paths::DOMAIN_ZONE_VERIFICATION_FILES),
        (HttpMethod::Delete, paths::DOMAIN_ZONE_VERIFICATION_FILE),
        (HttpMethod::Post, paths::DOMAIN_ZONE_VERIFICATION_FILE_CHECK),
        // The resolution-records read and its provider sync are zone-block
        // routes like the hostname routes beside them: the detail page reads
        // the snapshot through the block, and the sync is its one provider
        // gesture.
        (HttpMethod::Get, paths::DOMAIN_ZONE_DNS_RECORDS),
        (HttpMethod::Post, paths::DOMAIN_ZONE_DNS_RECORDS),
        (HttpMethod::Patch, paths::DOMAIN_ZONE_DNS_RECORD),
        (HttpMethod::Delete, paths::DOMAIN_ZONE_DNS_RECORD),
        (HttpMethod::Patch, paths::DOMAIN_ZONE_DNS_RECORD_STATUS),
        (HttpMethod::Post, paths::DOMAIN_ZONE_DNS_RECORDS_SYNC),
        // Verification reads public DNS rather than the provider, so it is a
        // zone-block route even for a zone with no cloud account bound — which
        // is exactly the zone whose records most need checking.
        (HttpMethod::Post, paths::DOMAIN_ZONE_DNS_RECORD_VERIFY),
        (HttpMethod::Get, paths::CERTIFICATES),
        (HttpMethod::Post, paths::CERTIFICATES),
        (HttpMethod::Get, paths::CERTIFICATE),
        // The operator's editable settings of a managed certificate.
        (HttpMethod::Patch, paths::CERTIFICATE),
        (HttpMethod::Delete, paths::CERTIFICATE),
        (HttpMethod::Post, paths::CERTIFICATE_RENEW),
        (HttpMethod::Get, paths::CERTIFICATE_RENEWALS),
        // The public ZIP of the served version: a read the console's download
        // button needs, so the block registers it like every other certificate read.
        (HttpMethod::Get, paths::CERTIFICATE_ARTIFACT),
        // Manual DNS-01 presentation: the console reads the TXT instructions the
        // order parked on and then releases them for CA validation, so both are
        // certificate-block routes and belong in the same inventory.
        (HttpMethod::Get, paths::CERTIFICATE_CHALLENGES),
        (HttpMethod::Post, paths::CERTIFICATE_CHALLENGE_VERIFY),
        // The Drive archive read-back and its retry command travel with the
        // certificate they describe.
        (HttpMethod::Post, paths::CERTIFICATE_REFRESH),
        (HttpMethod::Post, paths::CERTIFICATE_ARCHIVE_RETRY),
        // The operator's switch over what the edge actually serves. One name can
        // be covered by several certificates; only the enabled ones answer, so
        // this route is part of the certificate surface and not an afterthought.
        (HttpMethod::Patch, paths::CERTIFICATE_ACTIVATION),
        // Moving a certificate onto another CA account belongs to this surface for
        // the same reason: the pin, and the escape hatch from a retired account, are
        // certificate state the console must be able to see and change.
        (HttpMethod::Patch, paths::CERTIFICATE_ACCOUNT),
        // Revocation is certificate lifecycle the console must be able to perform:
        // the record, the served version, and the edge switch retire together.
        (HttpMethod::Post, paths::CERTIFICATE_REVOKE),
        // The audit view. The main list hides revoked rows, so this is the only way
        // the console can answer "when and why was this revoked".
        (HttpMethod::Get, paths::CERTIFICATES_REVOKED),
        // The cloud account surface belongs to this block: it is what the zone
        // and certificate forms open when they need to bind a DNS provider
        // account, so it is mounted and inventoried with the same filter.
        (HttpMethod::Get, paths::CLOUD_ACCOUNTS),
        (HttpMethod::Post, paths::CLOUD_ACCOUNTS),
    ]
}

#[test]
fn domain_certificate_manifest_covers_exactly_the_block_route_registrations() {
    let mut expected = block_paths();
    expected.sort_unstable_by(|left, right| (left.1, left.0 as u8).cmp(&(right.1, right.0 as u8)));

    let mut actual: Vec<(HttpMethod, &'static str)> = domain_certificate_route_manifest()
        .routes()
        .iter()
        .map(|route| (route.method, route.path))
        .collect();
    actual.sort_unstable_by(|left, right| (left.1, left.0 as u8).cmp(&(right.1, right.0 as u8)));

    assert_eq!(
        actual, expected,
        "executable block routes and manifest inventory diverged"
    );
}

#[test]
fn domain_certificate_manifest_is_a_subset_of_the_full_app_api_manifest() {
    let full = sdkwork_routes_deploy_app_api::app_route_manifest();
    for route in domain_certificate_route_manifest().routes() {
        assert!(
            full.routes()
                .iter()
                .any(|candidate| candidate.method == route.method && candidate.path == route.path),
            "block route {} {} missing from the full app API manifest",
            format!("{:?}", route.method),
            route.path,
        );
    }
}
