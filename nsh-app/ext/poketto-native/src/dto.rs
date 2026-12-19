use std::collections::BTreeMap;

use nsh_core::prelude::{JsObject, PropEnum};
use poketto_core::models::{
    AppSettings, CustomPresence, GameExitedPayload, GameMetadata, GameType, PlaytimeUpdatedPayload,
    PresenceActivityType, PresenceTimestampMode, VndbAuthInfo, VndbCharacter, VndbCharacterVn,
    VndbImage, VndbLabel, VndbProducer, VndbSearchResult, VndbTag, VndbTrait, VndbUserListItem,
    VndbVnDetail, WineSettings, WineSource, WineType, WineVersion,
};

#[derive(Debug, Clone, PartialEq, Eq, PropEnum)]
pub enum WineTypeDto {
    Wine,
    WineGE,
    WineStaging,
    WineTKG,
    Proton,
    ProtonGE,
    ProtonCachyOS,
    ProtonTKG,
    Lutris,
    Bottles,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, PropEnum)]
pub enum WineSourceDto {
    System,
    Opt,
    Steam,
    SteamFlatpak,
    Lutris,
    Bottles,
    BottlesFlatpak,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Eq, PropEnum)]
pub enum GameTypeDto {
    WindowsExe,
    LinuxNative,
}

#[derive(Debug, Clone, PartialEq, Eq, PropEnum)]
pub enum PresenceActivityTypeDto {
    Playing,
    Listening,
    Watching,
    Competing,
}

