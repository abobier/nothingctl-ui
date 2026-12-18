use std::env;
use std::fs;
use std::path::PathBuf;

use crate::backend::FeedbackMessage;
use crate::model::DeviceKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Fr,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::Fr, Language::En];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Fr => "fr",
            Self::En => "en",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Fr => "FR",
            Self::En => "EN",
        }
    }

    pub fn from_code(raw: &str) -> Option<Self> {
        let normalized = raw.trim().to_ascii_lowercase();
        if normalized.is_empty() || normalized == "c" || normalized == "posix" {
            return None;
        }
        let primary = normalized
            .split(['_', '-', '.'])
            .next()
            .unwrap_or_default();
        match primary {
            "fr" => Some(Self::Fr),
            "en" => Some(Self::En),
            _ => None,
        }
    }

    pub fn detect_system() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = env::var(var)
                && let Some(lang) = Self::from_code(&val)
            {
                return lang;
            }
        }
        Self::En
    }

    pub fn resolve_initial(cli_lang: Option<Self>) -> Self {
        cli_lang
            .or_else(load_saved_language)
            .unwrap_or_else(Self::detect_system)
    }

    pub const fn strings(self) -> &'static Strings {
        match self {
            Self::Fr => &FR,
            Self::En => &EN,
        }
    }

    pub fn device_kind(self, kind: &DeviceKind) -> String {
        let s = self.strings();
        match kind {
            DeviceKind::Earbuds => s.kind_earbuds.to_string(),
            DeviceKind::Headphone => s.kind_headphone.to_string(),
            DeviceKind::Neckband => s.kind_neckband.to_string(),
            DeviceKind::Unknown(other) if !other.is_empty() => title_case(other),
            DeviceKind::Unknown(_) => s.kind_unknown.to_string(),
        }
    }

    pub fn anc_mode_label(self, mode: &str) -> String {
        let s = self.strings();
        match mode.trim().to_ascii_lowercase().as_str() {
            "off" => s.anc_off.to_string(),
            "transparency" => s.anc_transparency.to_string(),
            "low" => s.anc_low.to_string(),
            "mid" => s.anc_mid.to_string(),
            "high" => s.anc_high.to_string(),
            "adaptive" => s.anc_adaptive.to_string(),
            "nc" => s.anc_on.to_string(),
            other if !other.is_empty() => other.to_uppercase(),
            _ => String::new(),
        }
    }

    pub fn eq_preset_label(self, preset: &str) -> String {
        let normalized = preset.trim().to_ascii_lowercase();
        match self {
            Self::Fr => match normalized.as_str() {
                "balanced" => "Équilibré".to_string(),
                "voice" => "Voix".to_string(),
                "treble" => "Aigus".to_string(),
                "bass" => "Basses".to_string(),
                "custom" => "Personnalisé".to_string(),
                "advanced" => "Avancé".to_string(),
                "dirac" => "Dirac".to_string(),
                "rock" => "Rock".to_string(),
                "electronic" => "Électro".to_string(),
                "pop" => "Pop".to_string(),
                "vocals" => "Chant".to_string(),
                "classical" => "Classique".to_string(),
                _ => title_case(preset),
            },
            Self::En => title_case(preset),
        }
    }

    pub fn spatial_mode_label(self, mode: &str) -> String {
        let normalized = mode.trim().to_ascii_lowercase();
        match self {
            Self::Fr => match normalized.as_str() {
                "off" => "Désactivé".to_string(),
                "fixed" => "Fixe".to_string(),
                "concert" => "Concert".to_string(),
                "theatre" => "Cinéma".to_string(),
                _ => title_case(mode),
            },
            Self::En => title_case(mode),
        }
    }

    pub fn mic_mode_label(self, mode: &str) -> String {
        let normalized = mode.trim().to_ascii_lowercase();
        match self {
            Self::Fr => match normalized.as_str() {
                "standard" => "Standard".to_string(),
                "clear-voice" | "clear_voice" => "Voix claire".to_string(),
                "voice-focus" | "voice_focus" => "Focus voix".to_string(),
                _ => title_case(mode),
            },
            Self::En => title_case(mode),
        }
    }

    pub fn leakage_label(self, raw: &str) -> String {
        let normalized = raw.trim().to_ascii_lowercase();
        match self {
            Self::Fr => match normalized.as_str() {
                "good" => "Bon".to_string(),
                "poor" | "bad" => "Insuffisant".to_string(),
                "fair" | "ok" => "Correct".to_string(),
                _ => title_case(raw),
            },
            Self::En => title_case(raw),
        }
    }

    pub fn bass_level_label(self, level: u8) -> String {
        match self {
            Self::Fr => format!("NIV {level}"),
            Self::En => format!("LVL {level}"),
        }
    }

    pub fn disconnected_detail(self, reason: &str) -> String {
        format!("{reason}. {}", self.strings().disconnected_hint_suffix)
    }

    pub fn feedback_text(self, fb: &FeedbackMessage) -> String {
        match (self, fb) {
            (Self::Fr, FeedbackMessage::DemoActive) => {
                "Mode démo actif — matériel simulé".to_string()
            }
            (Self::En, FeedbackMessage::DemoActive) => {
                "Demo mode active — simulated hardware".to_string()
            }
            (Self::Fr, FeedbackMessage::BinaryNotFound) => {
                "Binaire nothingctl introuvable dans PATH ou ~/.cargo/bin".to_string()
            }
            (Self::En, FeedbackMessage::BinaryNotFound) => {
                "nothingctl binary not found in PATH or ~/.cargo/bin".to_string()
            }
            (_, FeedbackMessage::WatchAck(cmd)) => {
                if cmd.is_empty() {
                    "ack".to_string()
                } else {
                    format!("ack: {cmd}")
                }
            }
            (_, FeedbackMessage::WatchError(msg)) => msg.clone(),
            (Self::Fr, FeedbackMessage::DemoCommand(cmd)) => format!("démo : {cmd}"),
            (Self::En, FeedbackMessage::DemoCommand(cmd)) => format!("demo: {cmd}"),
            (_, FeedbackMessage::SetCommandOk(cmd)) => format!("set: {cmd}"),
            (Self::Fr, FeedbackMessage::SetCommandFailed(detail)) => {
                format!("Échec de la commande : {detail}")
            }
            (Self::En, FeedbackMessage::SetCommandFailed(detail)) => {
                format!("Command failed: {detail}")
            }
            (Self::Fr, FeedbackMessage::BinaryUnavailable) => {
                "Binaire nothingctl indisponible".to_string()
            }
            (Self::En, FeedbackMessage::BinaryUnavailable) => {
                "nothingctl binary not available".to_string()
            }
            (Self::Fr, FeedbackMessage::InvokeFailed(err)) => {
                format!("Échec du lancement de nothingctl : {err}")
            }
            (Self::En, FeedbackMessage::InvokeFailed(err)) => {
                format!("Failed to invoke nothingctl: {err}")
            }
            (Self::Fr, FeedbackMessage::SwitchedDevice(name)) => {
                format!("Appareil sélectionné : {name}")
            }
            (Self::En, FeedbackMessage::SwitchedDevice(name)) => {
                format!("Switched to {name}")
            }
            (Self::Fr, FeedbackMessage::RetryingConnection { attempt, max }) => {
                format!("Nouvelle tentative de connexion ({attempt}/{max})...")
            }
            (Self::En, FeedbackMessage::RetryingConnection { attempt, max }) => {
                format!("Retrying connection ({attempt}/{max})...")
            }
            (Self::Fr, FeedbackMessage::CommandQueued(cmd)) => {
                format!("En attente de connexion : {cmd}")
            }
            (Self::En, FeedbackMessage::CommandQueued(cmd)) => {
                format!("Queued until connected: {cmd}")
            }
        }
    }
}

