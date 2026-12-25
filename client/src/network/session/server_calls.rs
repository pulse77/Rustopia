// SPDX-License-Identifier: MIT
//! 5.63 server messages without a dedicated handler elsewhere in the session:
//! the packet-1 function registry, packet types 5/9/10/12, game packets 19, 27-33
//! and 35-42, the `play_music`/`add_notification` text actions and acceptance
//! slots 5 (settings) and 6 (player-tribute hash).
//! Provenance and the per-name table: docs/research/5.43-audit/networking.md
//! ("5.63 server function registry"). Addresses are in the 5.63 runtime dump
//! (image base 0x140000000).
use super::*;
use std::collections::BTreeMap;

/// Which native object owns the registration (and so which object state a call changes).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Scope {
    /// NetAvatar::SetupAvatar 0x1405231d0: dispatched to the avatar with the packet net ID.
    Avatar,
    /// GameLogicComponent::OnAdd 0x140553860 or a controller (0x140b36ba0 registrations).
    Global,
}

/// How this client treats a registered name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Handling {
    /// Implemented by the existing session/social/trade/modern handlers.
    Existing,
    /// The 5.63 handler is a bare `ret`: nothing happens.
    Empty,
    /// Component lifecycle entry (OnRender/OnUpdate), not a server message.
    Internal,
    /// Implemented in this module (see `server_effect`).
    Effect,
    /// Feature absent here: arguments are kept as the native object's last state
    /// (bounded) and the call is logged by name and argument types.
    Stored,
}

pub(super) struct ServerCall {
    pub name: &'static str,
    /// Registering object (Android-derived names are hypotheses).
    pub owner: &'static str,
    pub scope: Scope,
    /// 5.63 handler address.
    pub handler: u64,
    pub handling: Handling,
}

const fn c(
    name: &'static str,
    owner: &'static str,
    scope: Scope,
    handler: u64,
    handling: Handling,
) -> ServerCall {
    ServerCall { name, owner, scope, handler, handling }
}

use Handling::*;
use Scope::*;

