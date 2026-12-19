use std::collections::HashSet;
use std::path::Path;

use crate::models::{WineSource, WineType, WineVersion};

use super::classify::{classify_wine_type, format_version_name};
use super::detect::{
    detect_proton_in_folder, detect_wine_in_folder, validate_and_get_wine_version,
};
use super::steam::{get_steam_compat_paths, get_steam_proton_paths};

const SYSTEM_WINE_PATHS: &[&str] = &[
    "/usr/bin/wine",
    "/usr/bin/wine64",
    "/opt/wine-stable/bin/wine",
    "/opt/wine-staging/bin/wine",
];

fn get_system_wine() -> Vec<WineVersion> {
    let mut versions = Vec::new();

    for path_str in SYSTEM_WINE_PATHS {
        let path = Path::new(path_str);
        if path.exists() && path.is_file() {
            if let Some(version) = validate_and_get_wine_version(path_str) {
                let name = if path_str.contains("wine64") {
                    format!("Wine {} (64-bit)", version)
                } else if path_str.contains("staging") {
                    format!("Wine Staging {}", version)
                } else {
                    format!("Wine {}", version)
                };

                versions.push(WineVersion {
                    name,
                    binary_path: path_str.to_string(),
                    lib_path: None,
                    wine_type: WineType::Wine,
                    version: Some(version),
                    source: Some(WineSource::System),
                });
            }
        }
    }

    if let Some(home) = dirs::home_dir() {
        let local_wine = home.join(".local/bin/wine");
        if local_wine.exists() {
            if let Some(path_str) = local_wine.to_str() {
                if let Some(version) = validate_and_get_wine_version(path_str) {
                    versions.push(WineVersion {
                        name: format!("Wine {} (local)", version),
                        binary_path: path_str.to_string(),
                        lib_path: None,
                        wine_type: WineType::Wine,
                        version: Some(version),
                        source: Some(WineSource::System),
                    });
                }
            }
        }
    }

    versions
}

fn scan_opt_directory() -> Vec<WineVersion> {
    let opt_dir = Path::new("/opt");
    let mut versions = Vec::new();

    if !opt_dir.exists() {
        return versions;
    }

    if let Ok(entries) = std::fs::read_dir(opt_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }

            let folder_name = match path.file_name().and_then(|n| n.to_str()) {
                Some(name) => name,
                None => continue,
            };

            let name_lower = folder_name.to_lowercase();

            if name_lower.starts_with("proton") || name_lower.starts_with("wine") {
                if let Some(mut version) = detect_proton_in_folder(&path) {
                    version.wine_type = classify_wine_type(folder_name);
                    version.name = format_version_name(folder_name);
                    version.source = Some(WineSource::Opt);
                    versions.push(version);
                } else if let Some(mut version) = detect_wine_in_folder(&path) {
                    version.source = Some(WineSource::Opt);
                    versions.push(version);
                }
            }
        }
    }

    versions
}

fn get_installed_proton() -> Vec<WineVersion> {
    let mut versions = Vec::new();

    versions.extend(scan_opt_directory());

    for compat_path in get_steam_compat_paths() {
        let source = if compat_path
            .to_str()
            .unwrap_or("")
            .contains(".var/app/com.valvesoftware.Steam")
        {
            WineSource::SteamFlatpak
        } else {
            WineSource::Steam
        };

        if let Ok(entries) = std::fs::read_dir(&compat_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(mut version) = detect_proton_in_folder(&path) {
                        let folder_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                        version.wine_type = classify_wine_type(folder_name);
                        version.name = format_version_name(folder_name);
                        version.source = Some(source.clone());
                        versions.push(version);
                    }
                }
            }
        }
    }

    versions
}

fn get_steam_proton() -> Vec<WineVersion> {
    let mut versions = Vec::new();

    for common_path in get_steam_proton_paths() {
        let source = if common_path
            .to_str()
            .unwrap_or("")
            .contains(".var/app/com.valvesoftware.Steam")
        {
            WineSource::SteamFlatpak
        } else {
            WineSource::Steam
        };

        if let Ok(entries) = std::fs::read_dir(&common_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        if name.starts_with("Proton") {
                            if let Some(mut version) = detect_proton_in_folder(&path) {
                                version.source = Some(source.clone());
                                versions.push(version);
                            }
                        }
                    }
                }
            }
        }
    }

    versions
}

