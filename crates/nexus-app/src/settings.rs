//! Persistent user settings (JSON in the data directory).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    #[serde(deserialize_with = "read_display")]
    pub dashboard: crate::pages::dashboard::Preferences,
    /// Override for the journal folder (None = auto-detect Saved Games).
    pub journal_dir: Option<PathBuf>,
    /// The game's folder (None = found automatically): HUD & cockpit and Bindings' built-in presets use it.
    pub game_dir: Option<PathBuf>,
    pub support_reminder_dismissed: bool,
    /// Speak alerts out loud.
    pub tts_enabled: bool,
    /// 0 = low .. 3 = critical: minimum priority that gets spoken.
    pub tts_min_priority: u8,
    pub tts_rate: f32,
    pub tts_volume: f32,
    /// Windows: the speech engine that speaks.
    pub tts_engine: crate::tts::EngineKind,
    /// Windows: the engine's id for the voice. Empty = the engine's default voice.
    pub tts_voice: String,
    pub toast_seconds: f32,
    pub ui_scale: f32,
    /// Exploration: bodies worth at least this (mapped) are highlighted.
    pub high_value_threshold: i64,
    /// Copy the next route system to the clipboard after each jump.
    pub auto_copy_next_system: bool,
    /// Switch pages by itself as the commander flies: Exploration while flying a system, Exobiology near a
    /// planet with life still to analyse, Navigation in the galaxy map, while a jump charges or when the
    /// system is done. Only while on one of those three pages.
    pub auto_page: bool,
    /// Altitude (km) below which Follow my flight treats the commander as exploring the planet rather than
    /// the system (150 km by default).
    pub auto_page_altitude_km: f32,
    pub accounts: Accounts,
    /// The first-run welcome has been completed.
    pub welcomed: bool,
    /// Engineering wishlist (blueprint planner).
    pub wishlist: Vec<WishItem>,
    /// Engineering: the rolls the Blueprint planner plans at each grade.
    pub engineering: crate::pages::engineering::EngineeringPrefs,
    /// Market price alerts, checked against every live market update.
    pub price_watches: Vec<PriceWatch>,
    /// The "Ask" assistant's model service.
    pub ai: AiSettings,
    /// HUD colour themes the commander saved (HUD colours page).
    pub hud_themes: Vec<HudTheme>,
    /// The Market page's last searches and filters.
    pub market: crate::pages::market::MarketPrefs,
    /// The carrier the Fleet carrier page and the carrier planner show, for commanders with both
    /// their own and a squadron carrier.
    pub carrier: nexus_model::carrier::CarrierKind,
    /// Colonisation: hidden depots, which groups are open.
    pub colonisation: crate::pages::colonisation::ColonisationPrefs,
    /// BGS & Powerplay: the period shown and the tick hour.
    pub bgs: crate::pages::bgs::BgsPrefs,
    /// Missions: how far each commander cleared the recent mission history.
    pub missions: crate::pages::missions::MissionsPrefs,
    /// Exobiology: how far each commander cleared the unsold Vista Genomics list.
    pub exobio: crate::pages::exobio::ExobioPrefs,
    /// Mining: the deposits the Rhino refined at (positions exist only live), notes on mining locations.
    pub mining: crate::pages::mining::MiningPrefs,
    /// The overlay: the island at the top of the game's screen.
    pub overlay: crate::overlay::window::OverlayPrefs,
    /// The game's screenshots saved again as PNG (off by default: it writes to the player's Pictures folder).
    pub screenshots: crate::screenshots::ScreenshotPrefs,
    /// Settings › About › Updates: the checks (on by default), a skipped version, the version that ran last.
    pub updates: crate::update::UpdatePrefs,
}