/// Every packet-1 name registered by 5.63: NetAvatar::SetupAvatar (0x1405231d0),
/// GameLogicComponent::OnAdd (0x140553860), OnlineGameController::OnActivate
/// (0x140b06a70) and the controllers registered through 0x140b36ba0. A name owned by
/// several objects has one row per owner; the first row decides the handling.
/// Recovered with the registration extractor in
/// docs/evidence/5.43-audit-5.63-check/networking/server-function-registry.md.
pub(super) const CALLS: &[ServerCall] = &[
    c("OnSetPos", "NetAvatar", Avatar, 0x140511eb0, Existing),
    c("OnSetFreezeState", "NetAvatar", Avatar, 0x140511d90, Existing),
    c("OnPlayPositioned", "NetAvatar", Avatar, 0x14050f8c0, Existing),
    c("OnKilled", "NetAvatar", Avatar, 0x14050ee60, Existing),
    c("OnSetClothing", "NetAvatar", Avatar, 0x140511090, Existing),
    c("OnSetRoleSkinsAndIcons", "NetAvatar", Avatar, 0x1405122a0, Existing),
    c("OnNameChanged", "NetAvatar", Avatar, 0x14050f440, Existing),
    c("OnChangeSkin", "NetAvatar", Avatar, 0x14050d120, Existing),
    c("OnChangeDeathAnim", "NetAvatar", Avatar, 0x14050cbb0, Stored),
    c("OnChangeRespawnAnim", "NetAvatar", Avatar, 0x14050cdb0, Stored),
    c("UpdateOwnedDeathAnim", "NetAvatar", Avatar, 0x140527260, Stored),
    c("UpdateOwnedRespawnAnim", "NetAvatar", Avatar, 0x140527450, Stored),
    c("OnEquipNewItem", "NetAvatar", Avatar, 0x14050d8e0, Existing),
    c("OnChangePlasmaGlobeHeartStyle", "NetAvatar", Avatar, 0x14050cce0, Stored),
    c("OnRequestPlasmaGlobeHeartLocalHour", "NetAvatar", Avatar, 0x140510f20, Stored),
    c("OnChangeAirBalloonStyle", "NetAvatar", Avatar, 0x14050cb60, Stored),
    c("OnChangePureBeingMode", "NetAvatar", Avatar, 0x14050cd60, Stored),
    c("OnChangeRoleSkin", "NetAvatar", Avatar, 0x14050cff0, Stored),
    c("OnChangeRoleIcon", "NetAvatar", Avatar, 0x14050cef0, Stored),
    c("OnAction", "NetAvatar", Avatar, 0x14050bbe0, Existing),
    c("OnInvis", "NetAvatar", Avatar, 0x14050e180, Existing),
    c("OnDataConfig", "NetAvatar", Avatar, 0x14050d630, Existing),
    c("OnCountryState", "NetAvatar", Avatar, 0x14050d390, Existing),
    c("OnSuperSupportState", "NetAvatar", Avatar, 0x140512810, Stored),
    c("OnWepSfx", "NetAvatar", Avatar, 0x1405169e0, Stored),
    c("OnRaceStart", "NetAvatar", Avatar, 0x140510e20, Stored),
    c("OnRaceEnd", "NetAvatar", Avatar, 0x140510e10, Stored),
    c("OnCountdownStart", "NetAvatar", Avatar, 0x14050d330, Stored),
    c("OnCountdownEnd", "NetAvatar", Avatar, 0x14050d310, Stored),
    c("SetRespawnPos", "NetAvatar", Avatar, 0x1405225e0, Existing),
    c("OnChallengeFlags", "NetAvatar", Avatar, 0x14050cae0, Stored),
    c("OnSetFriendOfWorldOwner", "NetAvatar", Avatar, 0x140511e00, Existing),
    c("OnFactionDataChanged", "NetAvatar", Avatar, 0x14050d920, Existing),
    c("OnGuildDataChanged", "NetAvatar", Avatar, 0x14050e040, Existing),
    c("OnMadHatterUpdate", "NetAvatar", Avatar, 0x14050f230, Stored),
    c("OnTeaSoakedUpdate", "NetAvatar", Avatar, 0x140512860, Stored),
    c("OnBalloonBunnyUpdate", "NetAvatar", Avatar, 0x14050c750, Stored),
    c("OnDisguiseChanged", "NetAvatar", Avatar, 0x14050d860, Stored),
    c("OnAvatarBePaintBalled", "NetAvatar", Avatar, 0x14050c4c0, Stored),
    c("OnTileBePaintballed", "NetAvatar", Avatar, 0x140512870, Stored),
    c("OnPaintTile", "NetAvatar", Avatar, 0x14050f680, Stored),
    c("OnBillboardChange", "NetAvatar", Avatar, 0x14050c810, Existing),
    c("OnTransmutateLinkDataModified", "NetAvatar", Avatar, 0x1405140b0, Existing),
    c("OnFlagMay2019", "NetAvatar", Avatar, 0x14050dcc0, Stored),
    c("OnSetSpikeCheck", "NetAvatar", Avatar, 0x1405124b0, Stored),
    c("BombDetonated", "NetAvatar", Avatar, 0x1405047d0, Stored),
    c("OnPianoWingsUpdate", "NetAvatar", Avatar, 0x14050f7c0, Stored),
    c("OnDaylightDragon", "NetAvatar", Avatar, 0x14050d6a0, Stored),
    c("OnRiftCape", "NetAvatar", Avatar, 0x140511060, Stored),
    c("OnRiftWings", "NetAvatar", Avatar, 0x140511070, Stored),
    c("OnInfinityCrown", "NetAvatar", Avatar, 0x14050e160, Stored),
    c("OnInfinityAura", "NetAvatar", Avatar, 0x14050e150, Stored),
    c("OnInfinityWeapon", "NetAvatar", Avatar, 0x14050e170, Stored),
    c("OnBannerBandolier", "NetAvatar", Avatar, 0x14050c7a0, Stored),
    c("OnEqAura", "NetAvatar", Avatar, 0x14050d8d0, Stored),
    c("OnMusicalMaestro", "NetAvatar", Avatar, 0x14050f290, Stored),
    c("OnMinokawaWings", "NetAvatar", Avatar, 0x14050f280, Stored),
    c("OnScarfOfSeasons", "NetAvatar", Avatar, 0x140511080, Stored),
    c("OnCernuousMask", "NetAvatar", Avatar, 0x14050cad0, Stored),
    c("OnHitVFX", "NetAvatar", Avatar, 0x14050e110, Stored),
    c("OnPineapplePizzaPaddleUpdate", "NetAvatar", Avatar, 0x14050f860, Stored),
    c("OnAddRemoveItemTag", "NetAvatar", Avatar, 0x14050c290, Stored),
    c("OnItemVariablesHasChanged", "NetAvatar", Avatar, 0x14050e1c0, Stored),
    c("OnSetItemTransform", "NetAvatar", Avatar, 0x140511e50, Existing),
    c("OnClearItemTransforms", "NetAvatar", Avatar, 0x14050d280, Existing),
    c("OnFashionShowUpdate", "NetAvatar", Avatar, 0x14050dc00, Stored),
    c("OnRender", "GameLogicComponent", Global, 0x14055c740, Internal),
    c("OnUpdate", "GameLogicComponent", Global, 0x140562680, Internal),
    c("OnReconnect", "GameLogicComponent", Global, 0x14055c4e0, Effect),
    c("OnSpawn", "GameLogicComponent", Global, 0x14055f5c0, Existing),
    c("OnLogout", "GameLogicComponent", Global, 0x14055acf0, Effect),
    c("OnRemove", "GameLogicComponent", Global, 0x14055c630, Existing),
    c("OnConsoleMessage", "GameLogicComponent", Global, 0x140559290, Existing),
    c("OnSDBroadcast", "GameLogicComponent", Global, 0x14055c8e0, Effect),
    c("OnTalkBubble", "GameLogicComponent", Global, 0x140560f20, Existing),
    c("OnTextOverlay", "GameLogicComponent", Global, 0x140561f50, Existing),
    c("OnPersistentNPCMessage", "GameLogicComponent", Global, 0x14055be10, Stored),
    c("OnPersistentNPCMessageInputDependent", "GameLogicComponent", Global, 0x14055bf20, Stored),
    c("OnClearNPCMessage", "GameLogicComponent", Global, 0x140559160, Stored),
    c("OnFTUECameraLock", "GameLogicComponent", Global, 0x140559f80, Existing),
    c("OnTutorialArrow", "GameLogicComponent", Global, 0x140562300, Stored),
    c("OnClearTutorialArrow", "GameLogicComponent", Global, 0x140559170, Stored),
    c("OnClearAllTutorialArrows", "GameLogicComponent", Global, 0x140559150, Stored),
    c("OnDailyRewardRequest", "GameLogicComponent", Global, 0x140559930, Effect),
    c("OnWinterRallyRequest", "GameLogicComponent", Global, 0x140563810, Stored),
    c("OnCardBattleDialogRequest", "GameLogicComponent", Global, 0x140558e30, Existing),
    c("OnDailyChallengeRequest", "GameLogicComponent", Global, 0x140559450, Stored),
    c("OnResetInventoryPosRequest", "GameLogicComponent", Global, 0x14055c8a0, Stored),
    c("OnActivateMenusRequest", "GameLogicComponent", Global, 0x1405532f0, Empty),
    c("OnHideMenusRequest", "GameLogicComponent", Global, 0x14055a890, Effect),
    c("OnAutoSetChatToWorldRequest", "GameLogicComponent", Global, 0x140558c40, Stored),
    c("OnFTUEWorldSwitchSetActive", "GameLogicComponent", Global, 0x14055a130, Stored),
    c("OnWorldMenuFTUEMessageRequest", "GameLogicComponent", Global, 0x140563940, Stored),
    c("FTUESetBeginingState", "GameLogicComponent", Global, 0x14054d3e0, Stored),
    c("FTUESetLastState", "GameLogicComponent", Global, 0x14054d4c0, Stored),
    c("FTUESetInventoryUIHeightPercent", "GameLogicComponent", Global, 0x14054d420, Existing),
    c("CloseWorldMenuFTUEMessage", "GameLogicComponent", Global, 0x14054c280, Empty),
    c("ShowStartFTUEPopup", "GameLogicComponent", Global, 0x14056cba0, Existing),
    c("OnStoreRequest", "GameLogicComponent", Global, 0x140560580, Existing),
    c("OnSurveyRequest", "GameLogicComponent", Global, 0x140560dd0, Stored),
    c("OnStorePurchaseResult", "GameLogicComponent", Global, 0x1405604d0, Existing),
    c("OnZoomCamera", "GameLogicComponent", Global, 0x140563980, Existing),
    c("OnPinchMod", "GameLogicComponent", Global, 0x14055c210, Stored),
    c("OnHelpRequest", "GameLogicComponent", Global, 0x14055a4b0, Existing),
    c("OnCommunityHubRequest", "GameLogicComponent", Global, 0x1405591a0, Existing),
    c("OnUbiclubRequest", "GameLogicComponent", Global, 0x140562570, Stored),
    c("OnFailedToEnterWorld", "GameLogicComponent", Global, 0x14055a170, Existing),
    c("SetHasGrowID", "GameLogicComponent", Global, 0x14056bee0, Existing),
    c("SetHasAccountSecured", "GameLogicComponent", Global, 0x14056bea0, Existing),
    c("GrowIDChanged", "GameLogicComponent", Global, 0x14054e470, Existing),
    c("SetShowChatOnlyFromFriends", "GameLogicComponent", Global, 0x14056c800, Stored),
    c("OnSetBux", "GameLogicComponent", Global, 0x14055eaa0, Existing),
    c("OnSetDungeonToken", "GameLogicComponent", Global, 0x14055f0b0, Stored),
    c("OnSetVouchers", "GameLogicComponent", Global, 0x14055f480, Stored),
    c("OnParticleEffect", "GameLogicComponent", Global, 0x14055b8e0, Existing),
    c("OnParticleEffectV2", "GameLogicComponent", Global, 0x14055ba10, Stored),
    c("OnItemEffect", "GameLogicComponent", Global, 0x14055a930, Stored),
    c("OnAddNotification", "GameLogicComponent", Global, 0x140558ba0, Existing),
    c("OnStartTrade", "GameLogicComponent", Global, 0x140560420, Existing),
    c("OnForceTradeEnd", "GameLogicComponent", Global, 0x14055a2d0, Existing),
    c("OnTradeStatus", "GameLogicComponent", Global, 0x1405620b0, Existing),
    c("OnPartyUIUpdate", "GameLogicComponent", Global, 0x14055bb50, Stored),
    c("OnDisableRemoveIAPScreen", "GameLogicComponent", Global, 0x140559a80, Stored),
    c("OnToggleBetaMode", "GameLogicComponent", Global, 0x140561fd0, Stored),
    c("OnSetBetaMode", "GameLogicComponent", Global, 0x14055e870, Stored),
    c("OnSetBetaSilent", "GameLogicComponent", Global, 0x14055e9a0, Stored),
    c("OnSendIAPConfirmation", "GameLogicComponent", Global, 0x14055e790, Stored),
    c("OnSetBaseWeather", "GameLogicComponent", Global, 0x14055e7d0, Existing),
    c("OnSetCurrentWeather", "GameLogicComponent", Global, 0x14055ee10, Existing),
    c("OnRestorePurchases", "GameLogicComponent", Global, 0x14055c8b0, Stored),
    c("OnPlanterActivated", "GameLogicComponent", Global, 0x14055c360, Stored),
    c("OnMagicCompassTrackingItemIDChanged", "GameLogicComponent", Global, 0x14055b410, Stored),
    c("OnEmoticonDataChanged", "GameLogicComponent", Global, 0x140559e90, Existing),
    c("OnPaw2018SkinColor1Changed", "GameLogicComponent", Global, 0x14055bd90, Stored),
    c("OnPaw2018SkinColor2Changed", "GameLogicComponent", Global, 0x14055bdd0, Stored),
    c("OnSetRoleSkinsAndTitles", "GameLogicComponent", Global, 0x14055f2d0, Stored),
    c("OnAchievementCompleted", "GameLogicComponent", Global, 0x1405532b0, Empty),
    c("OnAchievementProgress", "GameLogicComponent", Global, 0x1405532e0, Empty),
    c("onShowCaptcha", "GameLogicComponent", Global, 0x140573090, Existing),
    c("OnCaptchaFailed", "GameLogicComponent", Global, 0x140558e20, Empty),
    c("OnClashEventIsActiveChanged", "GameLogicComponent", Global, 0x140559110, Stored),
    c("OnUbiClubRewardGiven", "GameLogicComponent", Global, 0x140562560, Empty),
    c("InviteEnterFailed", "GameLogicComponent", Global, 0x140552240, Empty),
    c("OnWrongDetails", "GameLogicComponent", Global, 0x140563970, Empty),
    c("OnFriendOnlineID", "GameLogicComponent", Global, 0x14055a2f0, Empty),
    c("OnThrowToStartMenu", "GameLogicComponent", Global, 0x140561fc0, Empty),
    c("OnAchievementListLogon", "GameLogicComponent", Global, 0x1405532d0, Empty),
    c("OnOpenTapjoyTV", "GameLogicComponent", Global, 0x14055b860, Stored),
    c("OnUpdatePVENPC", "GameLogicComponent", Global, 0x1405632b0, Stored),
    c("OnCorrectNPCPos", "GameLogicComponent", Global, 0x140559410, Empty),
    c("OnActivatePVENPCManager", "GameLogicComponent", Global, 0x140553800, Stored),
    c("NPC_target_update", "GameLogicComponent", Global, 0x140563310, Empty),
    c("OnDeactivatePVENPCManager", "GameLogicComponent", Global, 0x140559a60, Stored),
    c("OnTodaysDate", "GameLogicComponent", Global, 0x14055c3f0, Stored),
    c("OnReceivedZodiacMode", "GameLogicComponent", Global, 0x14055c490, Stored),
    c("OnSetMissionTimer", "GameLogicComponent", Global, 0x14055f190, Stored),
    c("OnShowDialogMessage", "GameLogicComponent", Global, 0x14055f560, Stored),
    c("OnHideDialogMessage", "GameLogicComponent", Global, 0x14055a7c0, Stored),
    c("OnStorylineStatsUpdate", "GameLogicComponent", Global, 0x140560c90, Stored),
    c("OnEndMission", "GameLogicComponent", Global, 0x14055b460, Stored),
    c("HideTimer", "GameLogicComponent", Global, 0x14055a8d0, Stored),
    c("HideWOTDCoin", "GameLogicComponent", Global, 0x14055a910, Stored),
    c("ShowWOTDCoin", "GameLogicComponent", Global, 0x14055f5b0, Stored),
    c("OnDisabledParticleList", "GameLogicComponent", Global, 0x140559a90, Stored),
    c("OnUpdateRespawnTimeout", "GameLogicComponent", Global, 0x140563320, Stored),
    c("OnUpdateThanksGivingBossUI", "GameLogicComponent", Global, 0x140563360, Stored),
    c("CrashTheGameClient", "GameLogicComponent", Global, 0x140559420, Effect),
    c("OnPlayerLeveledUp", "GameLogicComponent", Global, 0x14055c3e0, Existing),
    c("OnSendFavItemsList", "GameLogicComponent", Global, 0x14055a390, Existing),
    c("OnFavItemUpdated", "GameLogicComponent", Global, 0x14055a240, Existing),
    c("OnRequestNativeAppReview", "GameLogicComponent", Global, 0x14055c880, Stored),
    c("OnTriggerCrashlyticsNFE", "GameLogicComponent", Global, 0x140562180, Effect),
    c("OnSendToServer", "ConnectionScreenController", Global, 0x140ae6680, Existing),
    c("OnReconnect", "ConnectionScreenController", Global, 0x140ae6b70, Effect),
    c("OnRequestHoustonPricing", "OnlineGameController", Global, 0x140b0d440, Stored),
    c("OnRequestWorldSelectMenu", "OnlineGameController", Global, 0x140b0d310, Existing),
    c("OnReconnect", "OnlineGameController", Global, 0x140b0d8a0, Effect),
    c("OnLogout", "OnlineGameController", Global, 0x140b0d9d0, Effect),
    c("OnSendToServer", "OnlineGameController", Global, 0x140b0d1e0, Existing),
    c("OnSuperMainStartAcceptLogonHrdxs47254722215a", "OnlineGameController", Global, 0x140b0daf0, Existing),
    c("OnRedirectServer", "OnlineGameController", Global, 0x140b0e060, Effect),
    c("OnToggleBetaMode", "OnlineGameController", Global, 0x140b0d1f0, Stored),
    c("OnSetBetaMode", "OnlineGameController", Global, 0x140b0db00, Stored),
    c("OnSetBux", "OnlineGameController", Global, 0x140b0da70, Existing),
    c("OnSetNpcXMLIndexes", "OnlineGameController", Global, 0x140b0d6a0, Stored),
    c("OnSetDungeonXMLIndexes", "OnlineGameController", Global, 0x140b0d850, Stored),
    c("OnSetDungeonWorldInfo", "OnlineGameController", Global, 0x140b0d6c0, Stored),
    c("HidePearlCurrency", "OnlineGameController", Global, 0x140b0dad0, Stored),
    c("ShowPearlCurrency", "OnlineGameController", Global, 0x140b0d490, Stored),
    c("OnSetPearl", "OnlineGameController", Global, 0x140b0d2c0, Stored),
    c("OnSendSeedDiaryData", "OnlineGameController", Global, 0x140b0dd40, Stored),
    c("OnOverrideGDPRFromServer", "OnlineGameController", Global, 0x140b0d560, Stored),
    c("OnSetFeatureEnableFlags", "OnlineGameController", Global, 0x140b0d420, Stored),
    c("OnWeatherMachineChanged", "OnlineGameController", Global, 0x140b0dcb0, Stored),
    c("OnDialogRequest", "DialogController", Global, 0x140b4b300, Existing),
    c("OnDialogRequestRML", "DialogController", Global, 0x140b4b2f0, Existing),
    c("OnRequestWorldSelectMenu", "WorldSelect", Global, 0x140b56800, Existing),
    c("OnDialogRequest", "WorldSelect", Global, 0x140b566b0, Existing),
    c("OnFailedToEnterWorld", "WorldSelect", Global, 0x140b56820, Existing),
    c("OnSetDungeonSouls", "DungeonWorldUIController", Global, 0x140b77d20, Stored),
    c("OnModDungeonSouls", "DungeonWorldUIController", Global, 0x140b77ce0, Stored),
    c("OnEventButtonDataSet", "EventsDataController", Global, 0x140b82d40, Stored),
    c("OnFtueButtonDataSet", "EventsDataController", Global, 0x140b82f20, Stored),
    c("OnActiveAuctionUpdate", "EventsDataController", Global, 0x140b82d60, Stored),
    c("OnActiveAuctionUpdate", "AuctionBlockBidController", Global, 0x140b8f800, Stored),
    c("OnRequestAuctionPage", "AuctionController", Global, 0x140b99430, Stored),
    c("OnDungeonRankData", "Dungeon rank", Global, 0x140bb2450, Stored),
    c("OnDungeonChallengeActivate", "Dungeon challenge", Global, 0x140bbe5c0, Stored),
    c("OnDungeonChallengeGiveUp", "Dungeon challenge", Global, 0x140bbdfa0, Stored),
    c("OnRequestMailPage", "MailBoxController", Global, 0x140bd48c0, Stored),
    c("OnRequestClaimMailReward", "MailBoxController", Global, 0x140bd48d0, Stored),
    c("OnRequestReadMailMsg", "MailBoxController", Global, 0x140bd48b0, Empty),
    c("OnRequestClaimRewardsMany", "MailBoxController", Global, 0x140bd49e0, Stored),
    c("OnRequestClaimMailReward", "Mail", Global, 0x140bd6580, Stored),
    c("OnNightMarketPurchaseResult", "NightMarket", Global, 0x140bdbf20, Stored),
    c("OnNightMarketRerollResult", "NightMarket", Global, 0x140bdbd90, Stored),
    c("OnSetClothing", "Wardrobe", Global, 0x140bfe680, Existing),
    c("OnWardrobePresetUpdate", "WardrobeSaveLoadUiController", Global, 0x140c04200, Stored),
    c("OnWorldLockStorageResponse", "WorldLockStorageController", Global, 0x140c0ba80, Existing),
];