fn get_lutris_wine() -> Vec<WineVersion> {
    let mut versions = Vec::new();

    if let Some(home) = dirs::home_dir() {
        let lutris_path = home.join(".local/share/lutris/runners/wine");

        if lutris_path.exists() {
            if let Ok(entries) = std::fs::read_dir(&lutris_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        if let Some(mut version) = detect_wine_in_folder(&path) {
                            version.wine_type = WineType::Lutris;
                            version.source = Some(WineSource::Lutris);
                            let folder_name = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("unknown");
                            version.name = format!("Lutris: {}", folder_name);
                            versions.push(version);
                        }
                    }
                }
            }
        }
    }

    versions
}

fn get_bottles_wine() -> Vec<WineVersion> {
    let mut versions = Vec::new();

    if let Some(home) = dirs::home_dir() {
        let bottles_paths = [
            (
                home.join(".local/share/bottles/runners"),
                WineSource::Bottles,
            ),
            (
                home.join(".var/app/com.usebottles.bottles/data/bottles/runners"),
                WineSource::BottlesFlatpak,
            ),
        ];

        for (runners_path, source) in bottles_paths {
            if !runners_path.exists() {
                continue;
            }

            if let Ok(entries) = std::fs::read_dir(&runners_path) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let folder_name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("unknown");

                        if let Some(mut version) = detect_wine_in_folder(&path) {
                            version.wine_type = WineType::Bottles;
                            version.source = Some(source.clone());
                            version.name = format!("Bottles: {}", folder_name);
                            versions.push(version);
                        } else if let Some(mut version) = detect_proton_in_folder(&path) {
                            version.wine_type = WineType::Bottles;
                            version.source = Some(source.clone());
                            version.name = format!("Bottles: {}", folder_name);
                            versions.push(version);
                        }
                    }
                }
            }
        }
    }

    versions
}

fn dedupe_key(version: &WineVersion) -> (WineType, String) {
    let normalized = version
        .name
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    (version.wine_type.clone(), normalized)
}

fn dedupe_versions(versions: Vec<WineVersion>) -> Vec<WineVersion> {
    let mut seen_paths = HashSet::new();
    let mut seen_runners = HashSet::new();
    versions
        .into_iter()
        .filter(|version| {
            let canonical = std::fs::canonicalize(Path::new(&version.binary_path))
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_else(|_| version.binary_path.clone());
            seen_paths.insert(canonical) && seen_runners.insert(dedupe_key(version))
        })
        .collect()
}

pub fn get_all_wine_versions() -> Vec<WineVersion> {
    let mut versions = Vec::new();

    versions.extend(get_system_wine());
    versions.extend(get_installed_proton());
    versions.extend(get_steam_proton());
    versions.extend(get_lutris_wine());
    versions.extend(get_bottles_wine());

    dedupe_versions(versions)
}

pub fn get_default_wine() -> Option<WineVersion> {
    for path_str in ["/usr/bin/wine", "/usr/bin/wine64"] {
        let path = Path::new(path_str);
        if path.exists() {
            if let Some(version) = validate_and_get_wine_version(path_str) {
                return Some(WineVersion {
                    name: format!("Wine {}", version),
                    binary_path: path_str.to_string(),
                    lib_path: None,
                    wine_type: WineType::Wine,
                    version: Some(version),
                    source: Some(WineSource::System),
                });
            }
        }
    }

    get_all_wine_versions().into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::WineType;

    fn sample(path: &str, name: &str, wine_type: WineType) -> WineVersion {
        WineVersion {
            name: name.to_string(),
            binary_path: path.to_string(),
            lib_path: None,
            wine_type,
            version: None,
            source: None,
        }
    }

    #[test]
    fn test_same_runner_from_different_paths_merges() {
        let versions = vec![
            sample("/usr/bin/wine", "Wine 9.0", WineType::Wine),
            sample("/usr/bin/wine64", "Wine 9.0", WineType::Wine),
            sample("/opt/wine-9.0/bin/wine", "wine-9.0", WineType::Wine),
        ];
        let deduped = dedupe_versions(versions);
        assert_eq!(deduped.len(), 1);
        assert_eq!(deduped[0].binary_path, "/usr/bin/wine");
    }

    #[test]
    fn test_separator_and_case_variants_merge() {
        let versions = vec![
            sample("/a/proton", "Proton 9.0", WineType::Proton),
            sample("/b/proton", "proton-9.0", WineType::Proton),
        ];
        assert_eq!(dedupe_versions(versions).len(), 1);
    }

    #[test]
    fn test_distinct_runners_survive() {
        let versions = vec![
            sample("/other/wine", "Wine 9.0", WineType::ProtonGE),
            sample("/usr/bin/wine", "Wine 9.0", WineType::Wine),
            sample("/opt/staging/bin/wine", "Wine Staging 9.0", WineType::Wine),
        ];
        assert_eq!(dedupe_versions(versions).len(), 3);
    }
}
