//! Who is asking for a certificate, in terms of which CA account may answer.
//!
//! # Why this is a permission and not a surface check
//!
//! The obvious rule — "admin API uses the platform account, user API uses the user's" —
//! does not survive contact with this product. The administration console and the end
//! user console both reach the same application API, so the surface says nothing about
//! who is calling. Guessing from the surface would let an ordinary user's request be
//! issued under the platform's account (its contact address, its rate-limit budget),
//! and would let an administrator's request fail because they had not personally
//! registered an account.
//!
//! The rule is therefore an explicit capability:
//!
//! * `deploy.certificates.issue_as_platform` — the caller may issue under the tenant's
//!   default account. This is a grant an administrator holds and a normal user does not,
//!   so the decision is auditable and revocable, and no request can talk its way into it.
//! * otherwise an organization context resolves to that organization's account.
//! * otherwise the caller's own account, and if they have none the request is refused.
//!
//! The refusal is the point: "register your CA account first" is a requirement the
//! product can only enforce if there is no silent fallback.

use crate::IssuanceAccountScope;
use sdkwork_deploy_contract::{
    AcmeAccountResponse, DeployAppRequestContext, DeployServiceError, DeployServiceResult,
};

/// The permission that lets a caller issue under the tenant's default CA account.
pub const ISSUE_AS_PLATFORM_PERMISSION: &str = "deploy.certificates.issue_as_platform";

/// The account scope this caller must use.
pub fn issuance_scope_for_caller(
    context: &DeployAppRequestContext,
) -> DeployServiceResult<IssuanceAccountScope> {
    // Read through `has_permission` rather than comparing the code literally: the
    // platform administrator carries the IAM `*` grant, and a literal comparison
    // would tell that caller they own no CA account while the tenant's default
    // account sits right there. The route gate already honors the wildcard, so a
    // literal comparison here made `POST /certificates` fail with
    // `CERTIFICATE_ACME_USER_ACCOUNT_REQUIRED` for the one caller who may issue
    // as the platform.
    if context.has_permission(ISSUE_AS_PLATFORM_PERMISSION) {
        return Ok(IssuanceAccountScope::Platform);
    }
    // An organization-scoped caller answers with the organization's account, which is
    // shared by its members: requiring each member to register a duplicate account for
    // a shared domain would be the wrong side of the sharing boundary.
    if let Some(organization_id) = context.organization_id.filter(|id| *id > 0) {
        return Ok(IssuanceAccountScope::Organization { organization_id });
    }
    match context.actor_id.filter(|id| *id > 0) {
        Some(user_id) => Ok(IssuanceAccountScope::User { user_id }),
        None => Err(DeployServiceError::validation(
            "CERTIFICATE_ACME_CALLER_UNRESOLVED: this credential names neither a user nor an \
             organization, so no CA account can be attributed to it",
        )),
    }
}