pub(super) fn lookup(name: &[u8]) -> Option<&'static ServerCall> {
    CALLS.iter().find(|call| call.name.as_bytes() == name)
}

/// Game packets (type 4) handled here; ProcessGamePacket 0x140564500 targets in
/// docs/research/5.63-audit/protocol.md.
pub(super) const GAME_PACKETS: [u8; 15] = [19, 27, 28, 29, 31, 32, 33, 35, 36, 37, 38, 39, 40, 41, 42];

/// Retained arguments per name: rewrite resource policy, not native limits.
const MAX_STRING: usize = 4096;
const MAX_AVATAR_ENTRIES: usize = 4096;
const MAX_PACKET_STATE: usize = 64 * 1024;
/// Player-tribute data above this size is refused (resource policy).
const MAX_TRIBUTE: usize = 4 * 1024 * 1024;

/// `play_music` (5.63 OnTextGameMessage 0x140561471).
#[derive(Debug, Clone, PartialEq)]
pub enum MusicEvent {
    /// SendGame type 0x14 PLAY_MUSIC (file, delayMS, TIMER_GAME).
    Play { file: String, at: Duration },
    /// `file|stop`: GameLogic+0x318 (forced music) = 0, AudioManager StopMusic 0x140c0c980.
    Stop,
}

