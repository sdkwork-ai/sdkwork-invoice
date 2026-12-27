use axum::Extension;
use sdkwork_iam_context_service::{IamAppContext, LoginScope};

#[derive(Debug, Clone)]
pub(crate) struct AppRuntimeSubject {
    pub tenant_id: String,
    /// Canonical, non-optional organization scope resolved once at the
    /// boundary: `"0"` for a `TENANT` login and the positive organization id
    /// for an `ORGANIZATION` login.
    pub organization_id: String,
    pub user_id: String,
}

pub(crate) fn app_runtime_subject_from_extension(
    context: Option<Extension<IamAppContext>>,
) -> Result<AppRuntimeSubject, String> {
    let Some(Extension(context)) = context else {
        return Err("authenticated runtime context is required".to_owned());
    };
    app_runtime_subject_from_iam(&context)
}

pub(crate) fn app_runtime_subject_from_iam(
    context: &IamAppContext,
) -> Result<AppRuntimeSubject, String> {
    let tenant_id = required_context_text(&context.tenant_id, "tenant_id")?;
    let user_id = required_context_text(&context.user_id, "user_id")?;
    let organization_id = resolve_iam_organization_scope(context)?;

    Ok(AppRuntimeSubject {
        tenant_id,
        organization_id,
        user_id,
    })
}

/// Resolves the verified login scope into its single canonical runtime
/// representation. A tenant login binds the tenant-global sentinel `"0"`; an
/// organization login must carry a usable positive organization id and fails
/// closed when it is missing, blank, zero, or otherwise unusable.
fn resolve_iam_organization_scope(context: &IamAppContext) -> Result<String, String> {
    let raw = context
        .organization_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    match context.login_scope {
        LoginScope::Tenant => {
            if let Some(value) = raw {
                if value != sdkwork_iam_context_service::PLATFORM_ORGANIZATION_ID {
                    return Err(
                        "tenant login context must not carry a positive organization scope"
                            .to_owned(),
                    );
                }
            }
            Ok(sdkwork_iam_context_service::PLATFORM_ORGANIZATION_ID.to_owned())
        }
        LoginScope::Organization => {
            canonical_organization_scope(raw).ok_or_else(|| {
                "organization login requires a usable resolved organization scope".to_owned()
            })
        }
    }
}

fn canonical_organization_scope(value: Option<&str>) -> Option<String> {
    let value = value?.trim();
    if value.is_empty() {
        return None;
    }
    let mapped = sdkwork_utils_rust::organization_scope_id(Some(value))?;
    if mapped == 0 {
        return None;
    }
    Some(mapped.to_string())
}

fn required_context_text(value: &str, field_name: &'static str) -> Result<String, String> {
    let value = value.trim();
    if value.is_empty() {
        return Err(format!(
            "authenticated runtime context {field_name} is required"
        ));
    }
    Ok(value.to_owned())
}
