pub mod client;
pub mod desktop;
pub mod dto;
pub mod errors;
pub mod events;

use nsh_core::prelude::{Registry, native_module};

#[native_module("poketto-native")]
fn native(registry: &mut Registry) {
    registry
        .class::<client::PokettoClient>()
        .module::<desktop::DesktopBridge>();
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn test_native_module_registers_poketto_client_and_desktop_bridge() {
        let reg = registry();

        let classes = reg.class_specs();
        let client_spec = classes
            .iter()
            .find(|c| c.name == "PokettoClient")
            .expect("PokettoClient class must be registered");
        let actual_members: BTreeSet<&str> = client_spec.members.iter().map(|m| m.name).collect();
        let expected_members: BTreeSet<&str> = [
            "openDefault",
            "openAt",
            "initApp",
            "initFileLogger",
            "startWineScanBackground",
            "flushRunningSessionOnExit",
            "onGameExited",
            "onPlaytimeUpdated",
            "getAllGames",
            "addLocalGame",
            "removeGame",
            "updateGame",
            "setGameHidden",
            "getSettings",
            "saveVndbToken",
            "clearVndbToken",
            "setBlurNsfw",
            "setDiscordRpcEnabled",
            "setDiscordRpcButtons",
            "searchVndb",
            "fetchVndbDetail",
            "fetchVndbCharacters",
            "clearVndbCache",
            "clearAllCache",
            "vndbAuthCheck",
            "vndbGetUserVn",
            "vndbSetStatus",
            "vndbSetVote",
            "vndbRemoveVote",
            "launchGame",
            "stopTracking",
            "pollRunningGame",
            "getElapsedTime",
            "getAppExePath",
            "getPlatform",
            "getAvailableWineVersions",
            "refreshWineVersions",
            "getDefaultWineSettings",
            "getDefaultPrefixPath",
            "saveGameWineSettings",
            "saveGlobalWineDefaults",
            "isSteamRuntimeAvailable",
            "validateWineBinary",
            "readLogFile",
            "getLogPath",
        ]
        .into_iter()
        .collect();
        assert_eq!(actual_members, expected_members);
        assert_eq!(expected_members.len(), 45);

        let modules = reg.module_specs();
        let desktop_spec = modules
            .iter()
            .find(|m| m.name == "DesktopBridge")
            .expect("DesktopBridge module must be registered");
        let actual_fns: BTreeSet<&str> = desktop_spec.functions.iter().map(|f| f.name).collect();
        let expected_fns: BTreeSet<&str> = [
            "pickFile",
            "pickFolder",
            "openPath",
            "revealPath",
            "openExternalUrl",
        ]
        .into_iter()
        .collect();
        assert_eq!(actual_fns, expected_fns);
    }
}
