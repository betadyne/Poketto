use std::path::{Path, PathBuf};

use nsh_core::file_dialog::{FileFilter, OpenDialog, OpenDialogKind};
use nsh_core::open_url::check_url;
use nsh_core::prelude::{
    JsError, module, open_path as nsh_open_path, open_url, pick_paths,
    reveal_path as nsh_reveal_path,
};

pub fn validate_external_url(url: &str) -> Result<String, JsError> {
    if url.trim().is_empty() {
        return Err(JsError::Error("URL cannot be empty".into()).with_code("Validation"));
    }
    check_url(url).map_err(|msg| JsError::Error(msg).with_code("Validation"))?;
    let scheme = url
        .split_once(':')
        .map(|(scheme, _)| scheme)
        .unwrap_or_default();
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err(
            JsError::Error("Only http:// and https:// URLs are allowed".into())
                .with_code("Validation"),
        );
    }
    Ok(url.to_string())
}

pub fn validate_absolute_path(path: &str) -> Result<PathBuf, JsError> {
    if path.trim().is_empty() {
        return Err(JsError::Error("Path cannot be empty".into()).with_code("Validation"));
    }
    if path.contains('\0') {
        return Err(
            JsError::Error("Path contains invalid null byte".into()).with_code("Validation")
        );
    }
    let path_ref = Path::new(path);
    if !path_ref.is_absolute() {
        return Err(
            JsError::Error(format!("Path must be absolute: {path}")).with_code("Validation")
        );
    }
    Ok(path_ref.to_path_buf())
}

pub fn build_open_dialog(
    kind: OpenDialogKind,
    title: Option<String>,
    filter_name: Option<String>,
    extensions: Option<Vec<String>>,
    directory: Option<String>,
) -> OpenDialog {
    let mut dialog = match kind {
        OpenDialogKind::Files => OpenDialog::files(),
        OpenDialogKind::Folders => OpenDialog::folders(),
        OpenDialogKind::FilesAndFolders => OpenDialog::files_and_folders(),
        _ => OpenDialog::files(),
    };
    if let Some(title) = title.filter(|s| !s.trim().is_empty()) {
        dialog = dialog.title(title);
    }
    if dialog.picks_files()
        && let Some(exts) = extensions.filter(|items| !items.is_empty())
    {
        let name = filter_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Files".to_string());
        dialog = dialog.filter(FileFilter::new(name, exts));
    }
    if let Some(dir) = directory.filter(|s| !s.trim().is_empty()) {
        dialog = dialog.directory(dir);
    }
    dialog
}

fn first_picked_path(picked: Option<Vec<PathBuf>>) -> Option<String> {
    picked
        .and_then(|paths| paths.into_iter().next())
        .map(|path| path.to_string_lossy().into_owned())
}

#[module]
pub struct DesktopBridge;

#[module]
impl DesktopBridge {
    pub async fn pick_file(
        title: Option<String>,
        filter_name: Option<String>,
        extensions: Option<Vec<String>>,
        directory: Option<String>,
    ) -> Result<Option<String>, JsError> {
        let dialog = build_open_dialog(
            OpenDialogKind::Files,
            title,
            filter_name,
            extensions,
            directory,
        );
        let picked = pick_paths(dialog)
            .await
            .map_err(|msg| JsError::Error(msg).with_code("Io"))?;
        Ok(first_picked_path(picked))
    }

    pub async fn pick_folder(
        title: Option<String>,
        directory: Option<String>,
    ) -> Result<Option<String>, JsError> {
        let dialog = build_open_dialog(OpenDialogKind::Folders, title, None, None, directory);
        let picked = pick_paths(dialog)
            .await
            .map_err(|msg| JsError::Error(msg).with_code("Io"))?;
        Ok(first_picked_path(picked))
    }

    pub async fn open_path(path: String) -> Result<(), JsError> {
        let validated = validate_absolute_path(&path)?;
        nsh_open_path(validated)
            .await
            .map_err(|msg| JsError::Error(msg).with_code("Io"))
    }

    pub async fn reveal_path(path: String) -> Result<(), JsError> {
        let validated = validate_absolute_path(&path)?;
        nsh_reveal_path(validated)
            .await
            .map_err(|msg| JsError::Error(msg).with_code("Io"))
    }

