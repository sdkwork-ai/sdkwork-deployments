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
use sdkwork_deploy_contract::{DeployAppRequestContext, DeployServiceError, DeployServiceResult};

/// The permission that lets a caller issue under the tenant's default CA account.
pub const ISSUE_AS_PLATFORM_PERMISSION: &str = "deploy.certificates.issue_as_platform";

/// The account scope this caller must use.
pub fn issuance_scope_for_caller(
    context: &DeployAppRequestContext,
) -> DeployServiceResult<IssuanceAccountScope> {
    if context
        .permissions
        .iter()
        .any(|permission| permission == ISSUE_AS_PLATFORM_PERMISSION)
    {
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
}
