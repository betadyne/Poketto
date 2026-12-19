pub mod classify;
pub mod prefix;
pub mod steam;

pub use classify::{classify_wine_type, format_version_name, format_wine_name};
pub use prefix::{ensure_prefix_exists, get_default_prefix_path, get_global_prefix_path};
pub use steam::{
    extract_vdf_value, get_steam_compat_paths, get_steam_path, get_steam_proton_paths,
    get_steam_run_path, is_steam_runtime_available, parse_steam_library_folders,
};