/// A named HUD colour matrix.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HudTheme {
    pub name: String,
    pub matrix: nexus_hud::HudMatrix,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedCredential {
    destination: nexus_ai::Destination,
    sealed: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
struct MemoryScope {
    destination: nexus_ai::Destination,
    fid: String,
    source: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct ProactivePermission {
    #[serde(flatten)]
    scope: MemoryScope,
    #[serde(default)]
    model: Option<String>,
}

/// Which model answers Ask questions. Credentials are persisted by normalized destination.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct AiSettings {
    pub provider: nexus_ai::ProviderKind,
    /// Legacy key with unknown ownership, retained for explicit recovery without activating it.
    #[serde(rename = "legacy_api_key", alias = "api_key", skip_serializing_if = "String::is_empty")]
    api_key: String,
    credentials: Vec<SavedCredential>,
    #[serde(skip)]
    credential_generation: u64,
    /// An explicit model ID is required before sending a model request.
    pub model: String,
    /// Empty = the provider's default address (needed only for "Other").
    pub base_url: String,
    pub openai_enabled: bool,
    pub openai_text_only: bool,
    pub confirmed_tool_support: bool,
    pub usage_limits: nexus_ai::budget::UsageLimits,
    pub token_rates: Option<nexus_ai::budget::TokenRates>,
    memory_disabled: Vec<MemoryScope>,
    memory_authorized: Vec<MemoryScope>,
    proactive_authorized: Vec<ProactivePermission>,
    /// AI agents on this computer (MCP clients such as Claude Code) may use the read-only tools: off until switched on.
    pub agents: bool,
}

#[cfg(test)]
mod ai_credential_tests {
    use super::*;

    #[test]
    fn core11_proactive_authorization_requires_explicit_consent_for_the_configured_model() {
        let mut ai = AiSettings::default();
        ai.model = " fixture-model ".into();
        assert!(!ai.proactive_enabled("F1", "source"));
        ai.set_proactive("F1", "source", true);
        ai.set_memory_enabled("F1", "source", true);
        assert!(!ai.proactive_enabled("F1", "source"));
        ai.set_proactive("F1", "source", true);

        let mut loaded: AiSettings = serde_json::from_str(&serde_json::to_string(&ai).unwrap()).unwrap();
        loaded.model = "fixture-model".into();
        assert!(loaded.proactive_enabled("F1", "source"));
        assert!(!loaded.proactive_enabled("F2", "source"));
        assert!(!loaded.proactive_enabled("F1", "other"));
        loaded.model = "Fixture-model".into();
        assert!(loaded.memory_enabled("F1", "source"));
        assert!(!loaded.proactive_enabled("F1", "source"));
        loaded.set_proactive("F1", "source", true);
        assert!(loaded.proactive_enabled("F1", "source"));
        loaded.set_proactive("F1", "source", false);
        assert!(!loaded.proactive_enabled("F1", "source"));
        assert!(loaded.memory_enabled("F1", "source"));

        loaded.set_proactive("F1", "source", true);
        loaded.provider = nexus_ai::ProviderKind::Custom;
        loaded.base_url = "https://fixture.invalid/v1".into();
        assert!(!loaded.proactive_enabled("F1", "source"));
        ai.set_memory_enabled("F1", "source", false);
        ai.set_memory_enabled("F1", "source", true);
        assert!(!ai.proactive_enabled("F1", "source"));
        ai.model = " ".into();
        ai.set_proactive("F1", "source", true);
        assert!(!ai.proactive_enabled("F1", "source"));
    }

    #[test]
    fn core11_proactive_authorization_rejects_persisted_unbound_consent() {
        let mut ai = AiSettings::default();
        ai.model = "fixture-model".into();
        ai.set_memory_enabled("F1", "source", true);
        let mut old_settings = serde_json::to_value(&ai).unwrap();
        old_settings["proactive_authorized"] = old_settings["memory_authorized"].clone();
        let mut loaded: AiSettings =
            serde_json::from_str(&serde_json::to_string(&old_settings).unwrap()).unwrap();
        assert!(loaded.memory_enabled("F1", "source"));
        assert!(!loaded.proactive_enabled("F1", "source"));
        loaded.set_proactive("F1", "source", true);
        assert!(loaded.proactive_enabled("F1", "source"));
    }

    #[test]
    fn persistent_model_and_memory_permissions_are_scope_specific() {
        use nexus_ai::ProviderKind::{Custom, OpenAi};
        let mut ai = AiSettings::default();
        ai.provider = OpenAi;
        ai.model = "gpt-5.4-mini".into();
        ai.openai_enabled = true;
        ai.bind("synthetic-key").unwrap();
        assert!(!ai.memory_enabled("F1", "journal-a"));
        ai.set_memory_enabled("F1", "journal-a", true);
        let authorized: AiSettings = serde_json::from_str(&serde_json::to_string(&ai).unwrap()).unwrap();
        assert!(authorized.memory_enabled("F1", "journal-a"));
        ai.set_memory_enabled("F1", "journal-a", false);

        let mut reloaded: AiSettings = serde_json::from_str(&serde_json::to_string(&ai).unwrap()).unwrap();
        assert!(reloaded.is_ready());
        assert_eq!(reloaded.model, "gpt-5.4-mini");
        assert!(!reloaded.memory_enabled("F1", "journal-a"));
        assert!(!authorized.memory_enabled("F2", "journal-a"));
        assert!(!authorized.memory_enabled("F1", "journal-b"));
        reloaded.provider = Custom;
        reloaded.base_url = "https://models.example.invalid/v1".into();
        assert!(!reloaded.memory_enabled("F1", "journal-a"));
        assert!(!reloaded.is_ready());
        reloaded.provider = OpenAi;
        assert!(!reloaded.memory_enabled("F1", "journal-a"));
        reloaded.set_memory_enabled("F1", "journal-a", true);
        assert!(reloaded.memory_enabled("F1", "journal-a"));
    }

    #[test]
    fn legacy_key_requires_rebinding() {
        let ai: AiSettings = serde_json::from_str(r#"{"provider":"Custom","base_url":"https://models.example.invalid/v1","api_key":"b64:c3ludGhldGljLWtleQ=="}"#).unwrap();
        assert!(!ai.provider().has_credential());
        assert!(!ai.is_ready());
        assert_eq!(ai.api_key, "b64:c3ludGhldGljLWtleQ==");
    }

    #[test]
    fn provider_and_endpoint_keys_are_isolated() {
        let mut ai = AiSettings { model: "fixture".into(), ..AiSettings::default() };
        ai.bind("gemini-fixture").unwrap();
        ai.provider = nexus_ai::ProviderKind::Claude;
        assert!(!ai.is_ready());
        ai.bind("claude-fixture").unwrap();
        ai.provider = nexus_ai::ProviderKind::Local;
        assert!(ai.is_ready());
        assert!(!ai.provider().has_credential());
        ai.provider = nexus_ai::ProviderKind::Custom;
        ai.base_url = "https://models.example.invalid/v1".into();
        ai.bind("custom-fixture").unwrap();
        ai.base_url = "https://models.example.invalid/v1/".into();
        assert!(ai.provider().is_ready());
        assert!(!ai.is_ready(), "A saved credential cannot authorize an excluded provider");
        ai.base_url = "https://models.example.invalid/v2".into();
        assert!(!ai.is_ready());
        ai.provider = nexus_ai::ProviderKind::Gemini;
        assert!(ai.provider().is_ready());
        assert!(!ai.is_ready(), "A saved credential cannot authorize an excluded provider");
        let serialized = serde_json::to_string(&ai).unwrap();
        assert!(!serialized.contains("gemini-fixture"));
        assert!(!format!("{ai:?}").contains("models.example.invalid"));
    }

    #[test]
    fn legacy_key_moves_only_when_explicitly_rebound() {
        let mut ai: AiSettings = serde_json::from_str(r#"{"provider":"Claude","model":"fixture","api_key":"b64:c3ludGhldGlj"}"#).unwrap();
        let migrated = serde_json::to_value(&ai).unwrap();
        assert!(migrated.get("api_key").is_none());
        assert!(migrated.get("legacy_api_key").is_some());
        assert!(!ai.is_ready());
        ai.rebind_legacy().unwrap();
        assert!(ai.provider().is_ready());
        assert!(!ai.is_ready(), "A saved credential cannot authorize an excluded provider");
        assert_eq!(ai.legacy_credential_status(), crate::secrets::CredentialStatus::Missing);
        ai.provider = nexus_ai::ProviderKind::Gemini;
        assert!(!ai.is_ready());
    }

    #[test]
    fn custom_openai_key_never_activates_native_responses() {
        use nexus_ai::ProviderKind::{Custom, OpenAi};
        let mut ai = AiSettings {
            provider: Custom,
            base_url: "https://api.openai.com/v1".into(),
            model: "fixture".into(),
            ..AiSettings::default()
        };
        ai.bind("fixture-custom").unwrap();
        ai.provider = OpenAi;
        ai.openai_enabled = true;
        assert!(!ai.is_ready());
        assert!(ai.rebind_legacy().is_err());
        ai.bind("fixture-native").unwrap();
        assert!(ai.provider().is_ready());
        assert!(!ai.is_ready(), "A credential cannot authorize an unapproved model");
        ai.model = "gpt-5.4-mini".into();
        assert!(ai.is_ready());
        ai.openai_enabled = false;
        assert!(!ai.is_ready());
        ai.provider = Custom;
        assert!(ai.provider().is_ready());
        assert!(!ai.is_ready(), "A saved credential cannot authorize an excluded provider");
        ai.remove_credential();
        ai.provider = OpenAi;
        ai.openai_enabled = true;
        assert!(ai.is_ready());
    }
}

impl std::fmt::Debug for AiSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AiSettings").field("provider", &self.provider).field("agents", &self.agents).finish_non_exhaustive()
    }
}

impl AiSettings {
    pub fn memory_enabled(&self, fid: &str, source: &str) -> bool {
        self.destination().is_ok_and(|destination| {
            let matches = |scope: &MemoryScope| {
                scope.destination == destination && scope.fid == fid && scope.source == source
            };
            self.memory_authorized.iter().any(matches) && !self.memory_disabled.iter().any(matches)
        })
    }

    pub fn proactive_enabled(&self, fid: &str, source: &str) -> bool {
        let model = self.model.trim();
        !model.is_empty() && self.memory_enabled(fid, source) && self.destination().is_ok_and(|destination| {
            self.proactive_authorized.iter().any(|permission| {
                permission.model.as_deref() == Some(model)
                    && permission.scope.destination == destination
                    && permission.scope.fid == fid
                    && permission.scope.source == source
            })
        })
    }

    pub fn set_proactive(&mut self, fid: &str, source: &str, enabled: bool) {
        let Ok(destination) = self.destination() else { return };
        let scope = MemoryScope { destination, fid: fid.into(), source: source.into() };
        self.proactive_authorized.retain(|permission| permission.scope != scope);
        let model = self.model.trim();
        if enabled && !model.is_empty() && self.memory_enabled(fid, source) {
            self.proactive_authorized.push(ProactivePermission { scope, model: Some(model.into()) });
        }
    }

    pub fn set_memory_enabled(&mut self, fid: &str, source: &str, enabled: bool) {
        let Ok(destination) = self.destination() else { return };
        let scope = MemoryScope { destination, fid: fid.into(), source: source.into() };
        self.memory_disabled.retain(|entry| entry != &scope);
        if !enabled {
            self.proactive_authorized.retain(|permission| permission.scope != scope);
            self.memory_disabled.push(scope);
        } else if !self.memory_authorized.contains(&scope) {
            self.memory_authorized.push(scope);
        }
    }

    pub fn destination(&self) -> Result<nexus_ai::Destination, nexus_ai::AiError> {
        nexus_ai::Destination::new(self.provider, &self.base_url)
    }

    fn saved_credential(&self, destination: &nexus_ai::Destination) -> Option<&SavedCredential> {
        self.credentials.iter().find(|c| &c.destination == destination)
    }

    pub fn effective_rates(&self) -> Option<nexus_ai::budget::TokenRates> {
        let mut rates = self.token_rates?;
        if self.provider == nexus_ai::ProviderKind::OpenAi
            && matches!(self.model.trim(), "gpt-5.4-mini" | "gpt-5.4-mini-2026-03-17")
            && rates.cached_usd_per_million.is_none() && rates.input_usd_per_million == 0.75 {
            rates.cached_usd_per_million = Some(0.075);
        }
        Some(rates)
    }

    pub fn provider(&self) -> nexus_ai::ProviderConfig {
        let mut config = nexus_ai::ProviderConfig::new(self.provider, self.base_url.clone(), self.model.trim().to_string());
        config.openai_enabled = self.openai_enabled;
        config.openai_text_only = self.openai_text_only;
        config.confirmed_tool_support = self.confirmed_tool_support;
        let Ok(destination) = self.destination() else { return config };
        let Some(saved) = self.saved_credential(&destination) else { return config };
        config.with_credential(destination, crate::secrets::open(&saved.sealed))
    }

    pub fn is_ready(&self) -> bool {
        let cfg = self.provider();
        cfg.is_ready() && crate::assistant::model_service_allowed(crate::launch::local_only(), &cfg)
    }

    pub fn credential_generation(&self) -> u64 {
        self.credential_generation
    }

    pub fn credential_status(&self, destination: &nexus_ai::Destination) -> crate::secrets::CredentialStatus {
        crate::secrets::status(self.saved_credential(destination).map_or("", |c| c.sealed.as_str()))
    }

    pub fn legacy_credential_status(&self) -> crate::secrets::CredentialStatus {
        crate::secrets::status(&self.api_key)
    }

    pub fn bind(&mut self, input: &str) -> Result<(), String> {
        let destination = self.destination().map_err(|e| e.to_string())?;
        let key = input.trim();
        if key.is_empty() {
            return Err("Enter a key for this destination.".into());
        }
        let sealed = crate::secrets::seal(key).map_err(str::to_owned)?;
        self.credentials.retain(|c| c.destination != destination);
        self.credentials.push(SavedCredential { destination, sealed });
        self.credential_generation = self.credential_generation.wrapping_add(1);
        Ok(())
    }

    pub fn rebind_legacy(&mut self) -> Result<(), String> {
        if self.provider == nexus_ai::ProviderKind::OpenAi {
            return Err("Enter a dedicated key for OpenAI Responses.".into());
        }
        let old = crate::secrets::open(&self.api_key);
        if old.trim().is_empty() {
            return Err("The previous key could not be read. Enter a new key for this destination.".into());
        }
        self.bind(&old)?;
        self.api_key.clear();
        Ok(())
    }

    pub fn remove_credential(&mut self) {
        if let Ok(destination) = self.destination() {
            self.credentials.retain(|c| c.destination != destination);
            self.credential_generation = self.credential_generation.wrapping_add(1);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WishItem {
    pub label: String,
    pub blueprint: String,
    pub module: String,
    pub from: u8,
    pub to: u8,
    /// The same rolls at every grade, as items were planned before each grade had its own; read for those. New items
    /// keep their largest grade's here, so an older Elite Nexus reading the file plans at least one module's rolls (it
    /// doesn't know about `modules`).
    pub rolls: u32,
    /// Rolls at each grade, G1 first; all 0 in items saved before each grade had its own.
    pub grade_rolls: [u32; 5],
    /// How many modules get the blueprint (four hull reinforcement packages); 0 in items saved before, meaning one.
    pub modules: u32,
    pub experimental: Option<String>,
}

impl WishItem {
    /// The most rolls an item plans at a grade: the old planner went up to 10 (a grade takes at most 5 now).
    const MOST_ROLLS: u32 = 10;

    /// The rolls planned at each grade, G1 first, each from 1 to 10 (a hand-edited file may say anything).
    pub fn rolls_by_grade(&self) -> [u32; 5] {
        let rolls = if self.grade_rolls.iter().any(|&n| n > 0) { self.grade_rolls } else { [self.rolls; 5] };
        rolls.map(|n| n.clamp(1, Self::MOST_ROLLS))
    }

    /// How many modules get it, from 1 to the planner's most.
    pub fn module_count(&self) -> u32 {
        self.modules.clamp(1, crate::pages::engineering::MAX_MODULES)
    }
}

/// "Tell me when …": a market rule checked against every live market update.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PriceWatch {
    /// Display name or symbol (`Tritium`, `lowtemperaturediamond`).
    pub commodity: String,
    /// true: a station pays at least `price` (for selling); false: sells for at most `price`.
    pub sell: bool,
    pub price: i64,
    /// From the current position; 0 = anywhere.
    pub max_ly: f64,
    pub min_pad: Option<char>,
    pub carriers: bool,
    /// Minimum demand (selling) or stock (buying).
    pub min_qty: i64,
    pub enabled: bool,
}

impl Default for PriceWatch {
    fn default() -> Self {
        PriceWatch { commodity: "Tritium".into(), sell: true, price: 50_000, max_ly: 50.0, min_pad: Some('L'), carriers: false, min_qty: 100, enabled: true }
    }
}

/// Website/service connections. Secrets are DPAPI-sealed (see secrets.rs).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Accounts {
    /// Contribute market/outfitting/shipyard/exploration data to EDDN (opt-in).
    pub eddn_upload: bool,
    /// Send to EDDN's /test schemas only (for verifying the setup).
    pub eddn_test_mode: bool,
    /// Receive the live EDDN market feed into the local galaxy database.
    pub eddn_listen: bool,
    pub edsm_enabled: bool,
    pub edsm_commander: String,
    pub edsm_journal_commander: String,
    pub edsm_api_key: String,
    pub inara_enabled: bool,
    #[serde(skip)]
    pub inara_profile_consent: bool,
    /// Digest of service, FID, journal source, sealed credential and sharing mode -> grant ID.
    pub sharing_grants: std::collections::BTreeMap<String,String>,
    #[serde(skip)]
    pub active_grants: [String;4],
    /// Runtime projection only. Legacy preference flags are never authority.
    #[serde(skip)]
    pub upload_consent: [bool; 4],
    pub inara_api_key: String,
    pub edastro_enabled: bool,
    /// EDDN sharing paused by the commander (the header's Pause button).
    pub eddn_paused: bool,
    /// The same pause for EDSM, Inara and EDAstro (Accounts & sync, or the header's button for all of them).
    pub edsm_paused: bool,
    pub inara_paused: bool,
    pub edastro_paused: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            dashboard: Default::default(),
            journal_dir: None,
            game_dir: None,
            support_reminder_dismissed: false,
            tts_enabled: true,
            tts_min_priority: 1,
            tts_rate: 1.0,
            tts_volume: 0.9,
            tts_engine: Default::default(),
            tts_voice: String::new(),
            toast_seconds: 7.0,
            ui_scale: 1.0,
            high_value_threshold: nexus_model::exploration::HIGH_VALUE_THRESHOLD,
            auto_copy_next_system: true,
            auto_page: false,
            auto_page_altitude_km: 150.0,
            accounts: Accounts { eddn_listen: true, ..Default::default() },
            welcomed: false,
            wishlist: Vec::new(),
            engineering: Default::default(),
            price_watches: Vec::new(),
            ai: AiSettings::default(),
            hud_themes: Vec::new(),
            market: Default::default(),
            carrier: Default::default(),
            colonisation: Default::default(),
            bgs: Default::default(),
            missions: Default::default(),
            exobio: Default::default(),
            mining: Default::default(),
            overlay: Default::default(),
            screenshots: Default::default(),
            updates: Default::default(),
        }
    }
}