/// `OnRedirectServer` (OnlineGameController 0x140b0e060) target, written to the app's
/// openBetaParams (context+0xa0 -> +0x500). The token is a credential: no Debug.
pub struct OpenBetaServer {
    pub host: String,
    pub port: i32,
    pub login_token: Vec<u8>,
}

/// Acceptance slot 5 (5.63 OnInitialLogonAccepted 0x140b08360): `|`-separated tokens,
/// each `key=value` or a bare key.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct ServerSettings {
    /// Every token in arrival order (bounded).
    pub tokens: Vec<(String, String)>,
    /// `proto` (SetServerProtocol 0x14039b820 -> App+0xdc0; default 15 at 0x140b0889d).
    pub proto: u32,
    /// `server_tick` and the client clock when it arrived.
    pub server_tick: Option<(i64, Duration)>,
    /// `m_clientBits`, read only when the server protocol is at least 0xcb (0x140b09689).
    pub client_bits: Option<u32>,
}

impl ServerSettings {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.tokens.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
    }
}

#[derive(Default)]
pub struct ServerState {
    global: BTreeMap<&'static str, Vec<Variant>>,
    avatar: BTreeMap<(i32, &'static str), Vec<Variant>>,
    /// Last body of each game packet kept only as state (subtype -> header + extension).
    game_packets: BTreeMap<u8, Vec<u8>>,
    /// Last body of packet types 9, 10 and 12.
    other_packets: BTreeMap<u32, Vec<u8>>,
    pub settings: Option<ServerSettings>,
    /// PlayerTributeManager m_serverPlayerTributeDataHash (acceptance slot 6).
    pub tribute_hash: u32,
    /// Player-tribute data loaded from packet 39 or the matching cache file.
    pub tribute: Option<Vec<u8>>,
    pub music: VecDeque<MusicEvent>,
    /// Type 5 text (0x1404293c1): passed with uint 5 to the client's message signal.
    pub error_text: Option<String>,
    pub open_beta: Option<OpenBetaServer>,
    /// OnLogout arg0 != 0: AppContext ClearUserLoginData (0x1408408b0). The runtime
    /// owns stored login data; this flag is not consumed yet.
    pub clear_login_data: bool,
    /// Packet 37 (0x1405502b0): world +0x41e8 (byte +1) and +0x41e4 (int +4).
    pub item_arrow: Option<(u8, i32)>,
    /// Packet 38 (0x140550d90): selected tile value +4 until now + 30000 ms.
    pub selected_tile: Option<crate::world_details::SelectedTile>,
    /// The server's time of day.
    pub clock: crate::world_details::ServerClock,
    /// Packet 40: FTUE quick-slot item for the HUD (see `ftue_quick_slot`).
    pub ftue_quick_item: Option<u16>,
}

impl ServerState {
    pub fn last(&self, name: &str) -> Option<&[Variant]> {
        self.global.get(name).map(Vec::as_slice)
    }
    pub fn last_for(&self, net_id: i32, name: &str) -> Option<&[Variant]> {
        let name = lookup(name.as_bytes())?.name;
        self.avatar.get(&(net_id, name)).map(Vec::as_slice)
    }
    pub fn game_packet(&self, subtype: u8) -> Option<&[u8]> {
        self.game_packets.get(&subtype).map(Vec::as_slice)
    }
    pub fn other_packet(&self, kind: u32) -> Option<&[u8]> {
        self.other_packets.get(&kind).map(Vec::as_slice)
    }
    /// Start `file`, or stop the music.
    pub(super) fn queue_music(&mut self, file: Option<String>, at: Duration) {
        self.music.push_back(file.map_or(MusicEvent::Stop, |file| MusicEvent::Play { file, at }));
    }
    pub fn take_music(&mut self, now: Duration) -> Option<MusicEvent> {
        let index = self.music.iter().position(|event| match event {
            MusicEvent::Play { at, .. } => *at <= now,
            MusicEvent::Stop => true,
        })?;
        self.music.remove(index)
    }
    fn store(&mut self, call: &'static ServerCall, net_id: i32, slots: &[Option<Variant>; 7]) {
        let args: Vec<Variant> = slots[1..].iter().flatten().map(bounded).collect();
        match call.scope {
            Scope::Avatar => {
                if self.avatar.len() >= MAX_AVATAR_ENTRIES
                    && !self.avatar.contains_key(&(net_id, call.name))
                {
                    self.avatar.pop_first();
                }
                self.avatar.insert((net_id, call.name), args);
            }
            Scope::Global => {
                self.global.insert(call.name, args);
            }
        }
    }
}

fn bounded(value: &Variant) -> Variant {
    match value {
        Variant::String(bytes) if bytes.len() > MAX_STRING => Variant::String(bytes[..MAX_STRING].to_vec()),
        other => other.clone(),
    }
}

/// Argument types only: the session log never records values.
fn types(slots: &[Option<Variant>]) -> String {
    slots
        .iter()
        .flatten()
        .map(|v| match v {
            Variant::Float(_) => 'f',
            Variant::String(_) => 's',
            Variant::Vec2(_) => '2',
            Variant::Vec3(_) => '3',
            Variant::UInt(_) => 'u',
            Variant::Rect(_) => 'r',
            Variant::Int(_) => 'i',
            Variant::UInt64(_) => 'U',
        })
        .collect()
}

/// A function name is an identifier; anything else is logged only by length.
fn loggable(name: &[u8]) -> Option<&str> {
    (name.len() <= 64 && name.iter().all(|b| b.is_ascii_alphanumeric() || *b == b'_'))
        .then(|| std::str::from_utf8(name).ok())
        .flatten()
}

fn number(value: &Option<Variant>) -> Option<i64> {
    match *value {
        Some(Variant::Int(v)) => Some(v as i64),
        Some(Variant::UInt(v)) => Some(v as i64),
        Some(Variant::UInt64(v)) => Some(v as i64),
        Some(Variant::Float(v)) if v.is_finite() => Some(v as i64),
        _ => None,
    }
}

/// 5.63 packet 40 (0x140565ebd..0x140565f98): unless the item's type (ItemInfo+4) is
/// 0x14 (clothes), it goes into the first empty quick slot among 1..=3
/// (PlayerItems+0x50 setter 0x140688750); with none empty nothing changes.
pub fn ftue_quick_slot(slots: &mut crate::inventory::QuickSlots, id: u16, item_type: Option<u8>) -> bool {
    if item_type == Some(0x14) {
        return false;
    }
    match (1..4).find(|&i| slots[i].is_none()) {
        Some(i) => {
            slots[i] = Some(id);
            true
        }
        None => false,
    }
}

/// Splits the acceptance settings string as 0x140b08360 does: `|` separates tokens,
/// `=` separates key and value.
pub fn parse_settings(text: &[u8], now: Duration) -> ServerSettings {
    let text = String::from_utf8_lossy(text);
    let mut settings = ServerSettings { proto: 15, ..Default::default() };
    for token in text.split('|').map(str::trim).filter(|t| !t.is_empty()).take(128) {
        let (key, value) = token.split_once('=').unwrap_or((token, ""));
        let value: String = value.chars().take(256).collect();
        match key {
            // atoi: a malformed value reads as 0, as the native TokenizeLine result does.
            "proto" => settings.proto = value.trim().parse().unwrap_or(0),
            "server_tick" => settings.server_tick = value.trim().parse().ok().map(|t| (t, now)),
            "m_clientBits" if settings.proto >= 0xcb => settings.client_bits = value.trim().parse().ok(),
            _ => {}
        }
        settings.tokens.push((key.chars().take(64).collect(), value));
    }
    settings
}

impl Session {
    /// Registered names without a handler elsewhere. Returns true only for the calls
    /// implemented here (`Effect`); stored and empty calls continue to the other handlers.
    pub(super) fn server_call(&mut self, net_id: i32, slots: &[Option<Variant>; 7]) -> Result<bool, String> {
        let Some(Variant::String(name)) = &slots[0] else {
            return Ok(false);
        };
        let Some(call) = lookup(name) else {
            // Not registered in 5.63: CallFunctionIfExists finds nothing and the call is dropped.
            match loggable(name) {
                Some(name) => self.log.event(format_args!("unregistered server function {name} args={}", types(&slots[1..]))),
                None => self.log.event(format_args!("unregistered server function len={}", name.len())),
            }
            return Ok(false);
        };
        match call.handling {
            Existing => Ok(false),
            // Not consumed: a handler added elsewhere later still runs (the existing
            // dispatch ignores names it does not know).
            Empty | Internal => {
                self.log.event(format_args!("server function {} ignored ({:?} 5.63 {:#x})", call.name, call.handling, call.handler));
                Ok(false)
            }
            Stored => {
                self.server.store(call, net_id, slots);
                self.dungeon_call(call.name, &slots[1..]);
                self.log.event(format_args!(
                    "server function {} stored args={} actor={}",
                    call.name,
                    types(&slots[1..]),
                    call.scope == Scope::Avatar && net_id != -1
                ));
                Ok(false)
            }
            Effect => {
                self.server.store(call, net_id, slots);
                self.server_effect(call, slots)?;
                Ok(true)
            }
        }
    }