    pub async fn open_external_url(url: String) -> Result<bool, JsError> {
        let validated = validate_external_url(&url)?;
        Ok(open_url(validated).await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_external_url_accepts_http_and_https() {
        for url in [
            "https://vndb.org/v17",
            "http://localhost:8080/api?q=1",
            "HTTPS://github.com/betadyne/Poketto",
        ] {
            assert_eq!(validate_external_url(url).as_deref(), Ok(url));
        }
    }

    #[test]
    fn test_validate_external_url_rejects_disallowed_and_malformed_urls() {
        for url in [
            "",
            "   ",
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "file:///etc/passwd",
            "data:text/html,<b>x</b>",
            "mailto:user@example.com",
            "ftp://example.com/file",
            "https://",
            "example.com",
            "/relative/path",
            "https://exa mple.com",
            "https://example.com/\n",
            "C:/Windows/notepad.exe",
        ] {
            let err = validate_external_url(url).expect_err(url);
            assert_eq!(err.code(), Some("Validation"), "{url}");
        }
    }

    #[test]
    fn test_validate_absolute_path_accepts_absolute_and_rejects_invalid() {
        let valid = std::env::temp_dir().to_string_lossy().into_owned();
        assert_eq!(validate_absolute_path(&valid), Ok(PathBuf::from(&valid)));

        let with_null = format!("{valid}/bad\0path");
        for path in [
            "",
            "   ",
            "relative/game.exe",
            "./game.exe",
            "../game.exe",
            with_null.as_str(),
        ] {
            let err = validate_absolute_path(path).expect_err(path);
            assert_eq!(err.code(), Some("Validation"), "{path:?}");
        }
    }

    #[test]
    fn test_build_open_dialog_files_populates_title_filter_and_directory() {
        let dialog = build_open_dialog(
            OpenDialogKind::Files,
            Some("Select Game".to_string()),
            Some("Executables".to_string()),
            Some(vec![".EXE".to_string(), "*.sh".to_string()]),
            Some("/games".to_string()),
        );

        assert_eq!(dialog.kind, OpenDialogKind::Files);
        assert!(!dialog.multiple);
        assert_eq!(dialog.title.as_deref(), Some("Select Game"));
        assert_eq!(dialog.filters.len(), 1);
        assert_eq!(dialog.filters[0].name, "Executables");
        assert_eq!(dialog.filters[0].extensions, vec!["exe", "sh"]);
        assert_eq!(dialog.directory, Some(PathBuf::from("/games")));
    }

    #[test]
    fn test_build_open_dialog_defaults_filter_name_and_ignores_blank_inputs() {
        let defaulted = build_open_dialog(
            OpenDialogKind::Files,
            Some("   ".to_string()),
            Some("".to_string()),
            Some(vec!["exe".to_string()]),
            Some("  ".to_string()),
        );
        assert_eq!(defaulted.title, None);
        assert_eq!(defaulted.directory, None);
        assert_eq!(defaulted.filters.len(), 1);
        assert_eq!(defaulted.filters[0].name, "Files");
        assert_eq!(defaulted.filters[0].extensions, vec!["exe"]);

        let blank_exts = build_open_dialog(
            OpenDialogKind::Files,
            None,
            Some("Anything".to_string()),
            Some(vec!["  ".to_string(), ".".to_string()]),
            None,
        );
        assert!(blank_exts.filters.is_empty());

        let empty_exts = build_open_dialog(
            OpenDialogKind::Files,
            None,
            Some("Anything".to_string()),
            Some(vec![]),
            None,
        );
        assert!(empty_exts.filters.is_empty());
    }

    #[test]
    fn test_build_open_dialog_folders_ignores_filters() {
        let dialog = build_open_dialog(
            OpenDialogKind::Folders,
            Some("Select Folder".to_string()),
            Some("Ignored".to_string()),
            Some(vec!["exe".to_string()]),
            Some("/games".to_string()),
        );

        assert_eq!(dialog.kind, OpenDialogKind::Folders);
        assert!(!dialog.multiple);
        assert_eq!(dialog.title.as_deref(), Some("Select Folder"));
        assert_eq!(dialog.directory, Some(PathBuf::from("/games")));
        assert!(dialog.filters.is_empty());
    }

    #[test]
    fn test_first_picked_path_handles_none_empty_and_multiple() {
        assert_eq!(first_picked_path(None), None);
        assert_eq!(first_picked_path(Some(vec![])), None);
        assert_eq!(
            first_picked_path(Some(vec![PathBuf::from("/a"), PathBuf::from("/b")])),
            Some("/a".to_string())
        );
    }
}