/// What was wrong with settings.json at start (see [`Settings::load`]), for the banner that says so.
#[derive(Debug, Clone, Default)]
pub struct LoadProblem {
    /// What went wrong and what was kept, in plain words.
    pub what: String,
    /// Off when the file couldn't be read, or couldn't be copied aside: nothing is saved this run, so the file stays
    /// as it is.
    pub can_save: bool,
}

impl Settings {
    /// Reads settings.json; a missing file gives the defaults. A file that can't be used as it is never means a
    /// silent start from scratch (settings are saved every half minute, which would overwrite it): it's copied
    /// aside first, every setting that still reads is kept (from a file that isn't valid JSON at all, the API keys),
    /// and the problem says what happened. A file that can't even be read isn't saved over this run.
    pub fn load(dir: &Path) -> (Self, Option<LoadProblem>) {
        let path = dir.join("settings.json");
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Settings::default(), None),
            Err(e) => {
                tracing::warn!("settings.json can't be read: {e}");
                let what = format!("Praetorium couldn't read settings.json ({e}). It started with the default settings and won't save over that file this time; restart it to try again.");
                // Not a first start: no welcome.
                return (Settings { welcomed: true, ..Settings::default() }, Some(LoadProblem { what, ..Default::default() }));
            }
        };
        let text = String::from_utf8_lossy(&bytes);
        let utf8 = matches!(text, std::borrow::Cow::Borrowed(_));
        // (settings, what happened, advice for the end of the message)
        let (mut settings, mut what, advice) = match serde_json::from_str::<Settings>(&text) {
            Ok(s) if utf8 => return (s, None),
            Ok(s) => (s, "settings.json isn't UTF-8 text (an editor saved it in another encoding), so letters outside English in it may have been replaced.".to_string(), ""),
            Err(e) => {
                let location = format!("line {}, column {}", e.line(), e.column());
                match serde_json::from_str::<serde_json::Value>(&text) {
                    // Valid JSON, but some settings have the wrong type: keep all the others.
                    Ok(v) => {
                        let (s, dropped) = salvage(v);
                        let names: Vec<&str> = dropped.iter().map(String::as_str).collect();
                        let what = match names.len() {
                            0 => format!("settings.json couldn't be read ({location}), so Praetorium started with the default settings."),
                            n => format!("Some settings in settings.json couldn't be read ({location}): {} {} back at the default. Every other setting was kept.", and_list(&names), if n == 1 { "is" } else { "are" }),
                        };
                        (s, what, "")
                    }
                    // Not JSON at all, typically a folder typed in by hand with single backslashes.
                    Err(_) => {
                        let (s, recovered) = recover_keys(&text);
                        let mut what = format!("settings.json isn't valid JSON ({location}), so Praetorium started with the default settings.");
                        if !recovered.is_empty() {
                            let keys = if recovered.len() == 1 { "key was" } else { "keys were" };
                            what += &format!(" Your {} {keys} recovered from it; uploads stay off until you switch them on again under Accounts & sync.", and_list(&recovered));
                        }
                        let advice = r" If you edited it by hand: JSON needs every backslash written twice, so \\PC\Elite Dangerous is written \\\\PC\\Elite Dangerous. Settings › Journal › Browse… sets folders without editing the file.";
                        (s, what, advice)
                    }
                }
            }
        };
        if !utf8 && !what.contains("UTF-8") {
            what += " It isn't UTF-8 text either (an editor saved it in another encoding), so letters outside English in it may have been replaced.";
        }
        let copy = dir.join(format!("settings-unreadable-{}.json", nexus_journal::Timestamp::now().to_local_string("%Y%m%d-%H%M%S")));
        let can_save = match write_private(&copy, &bytes) {
            Ok(()) => {
                what += &format!(" Your file as it was is kept as {} in the data folder.", copy.file_name().map(|n| n.to_string_lossy()).unwrap_or_default());
                true
            }
            Err(e) => {
                what += &format!(" Praetorium couldn't keep a copy of it ({e}), so it won't save over it this time: changes made now aren't kept.");
                false
            }
        };
        what += advice;
        // A settings file existed, so this isn't a first start: no welcome over the banner.
        settings.welcomed = true;
        tracing::warn!(%what, "settings.json: started without some settings");
        (settings, Some(LoadProblem { what, can_save }))
    }

    /// Settings › Overlay › See-through, read before the window opens (the renderer is set up for it then). Reads the
    /// file only: a file that can't be read is dealt with when the settings load.
    pub fn overlay_see_through(dir: &Path) -> bool {
        std::fs::read(dir.join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
            .and_then(|v| v.get("overlay")?.get("see_through")?.as_bool())
            .unwrap_or(false)
    }

    /// Apply the preference only if the existing private settings write succeeds.
    pub(crate) fn save_support_reminder(&mut self, dir: &Path, dismissed: bool) -> std::io::Result<()> {
        let previous = self.support_reminder_dismissed;
        self.support_reminder_dismissed = dismissed;
        let result = self.save(dir);
        if result.is_err() {
            self.support_reminder_dismissed = previous;
        }
        result
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        let serialized = serde_json::to_string_pretty(self)
            .map_err(|_| std::io::Error::other("could not serialize settings"))?;
        let tmp = dir.join("settings.json.tmp");
        write_private(&tmp, serialized.as_bytes())?;
        std::fs::rename(&tmp, dir.join("settings.json"))
    }
}