/// Whether `context` may issue under an account it named explicitly.
///
/// Choosing an account is not a way around the ownership rule. The console lists
/// every account of the tenant, so a caller will see accounts it may not spend;
/// the check is what keeps a customer-facing registration from being used by
/// somebody else's request (its contact address and its CA rate-limit budget).
///
/// The rule mirrors [`issuance_scope_for_caller`], one account at a time:
/// `PLATFORM` needs the platform capability, `ORGANIZATION` needs the caller's own
/// organization, `USER` needs the caller to be that user.
pub fn authorize_selected_account(
    context: &DeployAppRequestContext,
    account: &AcmeAccountResponse,
) -> DeployServiceResult<()> {
    if !account.status.trim().eq_ignore_ascii_case("ACTIVE") {
        return Err(DeployServiceError::validation(format!(
            "CERTIFICATE_ACME_ACCOUNT_INACTIVE: CA account {} is {}, and only an ACTIVE \
             account can issue; reactivate it or choose another",
            account.id, account.status
        )));
    }
    match account.owner_kind.trim().to_ascii_uppercase().as_str() {
        "PLATFORM" => {
            if context.has_permission(ISSUE_AS_PLATFORM_PERMISSION) {
                Ok(())
            } else {
                Err(DeployServiceError::forbidden(
                    "CERTIFICATE_ACME_ACCOUNT_FORBIDDEN: this CA account belongs to the \
                     platform, and only a caller that may issue as the platform can select it",
                ))
            }
        }
        "ORGANIZATION" => {
            let owner = account
                .owner_organization_id
                .as_deref()
                .and_then(|value| value.trim().parse::<i64>().ok());
            if owner.is_some() && owner == context.organization_id {
                Ok(())
            } else {
                Err(DeployServiceError::forbidden(
                    "CERTIFICATE_ACME_ACCOUNT_FORBIDDEN: this CA account belongs to another \
                     organization",
                ))
            }
        }
        "USER" => {
            let owner = account
                .owner_user_id
                .as_deref()
                .and_then(|value| value.trim().parse::<i64>().ok());
            if owner.is_some() && owner == context.actor_id {
                Ok(())
            } else {
                Err(DeployServiceError::forbidden(
                    "CERTIFICATE_ACME_ACCOUNT_FORBIDDEN: this CA account belongs to another user",
                ))
            }
        }
        other => Err(DeployServiceError::validation(format!(
            "CERTIFICATE_ACME_OWNER_INVALID: {other} is not an account owner; expected \
             PLATFORM, ORGANIZATION, or USER"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> DeployAppRequestContext {
        DeployAppRequestContext {
            tenant_id: 100001,
            actor_id: None,
            organization_id: None,
            session_id: None,
            app_id: None,
            credential_kind: Default::default(),
            service_principal: false,
            permissions: Vec::new(),
            auth_token: None,
            access_token: None,
        }
    }

    /// The capability wins over everything else: an administrator issuing from a console
    /// that also carries an organization context still uses the platform account.
    #[test]
    fn the_platform_capability_selects_the_default_account() {
        let mut ctx = context();
        ctx.permissions
            .push(ISSUE_AS_PLATFORM_PERMISSION.to_owned());
        ctx.organization_id = Some(9);
        ctx.actor_id = Some(11);
        assert_eq!(
            issuance_scope_for_caller(&ctx).expect("scope"),
            IssuanceAccountScope::Platform
        );
    }

    /// Without the capability an organization caller uses the shared organization
    /// account, not the platform's and not each member's own.
    #[test]
    fn an_organization_caller_uses_the_organization_account() {
        let mut ctx = context();
        ctx.organization_id = Some(9);
        ctx.actor_id = Some(11);
        assert_eq!(
            issuance_scope_for_caller(&ctx).expect("scope"),
            IssuanceAccountScope::Organization { organization_id: 9 }
        );
    }

    /// An ordinary user answers with their own account; whether one exists is decided
    /// later, and its absence is a refusal rather than a fallback.
    #[test]
    fn a_user_caller_uses_their_own_account() {
        let mut ctx = context();
        ctx.actor_id = Some(11);
        assert_eq!(
            issuance_scope_for_caller(&ctx).expect("scope"),
            IssuanceAccountScope::User { user_id: 11 }
        );
    }

    /// A credential that names no one cannot be attributed to a CA account, and
    /// inventing an owner would make an unattributable certificate look legitimate.
    #[test]
    fn a_caller_with_no_identity_is_refused() {
        let error = issuance_scope_for_caller(&context()).expect_err("must refuse");
        assert!(
            format!("{error}").contains("CERTIFICATE_ACME_CALLER_UNRESOLVED"),
            "got: {error}"
        );
    }

    /// The platform administrator's IAM grant is the literal `*`, which is what the
    /// route gate already accepts. Reading it as "no permission" is the defect that
    /// made a tenant with an ACTIVE default account fail as if it had none.
    #[test]
    fn the_wildcard_grant_counts_as_the_platform_capability() {
        let mut ctx = context();
        ctx.permissions.push("*".to_owned());
        ctx.actor_id = Some(11);
        assert_eq!(
            issuance_scope_for_caller(&ctx).expect("scope"),
            IssuanceAccountScope::Platform
        );
    }

    fn account(owner_kind: &str) -> AcmeAccountResponse {
        AcmeAccountResponse {
            id: "83ac3580-30b3-4a79-a661-56457571f260".to_owned(),
            tenant_id: 100001,
            ca_profile: "LETS_ENCRYPT_PRODUCTION".to_owned(),
            directory_url: "https://acme-v02.api.letsencrypt.org/directory".to_owned(),
            contact_email: "ops@example.com".to_owned(),
            external_account_digest: None,
            status: "ACTIVE".to_owned(),
            owner_kind: owner_kind.to_owned(),
            owner_organization_id: Some("9".to_owned()),
            owner_user_id: Some("11".to_owned()),
            is_default: true,
            created_at: String::new(),
            updated_at: String::new(),
            version: "1".to_owned(),
        }
    }

    #[test]
    fn a_platform_account_needs_the_platform_capability() {
        let mut ctx = context();
        ctx.actor_id = Some(11);
        let error = authorize_selected_account(&ctx, &account("PLATFORM")).expect_err("refuse");
        assert!(format!("{error}").contains("CERTIFICATE_ACME_ACCOUNT_FORBIDDEN"));
        ctx.permissions.push("*".to_owned());
        authorize_selected_account(&ctx, &account("PLATFORM")).expect("wildcard may use it");
    }

    #[test]
    fn an_organization_account_belongs_to_its_organization() {
        let mut ctx = context();
        ctx.organization_id = Some(9);
        authorize_selected_account(&ctx, &account("ORGANIZATION")).expect("own organization");
        ctx.organization_id = Some(10);
        let error = authorize_selected_account(&ctx, &account("ORGANIZATION")).expect_err("refuse");
        assert!(format!("{error}").contains("CERTIFICATE_ACME_ACCOUNT_FORBIDDEN"));
    }

    #[test]
    fn a_user_account_belongs_to_that_user() {
        let mut ctx = context();
        ctx.actor_id = Some(11);
        authorize_selected_account(&ctx, &account("USER")).expect("own account");
        ctx.actor_id = Some(12);
        let error = authorize_selected_account(&ctx, &account("USER")).expect_err("refuse");
        assert!(format!("{error}").contains("CERTIFICATE_ACME_ACCOUNT_FORBIDDEN"));
    }

    #[test]
    fn a_disabled_account_cannot_be_selected() {
        let mut account = account("PLATFORM");
        account.status = "DISABLED".to_owned();
        let mut ctx = context();
        ctx.permissions.push("*".to_owned());
        let error = authorize_selected_account(&ctx, &account).expect_err("refuse");
        assert!(format!("{error}").contains("CERTIFICATE_ACME_ACCOUNT_INACTIVE"));
    }
}