fn config_file_path() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("nothingctl-ui").join("lang"))
}

pub fn load_saved_language() -> Option<Language> {
    let path = config_file_path()?;
    let contents = fs::read_to_string(path).ok()?;
    Language::from_code(&contents)
}

pub fn save_language(lang: Language) {
    let Some(path) = config_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, lang.code());
}

pub fn title_case(raw: &str) -> String {
    raw.split(['-', '_'])
        .filter(|s| !s.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => {
                    let mut out = first.to_uppercase().to_string();
                    out.push_str(chars.as_str());
                    out
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub struct Strings {
    pub connecting: &'static str,
    pub binary_not_found_short: &'static str,
    pub demo_mode: &'static str,
    pub connected: &'static str,
    pub mode_live: &'static str,
    pub mode_demo: &'static str,
    pub refresh: &'static str,

    pub binary_not_found_title: &'static str,
    pub binary_not_found_install_hint: &'static str,
    pub try_demo_mode: &'static str,
    pub retry: &'static str,
    pub disconnected_title: &'static str,
    pub disconnected_hint_suffix: &'static str,
    pub reconnect: &'static str,
    pub switch_to_demo: &'static str,
    pub waiting_watch_snapshot: &'static str,

    pub section_battery: &'static str,
    pub battery_single: &'static str,
    pub battery_left: &'static str,
    pub battery_right: &'static str,
    pub battery_case: &'static str,
    pub battery_charging_badge: &'static str,
    pub kind_earbuds: &'static str,
    pub kind_headphone: &'static str,
    pub kind_neckband: &'static str,
    pub kind_unknown: &'static str,

    pub section_noise_control: &'static str,
    pub anc_off: &'static str,
    pub anc_transparency: &'static str,
    pub anc_on: &'static str,
    pub anc_low: &'static str,
    pub anc_mid: &'static str,
    pub anc_high: &'static str,
    pub anc_adaptive: &'static str,

    pub section_equalizer: &'static str,
    pub eq_reset: &'static str,
    pub eq_custom_subtitle: &'static str,
    pub band_bass: &'static str,
    pub band_mid: &'static str,
    pub band_treble: &'static str,

    pub section_audio_enhancements: &'static str,
    pub ultra_bass: &'static str,
    pub off_pill: &'static str,
    pub spatial_audio: &'static str,

    pub section_device_controls: &'static str,
    pub low_latency_title: &'static str,
    pub low_latency_desc: &'static str,
    pub in_ear_title: &'static str,
    pub in_ear_desc: &'static str,
    pub personal_sound_title: &'static str,
    pub personal_sound_desc: &'static str,
    pub mic_mode_label: &'static str,
    pub ear_tip_seal: &'static str,

    pub footer_connected: &'static str,
    pub footer_demo: &'static str,
    pub footer_connecting: &'static str,
    pub footer_binary_missing: &'static str,
    pub footer_disconnected: &'static str,

    pub cli_help: &'static str,
}

pub const EN: Strings = Strings {
    connecting: "Connecting to nothingctl...",
    binary_not_found_short: "nothingctl CLI not found",
    demo_mode: "Demo Mode",
    connected: "Connected",
    mode_live: "LIVE",
    mode_demo: "DEMO",
    refresh: "Refresh",

    binary_not_found_title: "nothingctl binary not found",
    binary_not_found_install_hint:
        "Install it with: cargo install --git https://github.com/FormalSnake/nothingctl",
    try_demo_mode: "Try Demo Mode",
    retry: "Retry",
    disconnected_title: "Device disconnected",
    disconnected_hint_suffix:
        "Ensure your Nothing/CMF device is paired and connected via Bluetooth.",
    reconnect: "Reconnect",
    switch_to_demo: "Switch to Demo",
    waiting_watch_snapshot: "Waiting for Bluetooth RFCOMM snapshot from nothingctl watch...",

    section_battery: "Battery",
    battery_single: "BATTERY",
    battery_left: "LEFT",
    battery_right: "RIGHT",
    battery_case: "CASE",
    battery_charging_badge: "CHG",
    kind_earbuds: "Earbuds",
    kind_headphone: "Headphone",
    kind_neckband: "Neckband",
    kind_unknown: "Audio Device",

    section_noise_control: "Noise Control",
    anc_off: "OFF",
    anc_transparency: "TRANSPARENCY",
    anc_on: "ANC",
    anc_low: "LOW",
    anc_mid: "MID",
    anc_high: "HIGH",
    anc_adaptive: "ADAPTIVE",

    section_equalizer: "Equalizer",
    eq_reset: "RESET",
    eq_custom_subtitle: "CUSTOM 3-BAND EQ (-6 TO +6 dB)",
    band_bass: "BASS",
    band_mid: "MID",
    band_treble: "TREBLE",

    section_audio_enhancements: "Audio Enhancements",
    ultra_bass: "Ultra Bass",
    off_pill: "OFF",
    spatial_audio: "Spatial Audio",

    section_device_controls: "Device Controls",
    low_latency_title: "Low Latency Mode",
    low_latency_desc: "Reduce Bluetooth audio delay for gaming and video",
    in_ear_title: "In-Ear Detection",
    in_ear_desc: "Automatically pause playback when earbuds are removed",
    personal_sound_title: "Personalized Sound",
    personal_sound_desc: "Apply calibrated hearing profile compensation",
    mic_mode_label: "Microphone Mode",
    ear_tip_seal: "Ear Tip Seal",

    footer_connected: "Live RFCOMM watch stream active",
    footer_demo: "Demo mode — changes stay simulated",
    footer_connecting: "Connecting...",
    footer_binary_missing: "nothingctl binary missing",
    footer_disconnected: "Disconnected",

    cli_help: "\
nothingctl UI — Native GPUI desktop interface for nothingctl

USAGE:
    nothingctl-ui [OPTIONS]

OPTIONS:
    --demo              Start in interactive Demo mode without hardware
    --device <DEVICE>   Target a specific paired Bluetooth device name or MAC
    --bin <PATH>        Path to the nothingctl binary
    --lang <fr|en>      Set interface language (fr or en)
    -h, --help          Print this help message and exit",
};

pub const FR: Strings = Strings {
    connecting: "Connexion à nothingctl...",
    binary_not_found_short: "Binaire nothingctl introuvable",
    demo_mode: "Mode Démo",
    connected: "Connecté",
    mode_live: "LIVE",
    mode_demo: "DÉMO",
    refresh: "Actualiser",

    binary_not_found_title: "Binaire nothingctl introuvable",
    binary_not_found_install_hint:
        "Installez-le avec : cargo install --git https://github.com/FormalSnake/nothingctl",
    try_demo_mode: "Essayer le mode Démo",
    retry: "Réessayer",
    disconnected_title: "Appareil déconnecté",
    disconnected_hint_suffix:
        "Vérifiez que votre appareil Nothing/CMF est bien appairé et connecté en Bluetooth.",
    reconnect: "Reconnecter",
    switch_to_demo: "Passer en Démo",
    waiting_watch_snapshot: "En attente de l'état Bluetooth RFCOMM depuis nothingctl watch...",

    section_battery: "Batterie",
    battery_single: "BATTERIE",
    battery_left: "GAUCHE",
    battery_right: "DROITE",
    battery_case: "BOÎTIER",
    battery_charging_badge: "CHG",
    kind_earbuds: "Écouteurs",
    kind_headphone: "Casque",
    kind_neckband: "Tour de cou",
    kind_unknown: "Appareil audio",

    section_noise_control: "Contrôle du bruit",
    anc_off: "DÉSACTIVÉ",
    anc_transparency: "TRANSPARENCE",
    anc_on: "ANC",
    anc_low: "FAIBLE",
    anc_mid: "MOYEN",
    anc_high: "ÉLEVÉ",
    anc_adaptive: "ADAPTATIF",

    section_equalizer: "Égaliseur",
    eq_reset: "RÉINIT.",
    eq_custom_subtitle: "EQ 3 BANDES PERSONNALISÉ (-6 À +6 dB)",
    band_bass: "BASSES",
    band_mid: "MÉDIUMS",
    band_treble: "AIGUS",

    section_audio_enhancements: "Améliorations audio",
    ultra_bass: "Ultra Bass",
    off_pill: "DÉSACTIVÉ",
    spatial_audio: "Audio spatial",

    section_device_controls: "Contrôles de l'appareil",
    low_latency_title: "Mode faible latence",
    low_latency_desc: "Réduit le délai audio Bluetooth pour le jeu et la vidéo",
    in_ear_title: "Détection intra-auriculaire",
    in_ear_desc: "Met en pause la lecture lorsque les écouteurs sont retirés",
    personal_sound_title: "Son personnalisé",
    personal_sound_desc: "Applique la compensation de votre profil auditif calibré",
    mic_mode_label: "Mode microphone",
    ear_tip_seal: "Étanchéité des embouts",

    footer_connected: "Flux Bluetooth RFCOMM en direct actif",
    footer_demo: "Mode démo — les changements restent simulés",
    footer_connecting: "Connexion en cours...",
    footer_binary_missing: "Binaire nothingctl manquant",
    footer_disconnected: "Déconnecté",

    cli_help: "\
nothingctl UI — Interface graphique native GPUI pour nothingctl

UTILISATION :
    nothingctl-ui [OPTIONS]

OPTIONS :
    --demo              Démarrer en mode Démo interactif sans matériel
    --device <APPAREIL> Cibler un appareil Bluetooth appairé (nom ou MAC)
    --bin <CHEMIN>      Chemin vers le binaire nothingctl
    --lang <fr|en>      Définir la langue de l'interface (fr ou en)
    -h, --help          Afficher cette aide et quitter",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_code_parses_locales() {
        assert_eq!(Language::from_code("fr"), Some(Language::Fr));
        assert_eq!(Language::from_code("fr_FR.UTF-8"), Some(Language::Fr));
        assert_eq!(Language::from_code("EN-gb"), Some(Language::En));
        assert_eq!(Language::from_code("en"), Some(Language::En));
        assert_eq!(Language::from_code("C.UTF-8"), None);
        assert_eq!(Language::from_code("de_DE"), None);
    }

    #[test]
    fn translations_cover_dynamic_labels() {
        assert_eq!(Language::Fr.device_kind(&DeviceKind::Earbuds), "Écouteurs");
        assert_eq!(Language::En.device_kind(&DeviceKind::Earbuds), "Earbuds");

        assert_eq!(Language::Fr.anc_mode_label("transparency"), "TRANSPARENCE");
        assert_eq!(Language::En.anc_mode_label("transparency"), "TRANSPARENCY");
        assert_eq!(Language::Fr.anc_mode_label("adaptive"), "ADAPTATIF");

        assert_eq!(Language::Fr.eq_preset_label("balanced"), "Équilibré");
        assert_eq!(Language::En.eq_preset_label("balanced"), "Balanced");

        assert_eq!(Language::Fr.spatial_mode_label("theatre"), "Cinéma");
        assert_eq!(Language::En.spatial_mode_label("theatre"), "Theatre");

        assert_eq!(Language::Fr.mic_mode_label("clear-voice"), "Voix claire");
        assert_eq!(Language::En.mic_mode_label("clear-voice"), "Clear Voice");

        assert_eq!(Language::Fr.bass_level_label(3), "NIV 3");
        assert_eq!(Language::En.bass_level_label(3), "LVL 3");

        assert_eq!(
            Language::Fr.feedback_text(&FeedbackMessage::DemoActive),
            "Mode démo actif — matériel simulé"
        );
        assert_eq!(
            Language::En.feedback_text(&FeedbackMessage::DemoCommand("anc high".into())),
            "demo: anc high"
        );
        assert_eq!(
            Language::Fr.feedback_text(&FeedbackMessage::RetryingConnection { attempt: 2, max: 3 }),
            "Nouvelle tentative de connexion (2/3)..."
        );
        assert_eq!(
            Language::En.feedback_text(&FeedbackMessage::CommandQueued("anc high".into())),
            "Queued until connected: anc high"
        );
    }
}