/// Writes a settings file only this user account may read: Linux and macOS keep API keys unencrypted (no DPAPI).
/// Created that way, and a file left from before is made so too.
pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path)?;
    // The mode only applies to a new file: set it on one left from before too, before anything is written.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(bytes)
}

/// Valid JSON with some settings of the wrong type: each setting that still reads is kept, also one level into the
/// groups (`accounts`, `ai`, …). Returns the names of those that fell back to their defaults.
fn salvage(v: serde_json::Value) -> (Settings, Vec<String>) {
    use serde_json::Value;
    let reads = |v: &Value| serde_json::from_value::<Settings>(v.clone()).is_ok();
    let mut good = serde_json::to_value(Settings::default()).unwrap_or(Value::Null);
    let mut dropped = Vec::new();
    if let (Value::Object(fields), true) = (v, good.is_object()) {
        for (k, val) in fields {
            let mut trial = good.clone();
            trial[k.as_str()] = val.clone();
            if reads(&trial) {
                good = trial;
                continue;
            }
            match (val, good[k.as_str()].is_object()) {
                (Value::Object(inner), true) => {
                    for (ik, ival) in inner {
                        let mut trial = good.clone();
                        trial[k.as_str()][ik.as_str()] = ival;
                        if reads(&trial) {
                            good = trial;
                        } else {
                            dropped.push(format!("{k}.{ik}"));
                        }
                    }
                }
                _ => dropped.push(k),
            }
        }
    }
    // The Ask key only with its service: if that fell back to the default, the key would be sent to another company.
    if dropped.iter().any(|d| d == "ai.provider" || d == "ai.base_url") && good["ai"]["api_key"].as_str().is_some_and(|k| !k.is_empty()) {
        good["ai"]["api_key"] = Value::String(String::new());
        dropped.push("ai.api_key".into());
    }
    dropped.sort();
    (serde_json::from_value(good).unwrap_or_default(), dropped)
}

/// From a file that isn't JSON: the API keys (and the EDSM commander name), found by name. Saved keys are base64
/// behind `dpapi:`/`b64:`, so a broken folder path elsewhere in the file leaves them intact. Uploads stay off (they're
/// opt-in); the keys are there when the commander switches them back on.
fn recover_keys(text: &str) -> (Settings, Vec<&'static str>) {
    let mut s = Settings::default();
    let mut found = Vec::new();
    let sealed = |name: &str| string_value(text, name).filter(|v| v.starts_with("dpapi:") || v.starts_with("b64:"));
    if let Some(k) = sealed("edsm_api_key") {
        s.accounts.edsm_api_key = k;
        found.push("EDSM");
    }
    if let Some(k) = sealed("inara_api_key") {
        s.accounts.inara_api_key = k;
        found.push("Inara");
    }
    // The Ask key only with its service: paired with the default service instead, it would be sent to another company.
    let provider = string_value(text, "provider").and_then(|p| serde_json::from_value::<nexus_ai::ProviderKind>(serde_json::Value::String(p)).ok());
    let base_url = string_value(text, "base_url").unwrap_or_default();
    if let (Some(api_key), Some(provider)) = (sealed("legacy_api_key").or_else(|| sealed("api_key")), provider)
        && (provider != nexus_ai::ProviderKind::Custom || !base_url.is_empty())
    {
        // AI agents stay off, as uploads do: the commander switches them back on.
        s.ai = AiSettings { provider, api_key, model: string_value(text, "model").unwrap_or_default(), base_url, ..AiSettings::default() };
        found.push("Ask");
    }
    if let Some(name) = string_value(text, "edsm_commander") {
        s.accounts.edsm_commander = name;
    }
    (s, found)
}