#[derive(Debug, Clone, PartialEq, Eq, PropEnum)]
pub enum PresenceTimestampModeDto {
    SessionStart,
    Custom,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct WineVersionDto {
    pub name: String,
    pub binary_path: String,
    pub lib_path: Option<String>,
    pub wine_type: WineTypeDto,
    pub version: Option<String>,
    pub source: Option<WineSourceDto>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct WineSettingsDto {
    pub use_global_prefix: bool,
    pub wine_prefix: Option<String>,
    pub wine_version: Option<String>,
    pub wine_type: Option<WineTypeDto>,
    pub use_steam_runtime: bool,
    pub env_vars: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct CustomPresenceDto {
    pub client_id: Option<String>,
    pub activity_type: Option<PresenceActivityTypeDto>,
    pub name: Option<String>,
    pub details: Option<String>,
    pub details_url: Option<String>,
    pub state: Option<String>,
    pub state_url: Option<String>,
    pub party_size: Option<u32>,
    pub party_max: Option<u32>,
    pub timestamp_mode: Option<PresenceTimestampModeDto>,
    pub custom_start: Option<i64>,
    pub custom_end: Option<i64>,
    pub large_image: Option<String>,
    pub large_text: Option<String>,
    pub large_url: Option<String>,
    pub small_image: Option<String>,
    pub small_text: Option<String>,
    pub small_url: Option<String>,
    pub button1_text: Option<String>,
    pub button1_url: Option<String>,
    pub button2_text: Option<String>,
    pub button2_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct GameMetadataDto {
    pub id: String,
    pub title: String,
    pub path: String,
    pub vndb_id: Option<String>,
    pub steam_app_id: Option<String>,
    pub discord_status: Option<String>,
    pub cover_url: Option<String>,
    pub play_time: u64,
    pub is_finished: bool,
    pub last_played: Option<String>,
    pub is_hidden: bool,
    pub show_spoilers: bool,
    pub game_type: Option<GameTypeDto>,
    pub wine_settings: Option<WineSettingsDto>,
    pub custom_presence: Option<CustomPresenceDto>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct AppSettingsDto {
    pub vndb_token: Option<String>,
    pub vndb_user_id: Option<String>,
    pub blur_nsfw: bool,
    pub discord_rpc_enabled: bool,
    pub discord_btn_vndb_game: bool,
    pub discord_btn_vndb_profile: bool,
    pub discord_btn_github: bool,
    pub default_wine_prefix: Option<String>,
    pub default_wine_binary: Option<String>,
    pub use_steam_runtime: bool,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbImageDto {
    pub url: String,
    pub sexual: f64,
    pub violence: f64,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbSearchResultDto {
    pub id: String,
    pub title: String,
    pub image: Option<VndbImageDto>,
    pub released: Option<String>,
    pub rating: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbTagDto {
    pub id: String,
    pub name: String,
    pub rating: f64,
    pub spoiler: i32,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbProducerDto {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbVnDetailDto {
    pub id: String,
    pub title: String,
    pub image: Option<VndbImageDto>,
    pub released: Option<String>,
    pub rating: Option<f64>,
    pub description: Option<String>,
    pub length: Option<i32>,
    pub length_minutes: Option<i32>,
    pub tags: Option<Vec<VndbTagDto>>,
    pub developers: Option<Vec<VndbProducerDto>>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbTraitDto {
    pub id: String,
    pub name: String,
    pub group_id: Option<String>,
    pub group_name: Option<String>,
    pub spoiler: i32,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbCharacterVnDto {
    pub id: String,
    pub role: String,
    pub spoiler: i32,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbCharacterDto {
    pub id: String,
    pub name: String,
    pub original: Option<String>,
    pub aliases: Option<Vec<String>>,
    pub image: Option<VndbImageDto>,
    pub description: Option<String>,
    pub blood_type: Option<String>,
    pub height: Option<i32>,
    pub weight: Option<i32>,
    pub bust: Option<i32>,
    pub waist: Option<i32>,
    pub hips: Option<i32>,
    pub cup: Option<String>,
    pub age: Option<i32>,
    pub birthday: Option<Vec<i32>>,
    pub sex: Option<Vec<Option<String>>>,
    pub vns: Option<Vec<VndbCharacterVnDto>>,
    pub traits: Option<Vec<VndbTraitDto>>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbLabelDto {
    pub id: i32,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbUserListItemDto {
    pub id: String,
    pub vote: Option<i32>,
    pub labels: Option<Vec<VndbLabelDto>>,
    pub started: Option<String>,
    pub finished: Option<String>,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct VndbAuthInfoDto {
    pub id: String,
    pub username: String,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct GameExitedDto {
    pub game_id: String,
    pub play_minutes: u64,
}

#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct PlaytimeUpdatedDto {
    pub game_id: String,
    pub duration_seconds: u64,
}

impl From<WineType> for WineTypeDto {
    fn from(value: WineType) -> Self {
        match value {
            WineType::Wine => Self::Wine,
            WineType::WineGE => Self::WineGE,
            WineType::WineStaging => Self::WineStaging,
            WineType::WineTKG => Self::WineTKG,
            WineType::Proton => Self::Proton,
            WineType::ProtonGE => Self::ProtonGE,
            WineType::ProtonCachyOS => Self::ProtonCachyOS,
            WineType::ProtonTKG => Self::ProtonTKG,
            WineType::Lutris => Self::Lutris,
            WineType::Bottles => Self::Bottles,
            WineType::Custom => Self::Custom,
        }
    }
}

impl From<WineTypeDto> for WineType {
    fn from(value: WineTypeDto) -> Self {
        match value {
            WineTypeDto::Wine => Self::Wine,
            WineTypeDto::WineGE => Self::WineGE,
            WineTypeDto::WineStaging => Self::WineStaging,
            WineTypeDto::WineTKG => Self::WineTKG,
            WineTypeDto::Proton => Self::Proton,
            WineTypeDto::ProtonGE => Self::ProtonGE,
            WineTypeDto::ProtonCachyOS => Self::ProtonCachyOS,
            WineTypeDto::ProtonTKG => Self::ProtonTKG,
            WineTypeDto::Lutris => Self::Lutris,
            WineTypeDto::Bottles => Self::Bottles,
            WineTypeDto::Custom => Self::Custom,
        }
    }
}

impl From<WineSource> for WineSourceDto {
    fn from(value: WineSource) -> Self {
        match value {
            WineSource::System => Self::System,
            WineSource::Opt => Self::Opt,
            WineSource::Steam => Self::Steam,
            WineSource::SteamFlatpak => Self::SteamFlatpak,
            WineSource::Lutris => Self::Lutris,
            WineSource::Bottles => Self::Bottles,
            WineSource::BottlesFlatpak => Self::BottlesFlatpak,
            WineSource::Custom => Self::Custom,
        }
    }
}

impl From<WineSourceDto> for WineSource {
    fn from(value: WineSourceDto) -> Self {
        match value {
            WineSourceDto::System => Self::System,
            WineSourceDto::Opt => Self::Opt,
            WineSourceDto::Steam => Self::Steam,
            WineSourceDto::SteamFlatpak => Self::SteamFlatpak,
            WineSourceDto::Lutris => Self::Lutris,
            WineSourceDto::Bottles => Self::Bottles,
            WineSourceDto::BottlesFlatpak => Self::BottlesFlatpak,
            WineSourceDto::Custom => Self::Custom,
        }
    }
}

impl From<GameType> for GameTypeDto {
    fn from(value: GameType) -> Self {
        match value {
            GameType::WindowsExe => Self::WindowsExe,
            GameType::LinuxNative => Self::LinuxNative,
        }
    }
}

impl From<GameTypeDto> for GameType {
    fn from(value: GameTypeDto) -> Self {
        match value {
            GameTypeDto::WindowsExe => Self::WindowsExe,
            GameTypeDto::LinuxNative => Self::LinuxNative,
        }
    }
}

impl From<PresenceActivityType> for PresenceActivityTypeDto {
    fn from(value: PresenceActivityType) -> Self {
        match value {
            PresenceActivityType::Playing => Self::Playing,
            PresenceActivityType::Listening => Self::Listening,
            PresenceActivityType::Watching => Self::Watching,
            PresenceActivityType::Competing => Self::Competing,
        }
    }
}

impl From<PresenceActivityTypeDto> for PresenceActivityType {
    fn from(value: PresenceActivityTypeDto) -> Self {
        match value {
            PresenceActivityTypeDto::Playing => Self::Playing,
            PresenceActivityTypeDto::Listening => Self::Listening,
            PresenceActivityTypeDto::Watching => Self::Watching,
            PresenceActivityTypeDto::Competing => Self::Competing,
        }
    }
}

impl From<PresenceTimestampMode> for PresenceTimestampModeDto {
    fn from(value: PresenceTimestampMode) -> Self {
        match value {
            PresenceTimestampMode::SessionStart => Self::SessionStart,
            PresenceTimestampMode::Custom => Self::Custom,
        }
    }
}

impl From<PresenceTimestampModeDto> for PresenceTimestampMode {
    fn from(value: PresenceTimestampModeDto) -> Self {
        match value {
            PresenceTimestampModeDto::SessionStart => Self::SessionStart,
            PresenceTimestampModeDto::Custom => Self::Custom,
        }
    }
}

impl From<WineVersion> for WineVersionDto {
    fn from(value: WineVersion) -> Self {
        Self {
            name: value.name,
            binary_path: value.binary_path,
            lib_path: value.lib_path,
            wine_type: value.wine_type.into(),
            version: value.version,
            source: value.source.map(Into::into),
        }
    }
}

impl From<WineVersionDto> for WineVersion {
    fn from(value: WineVersionDto) -> Self {
        Self {
            name: value.name,
            binary_path: value.binary_path,
            lib_path: value.lib_path,
            wine_type: value.wine_type.into(),
            version: value.version,
            source: value.source.map(Into::into),
        }
    }
}

impl From<WineSettings> for WineSettingsDto {
    fn from(value: WineSettings) -> Self {
        Self {
            use_global_prefix: value.use_global_prefix,
            wine_prefix: value.wine_prefix,
            wine_version: value.wine_version,
            wine_type: value.wine_type.map(Into::into),
            use_steam_runtime: value.use_steam_runtime,
            env_vars: value.env_vars.into_iter().collect(),
        }
    }
}

impl From<WineSettingsDto> for WineSettings {
    fn from(value: WineSettingsDto) -> Self {
        Self {
            use_global_prefix: value.use_global_prefix,
            wine_prefix: value.wine_prefix,
            wine_version: value.wine_version,
            wine_type: value.wine_type.map(Into::into),
            use_steam_runtime: value.use_steam_runtime,
            env_vars: value.env_vars.into_iter().collect(),
        }
    }
}

impl From<CustomPresence> for CustomPresenceDto {
    fn from(value: CustomPresence) -> Self {
        Self {
            client_id: value.client_id,
            activity_type: value.activity_type.map(Into::into),
            name: value.name,
            details: value.details,
            details_url: value.details_url,
            state: value.state,
            state_url: value.state_url,
            party_size: value.party_size,
            party_max: value.party_max,
            timestamp_mode: value.timestamp_mode.map(Into::into),
            custom_start: value.custom_start,
            custom_end: value.custom_end,
            large_image: value.large_image,
            large_text: value.large_text,
            large_url: value.large_url,
            small_image: value.small_image,
            small_text: value.small_text,
            small_url: value.small_url,
            button1_text: value.button1_text,
            button1_url: value.button1_url,
            button2_text: value.button2_text,
            button2_url: value.button2_url,
        }
    }
}

impl From<CustomPresenceDto> for CustomPresence {
    fn from(value: CustomPresenceDto) -> Self {
        Self {
            client_id: value.client_id,
            activity_type: value.activity_type.map(Into::into),
            name: value.name,
            details: value.details,
            details_url: value.details_url,
            state: value.state,
            state_url: value.state_url,
            party_size: value.party_size,
            party_max: value.party_max,
            timestamp_mode: value.timestamp_mode.map(Into::into),
            custom_start: value.custom_start,
            custom_end: value.custom_end,
            large_image: value.large_image,
            large_text: value.large_text,
            large_url: value.large_url,
            small_image: value.small_image,
            small_text: value.small_text,
            small_url: value.small_url,
            button1_text: value.button1_text,
            button1_url: value.button1_url,
            button2_text: value.button2_text,
            button2_url: value.button2_url,
        }
    }
}

impl From<GameMetadata> for GameMetadataDto {
    fn from(value: GameMetadata) -> Self {
        Self {
            id: value.id,
            title: value.title,
            path: value.path,
            vndb_id: value.vndb_id,
            steam_app_id: value.steam_app_id,
            discord_status: value.discord_status,
            cover_url: value.cover_url,
            play_time: value.play_time,
            is_finished: value.is_finished,
            last_played: value.last_played,
            is_hidden: value.is_hidden,
            show_spoilers: value.show_spoilers,
            game_type: value.game_type.map(Into::into),
            wine_settings: value.wine_settings.map(Into::into),
            custom_presence: value.custom_presence.map(Into::into),
        }
    }
}

impl From<GameMetadataDto> for GameMetadata {
    fn from(value: GameMetadataDto) -> Self {
        Self {
            id: value.id,
            title: value.title,
            path: value.path,
            vndb_id: value.vndb_id,
            steam_app_id: value.steam_app_id,
            discord_status: value.discord_status,
            cover_url: value.cover_url,
            play_time: value.play_time,
            is_finished: value.is_finished,
            last_played: value.last_played,
            is_hidden: value.is_hidden,
            show_spoilers: value.show_spoilers,
            game_type: value.game_type.map(Into::into),
            wine_settings: value.wine_settings.map(Into::into),
            custom_presence: value.custom_presence.map(Into::into),
        }
    }
}

impl From<AppSettings> for AppSettingsDto {
    fn from(value: AppSettings) -> Self {
        Self {
            vndb_token: value.vndb_token,
            vndb_user_id: value.vndb_user_id,
            blur_nsfw: value.blur_nsfw,
            discord_rpc_enabled: value.discord_rpc_enabled,
            discord_btn_vndb_game: value.discord_btn_vndb_game,
            discord_btn_vndb_profile: value.discord_btn_vndb_profile,
            discord_btn_github: value.discord_btn_github,
            default_wine_prefix: value.default_wine_prefix,
            default_wine_binary: value.default_wine_binary,
            use_steam_runtime: value.use_steam_runtime,
        }
    }
}

impl From<AppSettingsDto> for AppSettings {
    fn from(value: AppSettingsDto) -> Self {
        Self {
            vndb_token: value.vndb_token,
            vndb_user_id: value.vndb_user_id,
            blur_nsfw: value.blur_nsfw,
            discord_rpc_enabled: value.discord_rpc_enabled,
            discord_btn_vndb_game: value.discord_btn_vndb_game,
            discord_btn_vndb_profile: value.discord_btn_vndb_profile,
            discord_btn_github: value.discord_btn_github,
            default_wine_prefix: value.default_wine_prefix,
            default_wine_binary: value.default_wine_binary,
            use_steam_runtime: value.use_steam_runtime,
        }
    }
}

impl From<VndbImage> for VndbImageDto {
    fn from(value: VndbImage) -> Self {
        Self {
            url: value.url,
            sexual: value.sexual,
            violence: value.violence,
        }
    }
}

impl From<VndbImageDto> for VndbImage {
    fn from(value: VndbImageDto) -> Self {
        Self {
            url: value.url,
            sexual: value.sexual,
            violence: value.violence,
        }
    }
}

impl From<VndbSearchResult> for VndbSearchResultDto {
    fn from(value: VndbSearchResult) -> Self {
        Self {
            id: value.id,
            title: value.title,
            image: value.image.map(Into::into),
            released: value.released,
            rating: value.rating,
        }
    }
}

impl From<VndbSearchResultDto> for VndbSearchResult {
    fn from(value: VndbSearchResultDto) -> Self {
        Self {
            id: value.id,
            title: value.title,
            image: value.image.map(Into::into),
            released: value.released,
            rating: value.rating,
        }
    }
}

impl From<VndbTag> for VndbTagDto {
    fn from(value: VndbTag) -> Self {
        Self {
            id: value.id,
            name: value.name,
            rating: value.rating,
            spoiler: value.spoiler,
        }
    }
}

impl From<VndbTagDto> for VndbTag {
    fn from(value: VndbTagDto) -> Self {
        Self {
            id: value.id,
            name: value.name,
            rating: value.rating,
            spoiler: value.spoiler,
        }
    }
}

impl From<VndbProducer> for VndbProducerDto {
    fn from(value: VndbProducer) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

impl From<VndbProducerDto> for VndbProducer {
    fn from(value: VndbProducerDto) -> Self {
        Self {
            id: value.id,
            name: value.name,
        }
    }
}

impl From<VndbVnDetail> for VndbVnDetailDto {
    fn from(value: VndbVnDetail) -> Self {
        Self {
            id: value.id,
            title: value.title,
            image: value.image.map(Into::into),
            released: value.released,
            rating: value.rating,
            description: value.description,
            length: value.length,
            length_minutes: value.length_minutes,
            tags: value
                .tags
                .map(|items| items.into_iter().map(Into::into).collect()),
            developers: value
                .developers
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<VndbVnDetailDto> for VndbVnDetail {
    fn from(value: VndbVnDetailDto) -> Self {
        Self {
            id: value.id,
            title: value.title,
            image: value.image.map(Into::into),
            released: value.released,
            rating: value.rating,
            description: value.description,
            length: value.length,
            length_minutes: value.length_minutes,
            tags: value
                .tags
                .map(|items| items.into_iter().map(Into::into).collect()),
            developers: value
                .developers
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<VndbTrait> for VndbTraitDto {
    fn from(value: VndbTrait) -> Self {
        Self {
            id: value.id,
            name: value.name,
            group_id: value.group_id,
            group_name: value.group_name,
            spoiler: value.spoiler,
        }
    }
}

impl From<VndbTraitDto> for VndbTrait {
    fn from(value: VndbTraitDto) -> Self {
        Self {
            id: value.id,
            name: value.name,
            group_id: value.group_id,
            group_name: value.group_name,
            spoiler: value.spoiler,
        }
    }
}

impl From<VndbCharacterVn> for VndbCharacterVnDto {
    fn from(value: VndbCharacterVn) -> Self {
        Self {
            id: value.id,
            role: value.role,
            spoiler: value.spoiler,
        }
    }
}

impl From<VndbCharacterVnDto> for VndbCharacterVn {
    fn from(value: VndbCharacterVnDto) -> Self {
        Self {
            id: value.id,
            role: value.role,
            spoiler: value.spoiler,
        }
    }
}

impl From<VndbCharacter> for VndbCharacterDto {
    fn from(value: VndbCharacter) -> Self {
        Self {
            id: value.id,
            name: value.name,
            original: value.original,
            aliases: value.aliases,
            image: value.image.map(Into::into),
            description: value.description,
            blood_type: value.blood_type,
            height: value.height,
            weight: value.weight,
            bust: value.bust,
            waist: value.waist,
            hips: value.hips,
            cup: value.cup,
            age: value.age,
            birthday: value.birthday,
            sex: value.sex,
            vns: value
                .vns
                .map(|items| items.into_iter().map(Into::into).collect()),
            traits: value
                .traits
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<VndbCharacterDto> for VndbCharacter {
    fn from(value: VndbCharacterDto) -> Self {
        Self {
            id: value.id,
            name: value.name,
            original: value.original,
            aliases: value.aliases,
            image: value.image.map(Into::into),
            description: value.description,
            blood_type: value.blood_type,
            height: value.height,
            weight: value.weight,
            bust: value.bust,
            waist: value.waist,
            hips: value.hips,
            cup: value.cup,
            age: value.age,
            birthday: value.birthday,
            sex: value.sex,
            vns: value
                .vns
                .map(|items| items.into_iter().map(Into::into).collect()),
            traits: value
                .traits
                .map(|items| items.into_iter().map(Into::into).collect()),
        }
    }
}

impl From<VndbLabel> for VndbLabelDto {
    fn from(value: VndbLabel) -> Self {
        Self {
            id: value.id,
            label: value.label,
        }
    }
}

impl From<VndbLabelDto> for VndbLabel {
    fn from(value: VndbLabelDto) -> Self {
        Self {
            id: value.id,
            label: value.label,
        }
    }
}

impl From<VndbUserListItem> for VndbUserListItemDto {
    fn from(value: VndbUserListItem) -> Self {
        Self {
            id: value.id,
            vote: value.vote,
            labels: value
                .labels
                .map(|items| items.into_iter().map(Into::into).collect()),
            started: value.started,
            finished: value.finished,
        }
    }
}

impl From<VndbUserListItemDto> for VndbUserListItem {
    fn from(value: VndbUserListItemDto) -> Self {
        Self {
            id: value.id,
            vote: value.vote,
            labels: value
                .labels
                .map(|items| items.into_iter().map(Into::into).collect()),
            started: value.started,
            finished: value.finished,
        }
    }
}

impl From<VndbAuthInfo> for VndbAuthInfoDto {
    fn from(value: VndbAuthInfo) -> Self {
        Self {
            id: value.id,
            username: value.username,
        }
    }
}

impl From<VndbAuthInfoDto> for VndbAuthInfo {
    fn from(value: VndbAuthInfoDto) -> Self {
        Self {
            id: value.id,
            username: value.username,
        }
    }
}

impl From<GameExitedPayload> for GameExitedDto {
    fn from(value: GameExitedPayload) -> Self {
        Self {
            game_id: value.game_id,
            play_minutes: value.play_minutes,
        }
    }
}

impl From<GameExitedDto> for GameExitedPayload {
    fn from(value: GameExitedDto) -> Self {
        Self {
            game_id: value.game_id,
            play_minutes: value.play_minutes,
        }
    }
}

impl From<PlaytimeUpdatedPayload> for PlaytimeUpdatedDto {
    fn from(value: PlaytimeUpdatedPayload) -> Self {
        Self {
            game_id: value.game_id,
            duration_seconds: value.duration_seconds,
        }
    }
}

impl From<PlaytimeUpdatedDto> for PlaytimeUpdatedPayload {
    fn from(value: PlaytimeUpdatedDto) -> Self {
        Self {
            game_id: value.game_id,
            duration_seconds: value.duration_seconds,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use nsh_core::element::{from_json, to_json};

    use super::*;

    fn sample_wine_settings() -> WineSettings {
        let mut env_vars = HashMap::new();
        env_vars.insert("WINEPREFIX".to_string(), "/games/prefix".to_string());
        env_vars.insert("WINEDEBUG".to_string(), "-all".to_string());
        env_vars.insert("DXVK_HUD".to_string(), "fps".to_string());

        WineSettings {
            use_global_prefix: true,
            wine_prefix: Some("/games/prefix".to_string()),
            wine_version: Some("/usr/bin/wine".to_string()),
            wine_type: Some(WineType::ProtonGE),
            use_steam_runtime: true,
            env_vars,
        }
    }

    fn sample_custom_presence() -> CustomPresence {
        CustomPresence {
            client_id: Some("1234567890".to_string()),
            activity_type: Some(PresenceActivityType::Listening),
            name: Some("Poketto".to_string()),
            details: Some("Reading".to_string()),
            details_url: Some("https://vndb.org/v1".to_string()),
            state: Some("Chapter 2".to_string()),
            state_url: Some("https://vndb.org/u1".to_string()),
            party_size: Some(1),
            party_max: Some(4),
            timestamp_mode: Some(PresenceTimestampMode::Custom),
            custom_start: Some(1_700_000_000),
            custom_end: Some(1_700_003_600),
            large_image: Some("https://example.com/large.png".to_string()),
            large_text: Some("Cover".to_string()),
            large_url: Some("https://example.com/large".to_string()),
            small_image: Some("https://example.com/small.png".to_string()),
            small_text: Some("Icon".to_string()),
            small_url: Some("https://example.com/small".to_string()),
            button1_text: Some("VNDB".to_string()),
            button1_url: Some("https://vndb.org/v1".to_string()),
            button2_text: Some("GitHub".to_string()),
            button2_url: Some("https://github.com/betadyne/Poketto".to_string()),
        }
    }

    #[test]
    fn test_prop_enums_roundtrip_and_camel_case_wire_values() {
        let wine_types = [
            (WineType::Wine, "wine"),
            (WineType::WineGE, "wineGE"),
            (WineType::WineStaging, "wineStaging"),
            (WineType::WineTKG, "wineTKG"),
            (WineType::Proton, "proton"),
            (WineType::ProtonGE, "protonGE"),
            (WineType::ProtonCachyOS, "protonCachyOS"),
            (WineType::ProtonTKG, "protonTKG"),
            (WineType::Lutris, "lutris"),
            (WineType::Bottles, "bottles"),
            (WineType::Custom, "custom"),
        ];
        for (variant, expected) in wine_types {
            let dto = WineTypeDto::from(variant.clone());
            let json = to_json(&dto).unwrap();
            assert_eq!(json.as_str(), Some(expected));
            let decoded: WineTypeDto = from_json(&json).unwrap();
            assert_eq!(decoded, dto);
            assert_eq!(WineType::from(decoded), variant);
        }

        let wine_sources = [
            (WineSource::System, "system"),
            (WineSource::Opt, "opt"),
            (WineSource::Steam, "steam"),
            (WineSource::SteamFlatpak, "steamFlatpak"),
            (WineSource::Lutris, "lutris"),
            (WineSource::Bottles, "bottles"),
            (WineSource::BottlesFlatpak, "bottlesFlatpak"),
            (WineSource::Custom, "custom"),
        ];
        for (variant, expected) in wine_sources {
            let dto = WineSourceDto::from(variant.clone());
            let json = to_json(&dto).unwrap();
            assert_eq!(json.as_str(), Some(expected));
            let decoded: WineSourceDto = from_json(&json).unwrap();
            assert_eq!(decoded, dto);
            assert_eq!(WineSource::from(decoded), variant);
        }

        let game_types = [
            (GameType::WindowsExe, "windowsExe"),
            (GameType::LinuxNative, "linuxNative"),
        ];
        for (variant, expected) in game_types {
            let dto = GameTypeDto::from(variant.clone());
            let json = to_json(&dto).unwrap();
            assert_eq!(json.as_str(), Some(expected));
            let decoded: GameTypeDto = from_json(&json).unwrap();
            assert_eq!(decoded, dto);
            assert_eq!(GameType::from(decoded), variant);
        }

        let activity_types = [
            (PresenceActivityType::Playing, "playing"),
            (PresenceActivityType::Listening, "listening"),
            (PresenceActivityType::Watching, "watching"),
            (PresenceActivityType::Competing, "competing"),
        ];
        for (variant, expected) in activity_types {
            let dto = PresenceActivityTypeDto::from(variant.clone());
            let json = to_json(&dto).unwrap();
            assert_eq!(json.as_str(), Some(expected));
            let decoded: PresenceActivityTypeDto = from_json(&json).unwrap();
            assert_eq!(decoded, dto);
            assert_eq!(PresenceActivityType::from(decoded), variant);
        }

        let timestamp_modes = [
            (PresenceTimestampMode::SessionStart, "sessionStart"),
            (PresenceTimestampMode::Custom, "custom"),
        ];
        for (variant, expected) in timestamp_modes {
            let dto = PresenceTimestampModeDto::from(variant.clone());
            let json = to_json(&dto).unwrap();
            assert_eq!(json.as_str(), Some(expected));
            let decoded: PresenceTimestampModeDto = from_json(&json).unwrap();
            assert_eq!(decoded, dto);
            assert_eq!(PresenceTimestampMode::from(decoded), variant);
        }
    }

    #[test]
    fn test_wine_settings_dto_roundtrip_and_env_vars() {
        let core = sample_wine_settings();
        let expected_env = core.env_vars.clone();
        let dto = WineSettingsDto::from(core);
        let json = to_json(&dto).unwrap();

        assert_eq!(json["useGlobalPrefix"].as_bool(), Some(true));
        assert_eq!(json["winePrefix"].as_str(), Some("/games/prefix"));
        assert_eq!(json["wineVersion"].as_str(), Some("/usr/bin/wine"));
        assert_eq!(json["wineType"].as_str(), Some("protonGE"));
        assert_eq!(json["useSteamRuntime"].as_bool(), Some(true));
        assert_eq!(
            json["envVars"]["WINEPREFIX"].as_str(),
            Some("/games/prefix")
        );
        assert_eq!(json["envVars"]["WINEDEBUG"].as_str(), Some("-all"));
        assert_eq!(json["envVars"]["DXVK_HUD"].as_str(), Some("fps"));

        let decoded: WineSettingsDto = from_json(&json).unwrap();
        assert_eq!(decoded, dto);
        let back = WineSettings::from(decoded);
        assert_eq!(back.env_vars, expected_env);
        assert_eq!(WineSettingsDto::from(back), dto);

        let empty_dto = WineSettingsDto::from(WineSettings::default());
        let empty_json = to_json(&empty_dto).unwrap();
        let empty_decoded: WineSettingsDto = from_json(&empty_json).unwrap();
        assert_eq!(empty_decoded, empty_dto);
        let empty_back = WineSettings::from(empty_decoded);
        assert!(empty_back.env_vars.is_empty());
    }

    #[test]
    fn test_wine_version_dto_roundtrip() {
        let populated = WineVersion {
            name: "GE-Proton9".to_string(),
            binary_path: "/opt/proton/proton".to_string(),
            lib_path: Some("/opt/proton/lib".to_string()),
            wine_type: WineType::ProtonGE,
            version: Some("9.20".to_string()),
            source: Some(WineSource::Steam),
        };
        let dto = WineVersionDto::from(populated);
        let json = to_json(&dto).unwrap();

        assert_eq!(json["binaryPath"].as_str(), Some("/opt/proton/proton"));
        assert_eq!(json["libPath"].as_str(), Some("/opt/proton/lib"));
        assert_eq!(json["wineType"].as_str(), Some("protonGE"));
        assert_eq!(json["source"].as_str(), Some("steam"));

        let decoded: WineVersionDto = from_json(&json).unwrap();
        assert_eq!(decoded, dto);
        let back = WineVersion::from(decoded);
        assert_eq!(WineVersionDto::from(back), dto);

        let minimal = WineVersion {
            name: "System Wine".to_string(),
            binary_path: "/usr/bin/wine".to_string(),
            lib_path: None,
            wine_type: WineType::Wine,
            version: None,
            source: None,
        };
        let min_dto = WineVersionDto::from(minimal);
        let min_json = to_json(&min_dto).unwrap();
        assert!(min_json["libPath"].is_null());
        assert!(min_json["version"].is_null());
        assert!(min_json["source"].is_null());
        let min_decoded: WineVersionDto = from_json(&min_json).unwrap();
        assert_eq!(min_decoded, min_dto);
        assert_eq!(
            WineVersionDto::from(WineVersion::from(min_decoded)),
            min_dto
        );
    }

    #[test]
    fn test_custom_presence_dto_roundtrip() {
        let core = sample_custom_presence();
        let dto = CustomPresenceDto::from(core.clone());
        let json = to_json(&dto).unwrap();

        assert_eq!(json["clientId"].as_str(), Some("1234567890"));
        assert_eq!(json["activityType"].as_str(), Some("listening"));
        assert_eq!(json["detailsUrl"].as_str(), Some("https://vndb.org/v1"));
        assert_eq!(json["stateUrl"].as_str(), Some("https://vndb.org/u1"));
        assert_eq!(json["partySize"].as_u64(), Some(1));
        assert_eq!(json["partyMax"].as_u64(), Some(4));
        assert_eq!(json["timestampMode"].as_str(), Some("custom"));
        assert_eq!(json["customStart"].as_i64(), Some(1_700_000_000));
        assert_eq!(json["customEnd"].as_i64(), Some(1_700_003_600));
        assert_eq!(json["button1Text"].as_str(), Some("VNDB"));
        assert_eq!(
            json["button2Url"].as_str(),
            Some("https://github.com/betadyne/Poketto")
        );

        let decoded: CustomPresenceDto = from_json(&json).unwrap();
        assert_eq!(decoded, dto);
        assert_eq!(CustomPresence::from(decoded), core);

        let default_core = CustomPresence::default();
        let default_dto = CustomPresenceDto::from(default_core.clone());
        let default_json = to_json(&default_dto).unwrap();
        let default_decoded: CustomPresenceDto = from_json(&default_json).unwrap();
        assert_eq!(default_decoded, default_dto);
        assert_eq!(CustomPresence::from(default_decoded), default_core);
    }

    #[test]
    fn test_game_metadata_dto_roundtrip() {
        let full = GameMetadata {
            id: "g-1".to_string(),
            title: "Sample VN".to_string(),
            path: "/games/sample/game.exe".to_string(),
            vndb_id: Some("v17".to_string()),
            steam_app_id: Some("420".to_string()),
            discord_status: Some("Reading route A".to_string()),
            cover_url: Some("https://example.com/cover.jpg".to_string()),
            play_time: 185,
            is_finished: true,
            last_played: Some("2026-12-19T12:00:00Z".to_string()),
            is_hidden: true,
            show_spoilers: true,
            game_type: Some(GameType::WindowsExe),
            wine_settings: Some(sample_wine_settings()),
            custom_presence: Some(sample_custom_presence()),
        };
        let dto = GameMetadataDto::from(full);
        let json = to_json(&dto).unwrap();

        assert_eq!(json["vndbId"].as_str(), Some("v17"));
        assert_eq!(json["steamAppId"].as_str(), Some("420"));
        assert_eq!(json["discordStatus"].as_str(), Some("Reading route A"));
        assert_eq!(
            json["coverUrl"].as_str(),
            Some("https://example.com/cover.jpg")
        );
        assert_eq!(json["playTime"].as_u64(), Some(185));
        assert_eq!(json["isFinished"].as_bool(), Some(true));
        assert_eq!(json["lastPlayed"].as_str(), Some("2026-12-19T12:00:00Z"));
        assert_eq!(json["isHidden"].as_bool(), Some(true));
        assert_eq!(json["showSpoilers"].as_bool(), Some(true));
        assert_eq!(json["gameType"].as_str(), Some("windowsExe"));
        assert!(json["wineSettings"].is_object());
        assert!(json["customPresence"].is_object());

        let decoded: GameMetadataDto = from_json(&json).unwrap();
        assert_eq!(decoded, dto);
        let back = GameMetadata::from(decoded);
        assert_eq!(GameMetadataDto::from(back), dto);

        let minimal = GameMetadata {
            id: "g-2".to_string(),
            title: "Minimal VN".to_string(),
            path: "/games/minimal".to_string(),
            vndb_id: None,
            steam_app_id: None,
            discord_status: None,
            cover_url: None,
            play_time: 0,
            is_finished: false,
            last_played: None,
            is_hidden: false,
            show_spoilers: false,
            game_type: None,
            wine_settings: None,
            custom_presence: None,
        };
        let min_dto = GameMetadataDto::from(minimal);
        let min_json = to_json(&min_dto).unwrap();
        let min_decoded: GameMetadataDto = from_json(&min_json).unwrap();
        assert_eq!(min_decoded, min_dto);
        assert_eq!(
            GameMetadataDto::from(GameMetadata::from(min_decoded)),
            min_dto
        );
    }

    #[test]
    fn test_app_settings_dto_roundtrip() {
        let core = AppSettings {
            vndb_token: Some("tok-abc".to_string()),
            vndb_user_id: Some("u123".to_string()),
            blur_nsfw: true,
            discord_rpc_enabled: true,
            discord_btn_vndb_game: true,
            discord_btn_vndb_profile: false,
            discord_btn_github: true,
            default_wine_prefix: Some("/games/default".to_string()),
            default_wine_binary: Some("/usr/bin/wine".to_string()),
            use_steam_runtime: true,
        };
        let dto = AppSettingsDto::from(core);
        let json = to_json(&dto).unwrap();

        assert_eq!(json["vndbToken"].as_str(), Some("tok-abc"));
        assert_eq!(json["vndbUserId"].as_str(), Some("u123"));
        assert_eq!(json["blurNsfw"].as_bool(), Some(true));
        assert_eq!(json["discordRpcEnabled"].as_bool(), Some(true));
        assert_eq!(json["discordBtnVndbGame"].as_bool(), Some(true));
        assert_eq!(json["discordBtnVndbProfile"].as_bool(), Some(false));
        assert_eq!(json["discordBtnGithub"].as_bool(), Some(true));
        assert_eq!(json["defaultWinePrefix"].as_str(), Some("/games/default"));
        assert_eq!(json["defaultWineBinary"].as_str(), Some("/usr/bin/wine"));
        assert_eq!(json["useSteamRuntime"].as_bool(), Some(true));

        let decoded: AppSettingsDto = from_json(&json).unwrap();
        assert_eq!(decoded, dto);
        assert_eq!(AppSettingsDto::from(AppSettings::from(decoded)), dto);

        let default_dto = AppSettingsDto::from(AppSettings::default());
        let default_json = to_json(&default_dto).unwrap();
        let default_decoded: AppSettingsDto = from_json(&default_json).unwrap();
        assert_eq!(default_decoded, default_dto);
        assert_eq!(
            AppSettingsDto::from(AppSettings::from(default_decoded)),
            default_dto
        );
    }

    #[test]
    fn test_vndb_search_and_detail_dtos_roundtrip() {
        let image = VndbImage {
            url: "https://t.vndb.org/cv/1.jpg".to_string(),
            sexual: 0.5,
            violence: 1.25,
        };
        let search = VndbSearchResult {
            id: "v1".to_string(),
            title: "Search Title".to_string(),
            image: Some(image.clone()),
            released: Some("2020-01-01".to_string()),
            rating: Some(85.4),
        };
        let search_dto = VndbSearchResultDto::from(search);
        let search_json = to_json(&search_dto).unwrap();
        assert_eq!(
            search_json["image"]["url"].as_str(),
            Some("https://t.vndb.org/cv/1.jpg")
        );
        assert_eq!(search_json["image"]["sexual"].as_f64(), Some(0.5));
        assert_eq!(search_json["image"]["violence"].as_f64(), Some(1.25));
        let search_decoded: VndbSearchResultDto = from_json(&search_json).unwrap();
        assert_eq!(search_decoded, search_dto);
        assert_eq!(
            VndbSearchResultDto::from(VndbSearchResult::from(search_decoded)),
            search_dto
        );

        let detail = VndbVnDetail {
            id: "v1".to_string(),
            title: "Detail Title".to_string(),
            image: Some(image),
            released: Some("2020-01-01".to_string()),
            rating: Some(90.0),
            description: Some("Summary".to_string()),
            length: Some(4),
            length_minutes: Some(2400),
            tags: Some(vec![VndbTag {
                id: "g1".to_string(),
                name: "Mystery".to_string(),
                rating: 2.8,
                spoiler: 1,
            }]),
            developers: Some(vec![VndbProducer {
                id: "p1".to_string(),
                name: "Studio A".to_string(),
            }]),
        };
        let detail_dto = VndbVnDetailDto::from(detail);
        let detail_json = to_json(&detail_dto).unwrap();
        assert_eq!(detail_json["lengthMinutes"].as_i64(), Some(2400));
        assert_eq!(detail_json["tags"][0]["name"].as_str(), Some("Mystery"));
        assert_eq!(
            detail_json["developers"][0]["name"].as_str(),
            Some("Studio A")
        );
        let detail_decoded: VndbVnDetailDto = from_json(&detail_json).unwrap();
        assert_eq!(detail_decoded, detail_dto);
        assert_eq!(
            VndbVnDetailDto::from(VndbVnDetail::from(detail_decoded)),
            detail_dto
        );

        let bare_detail = VndbVnDetail {
            id: "v2".to_string(),
            title: "Bare".to_string(),
            image: None,
            released: None,
            rating: None,
            description: None,
            length: None,
            length_minutes: None,
            tags: None,
            developers: None,
        };
        let bare_dto = VndbVnDetailDto::from(bare_detail);
        let bare_json = to_json(&bare_dto).unwrap();
        let bare_decoded: VndbVnDetailDto = from_json(&bare_json).unwrap();
        assert_eq!(bare_decoded, bare_dto);
        assert_eq!(
            VndbVnDetailDto::from(VndbVnDetail::from(bare_decoded)),
            bare_dto
        );
    }

    #[test]
    fn test_vndb_character_dto_preserves_nullable_sex_positions() {
        let character = VndbCharacter {
            id: "c6185".to_string(),
            name: "Hidaka".to_string(),
            original: Some("日高".to_string()),
            aliases: Some(vec!["Hida".to_string()]),
            image: Some(VndbImage {
                url: "https://t.vndb.org/ch/1.jpg".to_string(),
                sexual: 0.0,
                violence: 0.0,
            }),
            description: Some("Character bio".to_string()),
            blood_type: Some("A".to_string()),
            height: Some(165),
            weight: Some(52),
            bust: Some(82),
            waist: Some(58),
            hips: Some(84),
            cup: Some("C".to_string()),
            age: Some(17),
            birthday: Some(vec![4, 15]),
            sex: Some(vec![None, Some("f".to_string())]),
            vns: Some(vec![VndbCharacterVn {
                id: "v1".to_string(),
                role: "main".to_string(),
                spoiler: 0,
            }]),
            traits: Some(vec![VndbTrait {
                id: "i1".to_string(),
                name: "Cheerful".to_string(),
                group_id: Some("g10".to_string()),
                group_name: Some("Personality".to_string()),
                spoiler: 1,
            }]),
        };

        let dto = VndbCharacterDto::from(character);
        let json = to_json(&dto).unwrap();
        assert_eq!(json["bloodType"].as_str(), Some("A"));
        assert_eq!(json["traits"][0]["groupId"].as_str(), Some("g10"));
        assert_eq!(json["traits"][0]["groupName"].as_str(), Some("Personality"));
        let sex_arr = json["sex"].as_array().unwrap();
        assert_eq!(sex_arr.len(), 2);
        assert!(sex_arr[0].is_null());
        assert_eq!(sex_arr[1].as_str(), Some("f"));

        let decoded: VndbCharacterDto = from_json(&json).unwrap();
        assert_eq!(decoded, dto);
        let back = VndbCharacter::from(decoded);
        assert_eq!(back.sex, Some(vec![None, Some("f".to_string())]));
        assert_eq!(VndbCharacterDto::from(back), dto);

        let second = VndbCharacter {
            id: "c2".to_string(),
            name: "Second".to_string(),
            original: None,
            aliases: None,
            image: None,
            description: None,
            blood_type: None,
            height: None,
            weight: None,
            bust: None,
            waist: None,
            hips: None,
            cup: None,
            age: None,
            birthday: None,
            sex: Some(vec![Some("m".to_string()), None]),
            vns: None,
            traits: None,
        };
        let second_dto = VndbCharacterDto::from(second);
        let second_json = to_json(&second_dto).unwrap();
        let second_sex = second_json["sex"].as_array().unwrap();
        assert_eq!(second_sex[0].as_str(), Some("m"));
        assert!(second_sex[1].is_null());
        let second_back = VndbCharacter::from(from_json::<VndbCharacterDto>(&second_json).unwrap());
        assert_eq!(second_back.sex, Some(vec![Some("m".to_string()), None]));

        let none_sex = VndbCharacter {
            id: "c3".to_string(),
            name: "Unknown".to_string(),
            original: None,
            aliases: None,
            image: None,
            description: None,
            blood_type: None,
            height: None,
            weight: None,
            bust: None,
            waist: None,
            hips: None,
            cup: None,
            age: None,
            birthday: None,
            sex: None,
            vns: None,
            traits: None,
        };
        let none_dto = VndbCharacterDto::from(none_sex);
        let none_json = to_json(&none_dto).unwrap();
        assert!(none_json["sex"].is_null());
        let none_back = VndbCharacter::from(from_json::<VndbCharacterDto>(&none_json).unwrap());
        assert_eq!(none_back.sex, None);
    }

    #[test]
    fn test_vndb_user_list_and_auth_dtos_roundtrip() {
        let item = VndbUserListItem {
            id: "v1".to_string(),
            vote: Some(85),
            labels: Some(vec![VndbLabel {
                id: 1,
                label: "Playing".to_string(),
            }]),
            started: Some("2026-01-01".to_string()),
            finished: None,
        };
        let item_dto = VndbUserListItemDto::from(item);
        let item_json = to_json(&item_dto).unwrap();
        assert_eq!(item_json["vote"].as_i64(), Some(85));
        assert_eq!(item_json["labels"][0]["label"].as_str(), Some("Playing"));
        assert!(item_json["finished"].is_null());
        let item_decoded: VndbUserListItemDto = from_json(&item_json).unwrap();
        assert_eq!(item_decoded, item_dto);
        assert_eq!(
            VndbUserListItemDto::from(VndbUserListItem::from(item_decoded)),
            item_dto
        );

        let auth = VndbAuthInfo {
            id: "u42".to_string(),
            username: "reader".to_string(),
        };
        let auth_dto = VndbAuthInfoDto::from(auth);
        let auth_json = to_json(&auth_dto).unwrap();
        assert_eq!(auth_json["id"].as_str(), Some("u42"));
        assert_eq!(auth_json["username"].as_str(), Some("reader"));
        let auth_decoded: VndbAuthInfoDto = from_json(&auth_json).unwrap();
        assert_eq!(auth_decoded, auth_dto);
        assert_eq!(
            VndbAuthInfoDto::from(VndbAuthInfo::from(auth_decoded)),
            auth_dto
        );
    }

    #[test]
    fn test_event_payload_dtos_roundtrip() {
        let exited = GameExitedPayload {
            game_id: "g1".to_string(),
            play_minutes: 42,
        };
        let exited_dto = GameExitedDto::from(exited.clone());
        let exited_json = to_json(&exited_dto).unwrap();
        assert_eq!(exited_json["gameId"].as_str(), Some("g1"));
        assert_eq!(exited_json["playMinutes"].as_u64(), Some(42));
        let exited_decoded: GameExitedDto = from_json(&exited_json).unwrap();
        assert_eq!(exited_decoded, exited_dto);
        assert_eq!(GameExitedPayload::from(exited_decoded), exited);

        let updated = PlaytimeUpdatedPayload {
            game_id: "g1".to_string(),
            duration_seconds: 180,
        };
        let updated_dto = PlaytimeUpdatedDto::from(updated.clone());
        let updated_json = to_json(&updated_dto).unwrap();
        assert_eq!(updated_json["gameId"].as_str(), Some("g1"));
        assert_eq!(updated_json["durationSeconds"].as_u64(), Some(180));
        let updated_decoded: PlaytimeUpdatedDto = from_json(&updated_json).unwrap();
        assert_eq!(updated_decoded, updated_dto);
        assert_eq!(PlaytimeUpdatedPayload::from(updated_decoded), updated);
    }
}