    /// 5.63 14055c8e0: name, world and three lines, then whether the world can be visited.
    /// Four console lines, and a dialog unless one is already open. The original also runs
    /// the swear filter over the lines.
    fn super_duper_broadcast(&mut self, slots: &[Option<Variant>; 7]) -> Result<(), String> {
        let Some(Variant::String(text)) = &slots[1] else {
            return Err("OnSDBroadcast needs a string".into());
        };
        let text = String::from_utf8_lossy(&text[..text.len().min(4096)]).into_owned();
        let mut parts = text.split('\n');
        let [name, world, a, b, c] = std::array::from_fn(|_| parts.next().unwrap_or_default());
        let [a, b, c] = [a, b, c].map(|line| self.emoticons.convert(line));
        self.push_console_line(format!(
            "`w** `2Super Duper Broadcast`` from `${name}`` (in `${world}``) ** :``"
        ));
        for line in [&a, &b, &c] {
            self.push_console_line(format!("`w**** `#{line}``"));
        }
        if self.dialog.is_some() {
            return Ok(());
        }
        let visit = number(&slots[2]).is_some_and(|v| v != 0);
        let mut dialog = format!(
            "set_default_color|`o\nadd_label_with_icon|big|`2Broadcast from {name}``|left|660|\n"
        );
        if visit {
            dialog += &format!("add_smalltext|(In world {world})|left|\nembed_data|worldname|{world}\n");
        }
        dialog += "add_spacer|small|\n";
        for line in [a, b, c] {
            dialog += &format!("add_textbox|{line}|left|\n");
        }
        dialog += "add_spacer|small|\n";
        dialog += if visit {
            "end_dialog|sdbrespond|Cancel|GO!|\n"
        } else {
            "end_dialog|sdbrespond|OK||\n"
        };
        self.callback_for(-1, [
            Some(Variant::String(b"OnDialogRequest".to_vec())),
            Some(Variant::String(dialog.into_bytes())),
            None, None, None, None, None,
        ])
    }