/// "A", "A and B", "A, B and C".
pub(crate) fn and_list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The value of the first `"name": "…"` in JSON text that holds no escapes.
fn string_value(text: &str, name: &str) -> Option<String> {
    let key = format!("\"{name}\"");
    let mut rest = text;
    while let Some(i) = rest.find(&key) {
        rest = &rest[i + key.len()..];
        let Some(value) = rest.trim_start().strip_prefix(':').map(str::trim_start).and_then(|r| r.strip_prefix('"')) else { continue };
        let v = &value[..value.find('"')?];
        if !v.is_empty() && !v.contains('\\') {
            return Some(v.to_string());
        }
    }
    None
}

static DATA_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub fn data_dir() -> PathBuf {
    DATA_DIR.get().expect("data directory initialized before app startup").clone()
}

/// Select the profile before any settings, database or lock can be opened.
pub fn initialize_data_dir(isolated: bool) -> std::io::Result<PathBuf> {
    let dir = if let Some(path) = std::env::var_os(crate::launch::DATA_HOME) {
        let path = PathBuf::from(path);
        let fresh = crate::launch::tracing_cockpit();
        if fresh && !path.is_absolute() {
            return Err(std::io::Error::other(
                "Cockpit tracing requires an absolute new profile path",
            ));
        }
        checked_data_dir(path, fresh)?
    } else if isolated {
        let parent = std::env::temp_dir();
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        checked_data_dir(parent.join(format!("praetorium-{}-{nonce}", std::process::id())), true)?
    } else {
        let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        ordinary_data_dir(exe_dir.as_deref(), user_data_base())?
    };
    let _ = DATA_DIR.set(dir.clone());
    Ok(dir)
}

#[cfg(windows)]
fn ordinary_data_dir(_exe_dir: Option<&Path>, user_base: Option<PathBuf>) -> std::io::Result<PathBuf> {
    let base = user_base.filter(|path| path.is_absolute()).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "LOCALAPPDATA must name an absolute directory, or set PRAETORIUM_HOME explicitly")
    })?;
    checked_data_dir(base.join(crate::identity::NAME), false)
}

#[cfg(not(windows))]
fn ordinary_data_dir(exe_dir: Option<&Path>, user_base: Option<PathBuf>) -> std::io::Result<PathBuf> {
    let portable = exe_dir.filter(|dir| !(cfg!(target_os = "macos") && in_app_bundle(dir)))
        .and_then(|dir| checked_data_dir(dir.join(crate::identity::PORTABLE_DATA), false).ok());
    match portable {
        Some(dir) => Ok(dir),
        None => checked_data_dir(user_base.unwrap_or_else(|| PathBuf::from(".")).join(crate::identity::NAME), false),
    }
}

/// Reject legacy application profile paths, including canonicalized overrides.
pub fn validate_profile_path(dir: &Path) -> std::io::Result<()> {
    if dir.components().any(|part| {
        let name = part.as_os_str().to_string_lossy();
        ["nexus-data", "EliteNexus", "Elite Nexus", "nexus-gen2-data", "EliteNexus-Gen2"]
            .iter().any(|reserved| name.eq_ignore_ascii_case(&reserved))
    }) {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "the previous application profile is reserved"));
    }
    Ok(())
}

fn checked_data_dir(path: PathBuf, scratch: bool) -> std::io::Result<PathBuf> {
    if path.as_os_str().is_empty() {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "empty application data directory"));
    }
    validate_profile_path(&path)?;
    // A new directory under a junction or symlink must not be created in an earlier profile.
    for ancestor in path.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        match ancestor.canonicalize() {
            Ok(existing) => {
                validate_profile_path(&existing)?;
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    if scratch { std::fs::create_dir(&path)?; } else { std::fs::create_dir_all(&path)?; }
    let resolved = path.canonicalize()?;
    validate_profile_path(&resolved)?;
    if !is_writable(&resolved) {
        return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "the Praetorium profile is read-only"));
    }
    Ok(resolved)
}

/// macOS: this program is the one inside an app bundle (`Elite Nexus.app`), not a bare binary.
pub fn runs_from_app_bundle() -> bool {
    std::env::current_exe().ok().and_then(|e| e.parent().map(in_app_bundle)).unwrap_or(false)
}

/// True for the folder of an executable inside a macOS app bundle: `<Name>.app/Contents/MacOS`.
fn in_app_bundle(exe_dir: &Path) -> bool {
    let named = |p: Option<&Path>, name: &str| p.and_then(Path::file_name).is_some_and(|n| n == name);
    let contents = exe_dir.parent();
    let bundle = contents.and_then(Path::parent);
    named(Some(exe_dir), "MacOS") && named(contents, "Contents") && bundle.and_then(Path::extension).is_some_and(|e| e.eq_ignore_ascii_case("app"))
}

#[cfg(windows)]
pub(crate) fn user_data_base() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}

/// `~/Library/Application Support`.
#[cfg(target_os = "macos")]
pub(crate) fn user_data_base() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library").join("Application Support"))
}

/// `$XDG_DATA_HOME`, else `~/.local/share`.
#[cfg(not(any(windows, target_os = "macos")))]
pub(crate) fn user_data_base() -> Option<PathBuf> {
    let xdg = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
    xdg.or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")))
}

/// The program runs from inside a zip file: Explorer runs it from a temporary `Temp1_EliteNexus-….zip` folder.
pub fn inside_zip(exe: &Path) -> bool {
    exe.parent().is_some_and(|d| {
        d.components().any(|c| {
            let name = c.as_os_str().to_string_lossy().to_ascii_lowercase();
            name.starts_with("temp") && name.ends_with(".zip")
        })
    })
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".write-test-{}", std::process::id()));
    let Ok(file) = std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) else { return false };
    drop(file);
    let _ = std::fs::remove_file(probe);
    true
}

