use nsh_core::prelude::JsError;
use poketto_core::error::AppError;

pub fn app_error_to_js(err: AppError) -> JsError {
    JsError::Error(err.message()).with_code(err.kind())
}

pub fn join_error_to_js(err: impl std::fmt::Display) -> JsError {
    JsError::Error(err.to_string()).with_code("Internal")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_error_to_js_preserves_kind_and_message_for_all_variants() {
        let cases = [
            (AppError::Io("io failed".into()), "Io", "io failed"),
            (AppError::Json("bad json".into()), "Json", "bad json"),
            (AppError::Http("timeout".into()), "Http", "timeout"),
            (AppError::Database("locked".into()), "Database", "locked"),
            (AppError::NotFound("missing".into()), "NotFound", "missing"),
            (
                AppError::VndbApi("rate limit".into()),
                "VndbApi",
                "rate limit",
            ),
            (
                AppError::AuthRequired("no token".into()),
                "AuthRequired",
                "no token",
            ),
            (
                AppError::ProcessLaunch("spawn failed".into()),
                "ProcessLaunch",
                "spawn failed",
            ),
            (
                AppError::Validation("max 2 buttons".into()),
                "Validation",
                "max 2 buttons",
            ),
        ];

        for (err, expected_kind, expected_message) in cases {
            let js_err = app_error_to_js(err);
            assert_eq!(js_err.code(), Some(expected_kind));
            assert_eq!(js_err.message(), expected_message);
        }
    }

    #[test]
    fn test_join_error_to_js_sets_internal_code_and_message() {
        let js_err = join_error_to_js("task cancelled");
        assert_eq!(js_err.code(), Some("Internal"));
        assert_eq!(js_err.message(), "task cancelled");
    }
}