    fn server_effect(&mut self, call: &'static ServerCall, slots: &[Option<Variant>; 7]) -> Result<(), String> {
        match call.name {
            "OnSDBroadcast" => self.super_duper_broadcast(slots)?,
            // An ordinary dialog with a countdown; ignored while it is already open.
            "OnDailyRewardRequest" => {
                let Some(Variant::String(text)) = &slots[1] else {
                    return Err("OnDailyRewardRequest needs a string".into());
                };
                if self.dialog.as_ref().and_then(|d| d.daily.as_ref()).is_some_and(|daily| daily.active()) {
                    return Ok(());
                }
                let mut open = slots.clone();
                open[0] = Some(Variant::String(b"OnDialogRequest".to_vec()));
                self.callback_for(-1, open)?;
                if let Some(dialog) = &mut self.dialog {
                    let mut daily = crate::daily_reward::DailyReward::default();
                    daily.open(text, dialog);
                    dialog.daily = Some(Box::new(daily));
                }
            }
            "OnHideMenusRequest" => {
                self.screen_mode = crate::daily_reward::ScreenMode::from_value(number(&slots[1]).unwrap_or(0) as u32);
            }
            // GameLogic OnLogout 0x14055acf0 ("OnLogout: Clear data", ENetClient::Kill,
            // data cleared) and OnlineGameController OnLogout 0x140b0d9d0 (arg0 != 0:
            // ClearUserLoginData; then PopController back to the menus).
            "OnLogout" => {
                if number(&slots[1]).unwrap_or(0) != 0 {
                    self.server.clear_login_data = true;
                }
                self.log.event(format_args!("server logout clear_login_data={}", self.server.clear_login_data));
                self.server_kill();
            }
            // OnlineGameController 0x140b0e060: openBetaParams server = arg0, port = arg1
            // (stored as int in 5.63), loginToken = arg2; then GameLogic OnLogout with
            // uint 0 and a new ConnectionScreenController. 5.43 CSC OnShow connects to
            // that server directly (TryToConnectToLogon) instead of running discovery:
            // 5.43 only, unverified in 5.63 (no 5.63 read of openBetaParams found).
            "OnRedirectServer" => {
                let Some(Variant::String(host)) = &slots[1] else {
                    return Err("OnRedirectServer needs a server string".into());
                };
                let port = number(&slots[2]).unwrap_or(0) as i32;
                let login_token = match &slots[3] {
                    Some(Variant::String(token)) => token.clone(),
                    _ => Vec::new(),
                };
                self.server.open_beta = Some(OpenBetaServer {
                    host: String::from_utf8_lossy(&host[..host.len().min(255)]).into_owned(),
                    port,
                    login_token,
                });
                self.log.event(format_args!("server redirect to open-beta server port={port}"));
                self.server_kill();
                // The pushed ConnectionScreenController connects again at once.
                self.reconnect = Some(Duration::ZERO);
            }
            // GameLogic OnReconnect 0x14055c4e0 (unpause, close the game menu) and
            // OnlineGameController OnReconnect 0x140b0d8a0, which pushes a
            // ConnectionScreenController ("Reconnect requested." 0x140ae6b70): the whole
            // login runs again. Static reading; not runtime-verified for a server-sent call.
            "OnReconnect" => {
                self.log.event(format_args!("server requested reconnect"));
                self.disconnect_requested = true;
                self.logged_on = false;
                self.logon_mode = 0;
                self.request_reconnect(Duration::ZERO);
                self.disconnected();
            }
            // 0x140559420 deliberately crashes the native client; 0x140562180 reports a
            // Crashlytics non-fatal. Neither is reproduced: logged only.
            "CrashTheGameClient" | "OnTriggerCrashlyticsNFE" => {
                self.log.event(format_args!("server function {} not reproduced", call.name));
            }
            _ => {}
        }
        Ok(())
    }