#[cfg(test)]
mod tests {
    #[test]
    fn design_02a_r6_zoom_round_trips_without_migration() {
        let dir = Dir::new("r6-zoom");
        std::fs::write(dir.0.join("settings.json"), "{}").unwrap();
        let (mut settings, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert_eq!(settings.ui_scale, 1.0);
        for zoom in [0.9, 0.8, 1.13, 1.75, 1.0] {
            settings.ui_scale = zoom;
            settings.save(&dir.0).unwrap();
            let (saved, problem) = Settings::load(&dir.0);
            assert!(problem.is_none());
            assert_eq!(saved.ui_scale, zoom);
        }
    }

    #[test]
    fn support_reminder_preference_survives_reload_and_failed_writes() {
        let dir = Dir::new("support-reminder");
        std::fs::write(dir.0.join("settings.json"), "{}").unwrap();
        let (mut settings, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert!(!settings.support_reminder_dismissed);

        let temp = dir.0.join("settings.json.tmp");
        std::fs::create_dir(&temp).unwrap();
        assert!(settings.save_support_reminder(&dir.0, true).is_err());
        assert!(!settings.support_reminder_dismissed);
        assert!(!Settings::load(&dir.0).0.support_reminder_dismissed);

        std::fs::remove_dir(&temp).unwrap();
        settings.save_support_reminder(&dir.0, true).unwrap();
        let (mut restarted, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert!(crate::support::at_start(true, false, restarted.support_reminder_dismissed, None).is_none());
        assert!(crate::support::at_start(false, false, false, None).is_none());

        std::fs::create_dir(&temp).unwrap();
        assert!(restarted.save_support_reminder(&dir.0, false).is_err());
        assert!(restarted.support_reminder_dismissed);
        assert!(Settings::load(&dir.0).0.support_reminder_dismissed);
        std::fs::remove_dir(&temp).unwrap();
        restarted.save_support_reminder(&dir.0, false).unwrap();
        let (restarted, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert!(crate::support::at_start(true, false, restarted.support_reminder_dismissed, None).is_some());
    }

    #[test]
    fn save_failure_preserves_previous_settings_and_allows_retry() {
        let d = Dir::new("save-retry");
        assert!(Settings::default().save(&d.0).is_ok());
        let path = d.0.join("settings.json");
        let original = std::fs::read(&path).expect("original settings");
        let temp = d.0.join("settings.json.tmp");
        std::fs::create_dir(&temp).expect("block temporary write");
        let changed = Settings { tts_rate: 1.5, ..Default::default() };

        assert!(changed.save(&d.0).is_err());
        assert_eq!(std::fs::read(&path).expect("preserved settings"), original);

        std::fs::remove_dir(temp).expect("unblock temporary write");
        assert!(changed.save(&d.0).is_ok());
        let (loaded, problem) = Settings::load(&d.0);
        assert!(problem.is_none());
        assert_eq!(loaded.tts_rate, changed.tts_rate);
    }

    use super::*;

    #[test]
    fn praetorium_profile_resolver_refuses_both_previous_profiles() {
        let scratch = std::env::temp_dir().join(format!("gen2-profile-test-{}", std::process::id()));
        let upstream = scratch.join("nexus-data");
        std::fs::create_dir_all(&upstream).unwrap();
        let marker = upstream.join("settings.json");
        std::fs::write(&marker, "upstream fixture").unwrap();
        assert!(checked_data_dir(upstream.clone(), false).is_err());
        for name in ["Elite Nexus", "EliteNexus", "EliteNexus-Gen2", "nexus-gen2-data"] {
            assert!(checked_data_dir(scratch.join(name), false).is_err(), "accepted {name}");
        }
        #[cfg(unix)]
        {
            let alias = scratch.join("alias");
            std::os::unix::fs::symlink(&upstream, &alias).unwrap();
            assert!(checked_data_dir(alias.join("new"), false).is_err());
            assert!(!upstream.join("new").exists());
        }
        let praetorium = checked_data_dir(scratch.join(crate::identity::PORTABLE_DATA), false).unwrap();
        assert_ne!(upstream.canonicalize().unwrap(), praetorium);
        assert!(!praetorium.join("settings.json").exists());
        assert_eq!(std::fs::read_to_string(marker).unwrap(), "upstream fixture");
        let _ = std::fs::remove_dir_all(scratch);
    }

    /// A folder in the temp directory, deleted on drop.
    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Dir {
            let d = std::env::temp_dir().join(format!("nexus-settings-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&d);
            std::fs::create_dir_all(&d).expect("temp dir");
            Dir(d)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(windows)]
    #[test]
    fn ordinary_profile_is_shared_across_executable_locations() {
        let fixture = Dir::new("ordinary-locations");
        let local = fixture.0.join("Local AppData");
        let first = fixture.0.join("first install");
        let second = fixture.0.join("second install");
        let legacy = first.join(crate::identity::PORTABLE_DATA);
        std::fs::create_dir_all(&legacy).unwrap();
        std::fs::create_dir_all(&second).unwrap();
        let expected = ordinary_data_dir(Some(&first), Some(local.clone())).unwrap();
        assert_eq!(expected, local.join("Praetorium").canonicalize().unwrap());
        assert_eq!(ordinary_data_dir(Some(&second), Some(local)).unwrap(), expected);
        assert!(!second.join(crate::identity::PORTABLE_DATA).exists());
        assert!(ordinary_data_dir(Some(&first), None).is_err());
        assert!(ordinary_data_dir(Some(&first), Some(PathBuf::from("relative"))).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn ordinary_profile_upgrade_preserves_synthetic_edsm_credential() {
        let fixture = Dir::new("ordinary-upgrade");
        let old_install = fixture.0.join("old install");
        let old_profile = old_install.join(crate::identity::PORTABLE_DATA);
        let local = fixture.0.join("Local");
        std::fs::create_dir_all(&old_profile).unwrap();
        let mut old_settings = Settings::default();
        old_settings.accounts.edsm_api_key = crate::secrets::seal("synthetic-edsm").unwrap();
        assert!(old_settings.accounts.edsm_api_key.starts_with("dpapi:"));
        old_settings.save(&old_profile).unwrap();

        // Simulate the owner's approved migration by copying the settings fixture whole.
        let destination = local.join("Praetorium");
        std::fs::create_dir_all(&destination).unwrap();
        std::fs::copy(old_profile.join("settings.json"), destination.join("settings.json")).unwrap();
        let upgraded = ordinary_data_dir(Some(&fixture.0.join("new install")), Some(local)).unwrap();
        let (settings, problem) = Settings::load(&upgraded);
        assert!(problem.is_none());
        assert!(settings.accounts.edsm_api_key == old_settings.accounts.edsm_api_key);
        assert!(crate::secrets::open(&settings.accounts.edsm_api_key) == "synthetic-edsm");
        assert!(old_profile.join("settings.json").is_file());
    }

    #[test]
    fn credential_settings_file_roundtrip_preserves_destination_bindings() {
        use crate::secrets::{self, CredentialStatus};
        use nexus_ai::ProviderKind::{Claude, Custom, Gemini, Local};

        let dir = Dir::new("credential-roundtrip");
        let other_profile = Dir::new("credential-other-profile");
        let mut settings = Settings::default();
        let fixtures = [
            (Gemini, "", "fixture-gemini"),
            (Claude, "", "fixture-claude"),
            (Local, "", "fixture-local"),
            (Custom, "https://models.example.invalid/v1", "fixture-custom-v1"),
            (Custom, "https://models.example.invalid/v2", "fixture-custom-v2"),
        ];
        for (kind, address, key) in fixtures {
            settings.ai.provider = kind;
            settings.ai.base_url = address.into();
            assert_eq!(settings.ai.credential_status(&settings.ai.destination().unwrap()), CredentialStatus::Missing);
            settings.ai.bind(key).expect("protect synthetic model key");
        }
        settings.accounts.edsm_api_key = secrets::seal("fixture-edsm").expect("protect synthetic EDSM key");
        settings.accounts.inara_api_key = secrets::seal("fixture-inara").expect("protect synthetic Inara key");
        settings.save(&dir.0).expect("persist fixture");
        let file = std::fs::read_to_string(dir.0.join("settings.json")).expect("read persisted fixture");
        assert!(!file.contains("fixture-"));

        let (mut restored, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert!(secrets::open(&restored.accounts.edsm_api_key) == "fixture-edsm");
        assert!(secrets::open(&restored.accounts.inara_api_key) == "fixture-inara");
        #[cfg(windows)]
        {
            assert!(restored.accounts.edsm_api_key.starts_with("dpapi:"));
            assert!(restored.accounts.inara_api_key.starts_with("dpapi:"));
        }

        // Persist a switch to an unbound address, then revisit the original bindings.
        restored.ai.base_url = "https://models.example.invalid/v3".into();
        assert!(!restored.ai.provider().has_credential());
        restored.save(&dir.0).expect("persist endpoint switch");
        let (mut restored, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert!(!restored.ai.provider().has_credential());
        for (kind, address, key) in fixtures {
            restored.ai.provider = kind;
            restored.ai.base_url = if kind == Custom { format!("{address}/") } else { address.into() };
            let destination = restored.ai.destination().unwrap();
            let saved = restored.ai.saved_credential(&destination).expect("destination retained");
            assert!(secrets::open(&saved.sealed) == key);
            assert!(matches!(restored.ai.credential_status(&destination), CredentialStatus::Readable(_)));
            assert!(restored.ai.provider().has_credential());
            #[cfg(windows)]
            assert!(saved.sealed.starts_with("dpapi:"));
        }
        let (separate, _) = Settings::load(&other_profile.0);
        assert!(!separate.ai.provider().has_credential());
        assert!(separate.accounts.edsm_api_key.is_empty());
        assert!(separate.accounts.inara_api_key.is_empty());
    }

    #[test]
    fn unreadable_credentials_survive_settings_file_reload_and_save() {
        use crate::secrets::{self, CredentialStatus};

        let dir = Dir::new("credential-unreadable");
        let mut settings = Settings::default();
        let destination = settings.ai.destination().unwrap();
        let invalid = "dpapi:AAAA";
        settings.ai.credentials.push(SavedCredential { destination: destination.clone(), sealed: invalid.into() });
        settings.ai.api_key = invalid.into();
        settings.accounts.edsm_api_key = "b64:!".into();
        settings.accounts.inara_api_key = invalid.into();
        settings.save(&dir.0).expect("persist unreadable fixture");
        let (mut restored, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert_eq!(restored.ai.credential_status(&destination), CredentialStatus::Unreadable);
        assert_eq!(restored.ai.legacy_credential_status(), CredentialStatus::Unreadable);
        assert!(!restored.ai.provider().has_credential());
        assert!(restored.ai.rebind_legacy().is_err());
        assert_eq!(secrets::status(&restored.accounts.edsm_api_key), CredentialStatus::Unreadable);
        assert_eq!(secrets::status(&restored.accounts.inara_api_key), CredentialStatus::Unreadable);
        restored.save(&dir.0).expect("resave unreadable fixture");
        let (mut restored, problem) = Settings::load(&dir.0);
        assert!(problem.is_none());
        assert!(restored.ai.saved_credential(&destination).unwrap().sealed == invalid);
        assert!(restored.ai.api_key == invalid);
        assert!(restored.accounts.edsm_api_key == "b64:!");
        assert!(restored.accounts.inara_api_key == invalid);
        restored.ai.remove_credential();
        assert_eq!(restored.ai.credential_status(&destination), CredentialStatus::Missing);
        assert_eq!(restored.ai.legacy_credential_status(), CredentialStatus::Unreadable);
    }

    /// The Frontier Forums case: a network folder typed in by hand with single backslashes, which JSON can't read.
    const HAND_EDITED: &str = r#"{
  "journal_dir": "\\192.168.1.50\Elite Dangerous",
  "tts_rate": 1.2,
  "accounts": {
    "edsm_enabled": true,
    "edsm_commander": "Chequers",
    "edsm_api_key": "dpapi:AQAAANCMnd8BFdERjHoAwE/Cl+s=",
    "inara_api_key": "dpapi:AAAA+/09"
  },
  "ai": { "provider": "Claude", "api_key": "b64:QUJD" }
}"#;

    fn kept_copies(d: &Dir) -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&d.0).expect("dir").filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.to_string_lossy().contains("settings-unreadable-")).collect();
        v.sort();
        v
    }

    #[test]
    fn unreadable_file_keeps_the_keys() {
        let d = Dir::new("keys");
        std::fs::write(d.0.join("settings.json"), HAND_EDITED).expect("write");
        let (s, problem) = Settings::load(&d.0);
        assert_eq!(s.accounts.edsm_api_key, "dpapi:AQAAANCMnd8BFdERjHoAwE/Cl+s=");
        assert_eq!(s.accounts.inara_api_key, "dpapi:AAAA+/09");
        assert_eq!(s.ai.api_key, "b64:QUJD");
        assert_eq!(s.ai.provider, nexus_ai::ProviderKind::Claude, "the key comes back with its service");
        assert_eq!(s.accounts.edsm_commander, "Chequers");
        // Uploads are opt-in: the keys come back, the switches don't.
        assert!(!s.accounts.edsm_enabled);
        assert_eq!(s.journal_dir, None);
        assert!(s.welcomed, "not a first start");
        let p = problem.expect("a problem to show");
        assert!(p.what.contains("Your EDSM, Inara and Ask keys were recovered"), "{}", p.what);
        assert!(p.what.contains("line 2"), "says where: {}", p.what);
        assert!(p.can_save);
        // The file as it was is kept, the message names the copy, and a later save doesn't touch it.
        let kept = kept_copies(&d);
        assert_eq!(kept.len(), 1);
        // It holds the keys: only this user account may read it, like settings.json.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&kept[0]).expect("copy").permissions().mode() & 0o777, 0o600);
        }
        assert!(p.what.contains(&*kept[0].file_name().expect("name").to_string_lossy()), "{}", p.what);
        s.save(&d.0).expect("save settings");
        assert_eq!(std::fs::read_to_string(&kept[0]).expect("copy"), HAND_EDITED);
        assert!(Settings::load(&d.0).1.is_none(), "the saved file reads");
    }

    #[test]
    fn settings_diagnostics_contain_locations_not_credential_values() {
        let d = Dir::new("redact");
        std::fs::write(d.0.join("settings.json"), r#"{"ai":{"provider":"private-diagnostic-marker"}}"#).unwrap();
        let (_, problem) = Settings::load(&d.0);
        let message = problem.expect("invalid setting").what;
        assert!(message.contains("line 1"));
        assert!(!message.contains("private-diagnostic-marker"));
    }

    #[test]
    fn the_ask_key_only_comes_back_with_its_service() {
        let d = Dir::new("ask");
        // Not JSON, and the service can't be read: the key isn't paired with the default service.
        std::fs::write(d.0.join("settings.json"), r#"{ "journal_dir": "\\PC\Elite", "ai": { "provider": 3, "api_key": "b64:QUJD" } }"#).expect("write");
        let (s, problem) = Settings::load(&d.0);
        assert!(s.ai.api_key.is_empty());
        assert!(!problem.expect("a problem").what.contains("Ask"));
        // Valid JSON with a service that doesn't read: same.
        std::fs::write(d.0.join("settings.json"), r#"{ "ai": { "provider": "claude-3", "api_key": "b64:QUJD" }, "tts_rate": 1.5 }"#).expect("write");
        let (s, problem) = Settings::load(&d.0);
        assert!(s.ai.api_key.is_empty());
        assert_eq!(s.tts_rate, 1.5);
        assert!(problem.expect("a problem").what.contains("ai.api_key and ai.provider are back at the default"));
    }

    #[test]
    fn a_bad_setting_falls_back_alone() {
        let d = Dir::new("field");
        let text = r#"{ "journal_dir": "D:\\Journals", "tts_rate": "fast", "welcomed": true,
            "accounts": { "edsm_enabled": "yes", "edsm_api_key": "dpapi:QQ==", "eddn_listen": false } }"#;
        std::fs::write(d.0.join("settings.json"), text).expect("write");
        let (s, problem) = Settings::load(&d.0);
        assert_eq!(s.journal_dir, Some(PathBuf::from(r"D:\Journals")));
        assert!(s.welcomed);
        assert_eq!(s.tts_rate, Settings::default().tts_rate);
        assert_eq!(s.accounts.edsm_api_key, "dpapi:QQ==");
        assert!(!s.accounts.edsm_enabled);
        assert!(!s.accounts.eddn_listen);
        let p = problem.expect("a problem to show");
        assert!(p.what.contains("accounts.edsm_enabled and tts_rate are back at the default"), "{}", p.what);
        assert!(p.can_save);
        assert_eq!(kept_copies(&d).len(), 1);
    }

    #[test]
    fn not_utf8_is_kept_and_said() {
        let d = Dir::new("ansi");
        std::fs::write(d.0.join("settings.json"), b"{ \"tts_rate\": 1.5, \"edsm_commander\": \"\xdcmit\" }").expect("write");
        let (s, problem) = Settings::load(&d.0);
        assert_eq!(s.tts_rate, 1.5);
        assert!(problem.expect("a problem to show").what.contains("UTF-8"));
        assert_eq!(kept_copies(&d).len(), 1);
        // Not UTF-8 and a bad setting: both are said.
        std::fs::write(d.0.join("settings.json"), b"{ \"tts_rate\": \"fast\", \"edsm_commander\": \"\xdcmit\" }").expect("write");
        let what = Settings::load(&d.0).1.expect("a problem to show").what;
        assert!(what.contains("tts_rate is back at the default") && what.contains("UTF-8"), "{what}");
    }

    #[test]
    fn missing_file_is_a_first_start() {
        let d = Dir::new("missing");
        let (s, problem) = Settings::load(&d.0);
        assert!(problem.is_none());
        assert!(!s.welcomed);
    }

    #[test]
    fn a_file_that_cant_be_read_isnt_saved_over() {
        let d = Dir::new("locked");
        // A folder in its place can't be read on any system.
        std::fs::create_dir(d.0.join("settings.json")).expect("dir");
        let (_, problem) = Settings::load(&d.0);
        assert!(!problem.expect("a problem to show").can_save);
        assert!(kept_copies(&d).is_empty());
    }

    #[test]
    fn running_from_a_zip() {
        assert!(inside_zip(Path::new("/tmp/Temp1_EliteNexus-v0.6.0-windows-x64.zip/EliteNexus-v0.6.0-windows-x64/EliteNexus.exe")));
        assert!(!inside_zip(Path::new("/games/EliteNexus/EliteNexus.exe")));
        assert!(!inside_zip(Path::new("/games/zip/EliteNexus.zip.exe")), "only folders count");
        // Unzipped into a folder named after the zip: fine.
        assert!(!inside_zip(Path::new("/games/EliteNexus-v0.6.1-windows-x64.zip/EliteNexus.exe")));
    }

    #[test]
    fn round_trip() {
        let d = Dir::new("round");
        let mut s = Settings { journal_dir: Some(PathBuf::from(r"\\192.168.1.50\Elite Dangerous")), tts_rate: 1.25, ..Default::default() };
        s.accounts.inara_api_key = "dpapi:AAAA".into();
        s.save(&d.0).expect("save settings");
        let (back, problem) = Settings::load(&d.0);
        assert!(problem.is_none());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(d.0.join("settings.json")).expect("saved").permissions().mode() & 0o777, 0o600);
        }
        assert_eq!(back.journal_dir, s.journal_dir);
        assert_eq!(back.tts_rate, 1.25);
        assert_eq!(back.accounts.inara_api_key, "dpapi:AAAA");
        assert!(kept_copies(&d).is_empty());
    }

    /// A file saved while Inara's Developer mode existed (0.7.3-beta.2 and before) still reads whole, with nothing to
    /// report.
    #[test]
    fn a_setting_that_was_removed_is_ignored() {
        let d = Dir::new("removed");
        std::fs::write(d.0.join("settings.json"), r#"{ "tts_rate": 1.2, "accounts": { "inara_enabled": true, "inara_api_key": "dpapi:AAAA", "inara_dev_mode": true } }"#).expect("write");
        let (s, problem) = Settings::load(&d.0);
        assert!(problem.is_none(), "{:?}", problem.map(|p| p.what));
        assert!(s.accounts.inara_enabled);
        assert_eq!((s.accounts.inara_api_key.as_str(), s.tts_rate), ("dpapi:AAAA", 1.2));
        s.save(&d.0).expect("save settings");
        let text = std::fs::read_to_string(d.0.join("settings.json")).expect("saved");
        assert!(!text.contains("inara_dev_mode"), "dropped on the next save");
    }

    /// The BGS tick hour survives a restart (it used to go back to 13:00 UTC); older files without it get the default.
    #[test]
    fn bgs_tick_hour_is_kept() {
        let d = Dir::new("bgs");
        let s = Settings { bgs: crate::pages::bgs::BgsPrefs { period: crate::pages::bgs::Period::Week, tick_hour_utc: 16 }, ..Default::default() };
        s.save(&d.0).expect("save settings");
        let (back, problem) = Settings::load(&d.0);
        assert!(problem.is_none());
        assert_eq!(back.bgs, s.bgs);
        std::fs::write(d.0.join("settings.json"), r#"{ "tts_rate": 1.2 }"#).expect("write");
        assert_eq!(Settings::load(&d.0).0.bgs, crate::pages::bgs::BgsPrefs::default());
    }

    /// A cleared mission history stays cleared after a restart: the history is read from the journals again at every
    /// start, so settings.json keeps how far it was cleared. Files saved before have nothing cleared.
    #[test]
    fn cleared_mission_history_is_kept() {
        let d = Dir::new("missions");
        let mut s = Settings::default();
        s.missions.cleared.insert("F1234567".into(), nexus_journal::Timestamp::parse("2026-11-05T14:30:05Z").expect("time"));
        s.save(&d.0).expect("save settings");
        let text = std::fs::read_to_string(d.0.join("settings.json")).expect("saved");
        assert!(text.contains(r#""F1234567": "2026-11-05T14:30:05Z""#), "{text}");
        let (back, problem) = Settings::load(&d.0);
        assert!(problem.is_none());
        assert_eq!(back.missions, s.missions);
        std::fs::write(d.0.join("settings.json"), r#"{ "tts_rate": 1.2 }"#).expect("write");
        assert!(Settings::load(&d.0).0.missions.cleared.is_empty());
    }

    /// A cleared unsold exobiology list stays cleared after a restart: the list is rebuilt from the journals at every
    /// start, so settings.json keeps how far it was cleared, for the model to start with. Files saved before have
    /// nothing cleared.
    #[test]
    fn cleared_unsold_exobiology_is_kept() {
        let d = Dir::new("exobio");
        let mut s = Settings::default();
        let t = |iso: &str| nexus_journal::Timestamp::parse(iso).expect("time");
        s.exobio.clear("F1234567", t("2026-11-12T13:39:15Z"));
        // A Clear never goes back to an earlier time; another commander's is their own.
        s.exobio.clear("F1234567", t("2026-11-01T00:00:00Z"));
        s.exobio.clear("Legacy", t("2026-10-01T00:00:00Z"));
        s.save(&d.0).expect("save settings");
        let text = std::fs::read_to_string(d.0.join("settings.json")).expect("saved");
        assert!(text.contains(r#""F1234567": "2026-11-12T13:39:15Z""#), "{text}");
        let (back, problem) = Settings::load(&d.0);
        assert!(problem.is_none());
        assert_eq!(back.exobio, s.exobio);
        assert_eq!(back.exobio.cleared.get("Legacy"), Some(&t("2026-10-01T00:00:00Z")));
        std::fs::write(d.0.join("settings.json"), r#"{ "tts_rate": 1.2 }"#).expect("write");
        assert!(Settings::load(&d.0).0.exobio.cleared.is_empty());
    }

    /// The speech engine and voice survive a restart; older files speak through Windows speech in its default voice,
    /// and an engine that doesn't read falls back alone.
    #[test]
    fn speech_engine_and_voice_are_kept() {
        use crate::tts::EngineKind;
        let d = Dir::new("voice");
        let s = Settings { tts_engine: EngineKind::Sapi, tts_voice: r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Speech\Voices\Tokens\TTS_MS_EN-US_ZIRA_11.0".into(), ..Default::default() };
        s.save(&d.0).expect("save settings");
        let text = std::fs::read_to_string(d.0.join("settings.json")).expect("saved");
        assert!(text.contains(r#""tts_engine": "sapi""#), "{text}");
        let (back, problem) = Settings::load(&d.0);
        assert!(problem.is_none());
        assert_eq!((back.tts_engine, back.tts_voice), (EngineKind::Sapi, s.tts_voice));
        std::fs::write(d.0.join("settings.json"), r#"{ "tts_rate": 1.2 }"#).expect("write");
        let back = Settings::load(&d.0).0;
        assert_eq!((back.tts_engine, back.tts_voice.as_str()), (EngineKind::WinRt, ""));
        std::fs::write(d.0.join("settings.json"), r#"{ "tts_engine": "festival", "tts_rate": 1.2 }"#).expect("write");
        let (back, problem) = Settings::load(&d.0);
        assert_eq!((back.tts_engine, back.tts_rate), (EngineKind::WinRt, 1.2));
        assert!(problem.expect("a problem to show").what.contains("tts_engine is back at the default"));
    }

    #[test]
    fn knows_a_macos_app_bundle() {
        assert!(in_app_bundle(Path::new("/Applications/Elite Nexus.app/Contents/MacOS")));
        assert!(in_app_bundle(Path::new("/Users/cmdr/Applications/EliteNexus.APP/Contents/MacOS")));
        assert!(!in_app_bundle(Path::new("/Users/cmdr/Desktop/EliteNexus-v0.5.0-macos-arm64")));
        assert!(!in_app_bundle(Path::new("/Users/cmdr/MacOS")));
        assert!(!in_app_bundle(Path::new("/Users/cmdr/Contents/MacOS")));
    }
}

// A malformed display preference must never put account settings into recovery.
fn read_display<'de, D: serde::Deserializer<'de>>(d: D) -> Result<crate::pages::dashboard::Preferences, D::Error> {
    let value = serde_json::Value::deserialize(d)?;
    let mut display = serde_json::from_value::<crate::pages::dashboard::Preferences>(value).unwrap_or_default();
    let mut unique = Vec::new();
    for page in display.favorites {
        if !unique.contains(&page) { unique.push(page); }
    }
    display.favorites = unique;
    Ok(display)
}
