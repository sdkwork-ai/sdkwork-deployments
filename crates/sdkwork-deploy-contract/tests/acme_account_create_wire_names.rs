//! Wire-name contract for `acmeAccounts.create` (`POST /app/v3/api/acme_accounts`).
//!
//! The console's "register a CA account" dialog sends the camelCase property
//! names the OpenAPI document declares. Rust derives the wire name from the
//! field identifier, so a multi-word field without an explicit `rename` is
//! looked up under its `snake_case` spelling instead: the body then fails
//! deserialization at the `Json` extractor and the caller receives a bare
//! `422 Unprocessable entity` that names neither the field nor the reason.
//!
//! That is exactly how `ca_profile` shipped: the contract said `caProfile`,
//! serde asked for `ca_profile`, and every create from the console was
//! rejected before the handler ran (production traceId
//! `86dad742-188c-4601-a597-6d689a5afd25`).
//!
//! These assertions are pure serde + contract checks, so they run in the
//! crate's ordinary `cargo test` without a database or an HTTP server.

use sdkwork_deploy_contract::CreateAcmeAccountRequest;

/// Byte-for-byte shape of the body the certificates console posts.
const CONSOLE_PAYLOAD: &str = r#"{"caProfile":"LETS_ENCRYPT_PRODUCTION","directoryUrl":"https://acme-v02.api.letsencrypt.org/directory","contactEmail":"ops@example.com"}"#;

/// The authored contract this DTO must match.
const OPENAPI: &str = include_str!("../../../apis/app-api/deploy/deploy-app-api.openapi.json");

fn schema() -> serde_json::Value {
    let document: serde_json::Value =
        serde_json::from_str(OPENAPI).expect("the app API OpenAPI document parses");
    document["components"]["schemas"]["CreateAcmeAccountRequest"].clone()
}

fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values
}

#[test]
fn the_console_payload_deserializes() {
    let request: CreateAcmeAccountRequest =
        serde_json::from_str(CONSOLE_PAYLOAD).expect("the console payload must deserialize");
    assert_eq!(request.ca_profile, "LETS_ENCRYPT_PRODUCTION");
    assert_eq!(
        request.directory_url,
        "https://acme-v02.api.letsencrypt.org/directory"
    );
    assert_eq!(request.contact_email, "ops@example.com");
    assert!(request.external_account_digest.is_none());
}

#[test]
fn serializing_emits_the_camel_case_names_and_never_the_rust_identifiers() {
    let request = CreateAcmeAccountRequest {
        ca_profile: "LETS_ENCRYPT_STAGING".to_owned(),
        directory_url: "https://acme-staging-v02.api.letsencrypt.org/directory".to_owned(),
        contact_email: "ops@example.com".to_owned(),
        external_account_digest: Some("eab-digest".to_owned()),
        owner_kind: None,
        owner_organization_id: None,
        owner_user_id: None,
        is_default: None,
    };
    let json = serde_json::to_value(&request).expect("the create request serializes");

    assert_eq!(json["caProfile"], "LETS_ENCRYPT_STAGING");
    assert_eq!(
        json["directoryUrl"],
        "https://acme-staging-v02.api.letsencrypt.org/directory"
    );
    assert_eq!(json["contactEmail"], "ops@example.com");
    assert_eq!(json["externalAccountDigest"], "eab-digest");

    // The identifier spelling must never be the wire name: that is the gap that
    // made a contract-conforming console request a 422.
    for identifier in [
        "ca_profile",
        "directory_url",
        "contact_email",
        "external_account_digest",
    ] {
        assert!(
            json.get(identifier).is_none(),
            "{identifier} must not be a wire property"
        );
    }
}

#[test]
fn every_openapi_property_round_trips_and_the_required_set_is_covered() {
    let schema = schema();
    let properties = schema["properties"]
        .as_object()
        .expect("the schema declares properties");
    let required: Vec<String> = schema["required"]
        .as_array()
        .expect("the schema declares a required list")
        .iter()
        .map(|value| {
            value
                .as_str()
                .expect("a required entry is a string")
                .to_owned()
        })
        .collect();

    // A body built from the declared property names must deserialize, which is
    // the client-visible half of the bug: presence of the declared names is not
    // enough if serde looks them up under another spelling.
    let mut payload = serde_json::Map::new();
    for (property, spec) in properties.iter() {
        // A boolean property (`isDefault`) rejects a string, and the point of this
        // half of the test is that the declared names deserialize — not that every
        // property happens to share one type.
        let value = if spec["type"].as_str() == Some("boolean") {
            serde_json::json!(true)
        } else {
            serde_json::json!("value")
        };
        payload.insert(property.clone(), value);
    }
    payload.insert(
        "caProfile".to_owned(),
        serde_json::json!("LETS_ENCRYPT_STAGING"),
    );
    let body = serde_json::Value::Object(payload).to_string();
    serde_json::from_str::<CreateAcmeAccountRequest>(&body)
        .unwrap_or_else(|error| panic!("a contract-shaped body must deserialize: {error}"));

    // The emitted names are exactly the declared ones, so the two authorities
    // cannot drift apart again without a test failure.
    let request = CreateAcmeAccountRequest {
        ca_profile: "LETS_ENCRYPT_PRODUCTION".to_owned(),
        directory_url: "https://acme-v02.api.letsencrypt.org/directory".to_owned(),
        contact_email: "ops@example.com".to_owned(),
        external_account_digest: None,
        owner_kind: None,
        owner_organization_id: None,
        owner_user_id: None,
        is_default: None,
    };
    let emitted = serde_json::to_value(&request).expect("the create request serializes");
    let emitted_names: Vec<String> = emitted
        .as_object()
        .expect("the request serializes to an object")
        .keys()
        .cloned()
        .collect();
    let declared_names: Vec<String> = properties.keys().cloned().collect();

    // An absent optional field is omitted, so the emitted set is exactly the
    // required set, and the declared set is that set plus `externalAccountDigest`.
    assert_eq!(sorted(required.clone()), sorted(emitted_names));

    let mut expected_properties = required;
    for optional in [
        "externalAccountDigest",
        "ownerKind",
        "ownerOrganizationId",
        "ownerUserId",
        "isDefault",
    ] {
        expected_properties.push(optional.to_owned());
    }
    assert_eq!(sorted(declared_names), sorted(expected_properties));
}