    /// ENetClient::Kill (0x140428ee0): type 3 `action|quit`, then disconnect; final.
    fn server_kill(&mut self) {
        self.quitting = true;
        self.outgoing.push_back(wire::text_packet(3, "action|quit"));
        self.disconnect_requested = true;
    }

    /// Packet types the session has no variant for (5.63 ProcessPacket 0x140429120,
    /// jump table 0x14042966c). Returns false for types native also ignores.
    pub(super) fn receive_other_packet(&mut self, kind: u32, bytes: &[u8]) -> bool {
        if !self.profile.modern() {
            return false;
        }
        let body = &bytes[4.min(bytes.len())..];
        match kind {
            // 0x1404293c1: text -> VariantList [text, uint 5] -> client message signal.
            5 => {
                let text = body.split(|&b| b == 0).next().unwrap_or_default();
                self.server.error_text = Some(String::from_utf8_lossy(&text[..text.len().min(512)]).into_owned());
                self.log.event(format_args!("server message packet len={}", text.len()));
            }
            // 9: 0x1404295b0 -> 0x140abc3f0 (state snapshot); 10: 0x1404295c9 -> 0x140abb030
            // (event); 12: 0x140429590 -> 0x140abc290 only for len > 4 and server
            // protocol >= 0xe5. 9 and 10 run dungeons; 12 is only kept.
            9 | 10 | 12 => {
                if kind == 12 && (body.is_empty() || self.options.server_proto < 0xe5) {
                    return true;
                }
                self.server.other_packets.insert(kind, body[..body.len().min(MAX_PACKET_STATE)].to_vec());
                self.log.event(format_args!("packet type {kind} stored len={}", body.len()));
                self.dungeon_packet(kind, body);
            }
            _ => return false,
        }
        true
    }

    /// Game packets in GAME_PACKETS (5.63 ProcessGamePacket 0x140564500).
    pub(super) fn receive_game_packet(&mut self, update: &wire::Update, now: Duration) -> Result<(), String> {
        let p = update.payload;
        let int = |offset| crate::interaction::integer(p, offset);
        let float = |offset| -> Result<f32, String> { Ok(f32::from_bits(int(offset)? as u32)) };
        match update.subtype {
            // Use door (0x140564636): the avatar with net ID +4 gets OnSetPos(+0x18); a
            // local avatar also OnZoomCamera(10000, 1000); then OnSetFreezeState(0) and
            // PlayPositioned door_open.wav (+0x14 == 0) or teleport.wav (+0x14 == 1).
            29 => {
                if !self.avatars.actors.contains_key(&update.net_id) {
                    return Ok(());
                }
                let position = [float(0x18)?, float(0x1c)?];
                let mut set = [const { None }; 7];
                set[0] = Some(Variant::String(b"OnSetPos".to_vec()));
                set[1] = Some(Variant::Vec2(position));
                self.callback_for(update.net_id, set)?;
                if self.avatars.actors.get(&update.net_id).is_some_and(|p| p.local) {
                    let mut zoom = [const { None }; 7];
                    zoom[0] = Some(Variant::String(b"OnZoomCamera".to_vec()));
                    zoom[1] = Some(Variant::Float(10000.));
                    zoom[2] = Some(Variant::UInt(1000));
                    self.callback_for(-1, zoom)?;
                }
                let mut freeze = [const { None }; 7];
                freeze[0] = Some(Variant::String(b"OnSetFreezeState".to_vec()));
                freeze[1] = Some(Variant::UInt(0));
                self.callback_for(update.net_id, freeze)?;
                let file = match int(0x14)? {
                    0 => "audio/door_open.wav",
                    1 => "audio/teleport.wav",
                    _ => return Ok(()),
                };
                queue_at(&mut self.positioned_sounds, file, position);
            }
            // 0x140567dda -> 0x140569bc0: OnParticleEffectV2(uint +4, vec2 +0x18,
            // float +0x28, float +0x20), scheduled with the header delay like packet 17.
            36 => {
                let mut slots = [const { None }; 7];
                slots[0] = Some(Variant::String(b"OnParticleEffectV2".to_vec()));
                slots[1] = Some(Variant::UInt(update.net_id as u32));
                slots[2] = Some(Variant::Vec2([float(0x18)?, float(0x1c)?]));
                slots[3] = Some(Variant::Float(float(0x28)?));
                slots[4] = Some(Variant::Float(float(0x20)?));
                if update.delay > 0 {
                    self.queue_callback(now, update.delay, -1, 0, slots)?;
                } else {
                    self.callback_for(-1, slots)?;
                }
            }
            // 0x1405502b0: an arrow to an item; with +4 == 0 nothing is stored.
            37 => {
                if update.net_id != 0 {
                    self.server.item_arrow = Some((p[1], update.net_id));
                }
            }
            // 0x140550d90: select tile +4 for 30 s.
            38 => {
                self.server.selected_tile =
                    Some(crate::world_details::SelectedTile::new(update.net_id, update.extension, now));
            }
            27 => {
                let reply = crate::battle::Battle::join(&mut self.avatars, update.net_id, int(0x2c)?);
                self.battle_reply(reply, now);
            }
            28 => {
                let event = (int(0x2c)?, update.net_id, int(0x30)?, int(0x14)?);
                if let Some(world) = &mut self.world {
                    let data = p.get(56..).unwrap_or_default();
                    let reply = crate::battle::Battle::event(&mut self.avatars, world, event, data);
                    self.battle_reply(reply, now);
                }
            }
            // HandleFishingEvent 0x140550320: 0 casts at tile (+0x2c, +0x30), 2 reels in.
            31 if matches!(p[3], 0 | 2) => {
                let tile = [int(0x2c)?, int(0x30)?];
                if let Some(player) = self.avatars.actors.get_mut(&update.net_id) {
                    let x = player.center_point()[0];
                    player.pose.fishing((p[3] == 0).then_some(tile), x);
                }
            }
            // 0x140550660: pet battles.
            33 => {
                let event = crate::pet_battle::Event {
                    event: p[3],
                    a: update.net_id,
                    b: int(8)?,
                    battle: int(0x2c)?,
                    c: int(0x30)?,
                    d: int(0x14)?,
                    f: float(0x28)?,
                };
                self.pet_battle_event(event, update.extension, now)?;
            }
            // 0x1405509a0: card battles.
            42 => {
                let event = crate::card_battle::Event {
                    event: p[3],
                    a: update.net_id,
                    b: int(8)?,
                    d: int(0x14)?,
                    battle: int(0x2c)?,
                    c: int(0x30)?,
                };
                self.card_battle_event(event, update.extension, now)?;
            }
            // HandleSteamEvent 0x140551040.
            32 => self.steam(Some((p[3], [int(0x2c)?, int(0x30)?])), now),
            // 0x1405677f9: PlayerTributeManager::LoadFromMem, then player_tribute.dat.
            39 => self.receive_tribute(update.extension),
            // 0x140565ebd: FTUE item +0x14 for the quick slots.
            40 => {
                let id = u16::try_from(int(0x14)?).map_err(|_| "invalid FTUE quick-slot item")?;
                self.server.ftue_quick_item = Some(id);
                self.inventory.offer_quick_slot(id);
            }
            // 19 (OnItemEffect when +3 == 7, else 0x140569840), 27 battle chat, 28 battle
            // event, 35 special event: features not reconstructed; the last packet is kept. 41 PvE NPC has no effect in 5.63 (see `pve`).
            _ => {}
        }
        if !matches!(update.subtype, 27 | 28 | 29 | 31 | 32 | 33 | 36 | 42) {
            let mut kept = p.to_vec();
            kept.extend_from_slice(&update.extension[..update.extension.len().min(MAX_PACKET_STATE)]);
            self.server.game_packets.insert(update.subtype, kept);
        }
        self.log.event(format_args!(
            "game packet {} handled len={}",
            update.subtype,
            update.extension.len()
        ));
        Ok(())
    }

    fn tribute_cache_path(&self) -> Option<std::path::PathBuf> {
        // GetCachedFileName("player_tribute.dat"): this client's own cache, never the game's.
        self.updater.as_ref().map(|config| config.cache.join("player_tribute.dat"))
    }

    fn receive_tribute(&mut self, data: &[u8]) {
        if data.len() > MAX_TRIBUTE {
            self.log.event(format_args!("player tribute data refused len={}", data.len()));
            return;
        }
        if let Some(path) = self.tribute_cache_path()
            && let Err(error) = std::fs::write(&path, data)
        {
            self.log.event(format_args!("player tribute cache write failed: {}", error.kind()));
        }
        self.server.tribute = Some(data.to_vec());
        self.log.event(format_args!("player tribute data len={}", data.len()));
    }

    /// Acceptance slot 5 (settings) and slot 6 (player-tribute hash) — 5.63
    /// OnInitialLogonAccepted 0x140b08360. Settings apply on every acceptance.
    pub(super) fn accept_server_settings(&mut self, slots: &[Option<Variant>; 7]) {
        let settings = match &slots[5] {
            Some(Variant::String(text)) => parse_settings(text, self.clock),
            _ => ServerSettings { proto: 15, ..Default::default() },
        };
        // App+0xdc0 is the value packet 17 tests (>= 44); acceptance replaces the
        // server_data.php value (default 15, then `proto`).
        self.options.server_proto = settings.proto;
        self.log.event(format_args!("server settings tokens={} proto={}", settings.tokens.len(), settings.proto));
        self.server.settings = Some(settings);
        self.server.tribute_hash = match slots[6] {
            Some(Variant::UInt(hash)) => hash,
            Some(Variant::Int(hash)) => hash as u32,
            _ => 0,
        };
    }

    /// ConnectOnLogonAccepted tribute check (5.63 0x140b0531b..0x140b058b1; 5.43
    /// OnlineGameController 141110c50): with a nonzero server hash the cached
    /// player_tribute.dat is loaded when its HashString matches, otherwise
    /// `action|refresh_player_tribute_data` is sent. Only on the item-check path
    /// (logonMode <= 1).
    pub(super) fn check_player_tribute(&mut self) {
        let hash = self.server.tribute_hash;
        if hash == 0 {
            return;
        }
        let local = self
            .server
            .tribute
            .clone()
            .or_else(|| self.tribute_cache_path().and_then(|path| std::fs::read(path).ok()));
        match local {
            Some(data) if items::hash(&data) == hash => {
                self.server.tribute = Some(data);
            }
            _ => {
                self.server.tribute = None;
                self.outgoing.push_back(wire::text_packet(2, "action|refresh_player_tribute_data\n"));
            }
        }
    }

    /// `play_music` and `add_notification` (5.63 OnTextGameMessage 0x140561471 and
    /// 0x14056169b; 5.43 identical). Returns false for other actions.
    pub(super) fn receive_server_text_action(&mut self, text: &[u8], now: Duration) -> Result<bool, String> {
        let field = |key: &[u8]| wire::field(text, key).unwrap_or_default();
        let delay = |text: &[u8]| -> u64 {
            std::str::from_utf8(text).ok().and_then(|v| v.trim().parse::<i64>().ok()).unwrap_or(0).max(0) as u64
        };
        match wire::field(text, b"action").map(<[u8]>::trim_ascii) {
            Some(b"play_music") => {
                let file = String::from_utf8_lossy(field(b"file")).trim().to_owned();
                let event = if file == "stop" {
                    MusicEvent::Stop
                } else if file.is_empty() || file.len() > 240 || file.contains("..") || file.contains(['\\', ':']) {
                    self.log.event(format_args!("play_music ignored unsupported path len={}", file.len()));
                    return Ok(true);
                } else {
                    MusicEvent::Play { file, at: now + Duration::from_millis(delay(field(b"delayMS"))) }
                };
                if self.server.music.len() >= 16 {
                    self.server.music.pop_front();
                }
                self.log.event(format_args!("play_music queued stop={}", event == MusicEvent::Stop));
                self.server.music.push_back(event);
                Ok(true)
            }
            Some(b"add_notification") => {
                // OnAddNotification([imageFile, msg, audioFile]) after delayMS through the
                // message manager (0x140cdb750). The OnAddLog([msg]) queued 1000 ms later
                // is not registered in 5.63, so it does nothing.
                let mut slots = [const { None }; 7];
                slots[0] = Some(Variant::String(b"OnAddNotification".to_vec()));
                slots[1] = Some(Variant::String(field(b"imageFile").to_vec()));
                slots[2] = Some(Variant::String(field(b"msg").to_vec()));
                slots[3] = Some(Variant::String(field(b"audioFile").to_vec()));
                let delay = delay(field(b"delayMS")).min(i32::MAX as u64) as i32;
                self.queue_callback(now, delay, -1, text.len(), slots)?;
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}
