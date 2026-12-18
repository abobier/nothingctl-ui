use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceKind {
    Earbuds,
    Headphone,
    Neckband,
    Unknown(String),
}

impl DeviceKind {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "earbuds" | "earbud" | "in_ear" | "in-ear" | "buds" => Self::Earbuds,
            "headphone" | "headphones" | "over_ear" | "over-ear" => Self::Headphone,
            "neckband" => Self::Neckband,
            other => Self::Unknown(other.to_string()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryCell {
    pub level: u8,
    pub charging: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BatteryState {
    pub left: Option<BatteryCell>,
    pub right: Option<BatteryCell>,
    pub case: Option<BatteryCell>,
    pub single: Option<BatteryCell>,
}

impl BatteryState {
    pub fn is_empty(&self) -> bool {
        self.left.is_none()
            && self.right.is_none()
            && self.case.is_none()
            && self.single.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoiseControlState {
    pub current: Option<String>,
    pub available: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EqState {
    pub preset: Option<String>,
    pub available: Vec<String>,
    pub custom: [i8; 3],
}

impl Default for EqState {
    fn default() -> Self {
        Self {
            preset: None,
            available: Vec::new(),
            custom: [0, 0, 0],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BassState {
    pub enabled: bool,
    pub level: u8,
    pub max_level: u8,
}

impl Default for BassState {
    fn default() -> Self {
        Self {
            enabled: false,
            level: 1,
            max_level: 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceState {
    pub device: String,
    pub model_id: Option<String>,
    pub kind: DeviceKind,
    pub firmware: Option<String>,
    pub address: Option<String>,
    pub battery: BatteryState,
    pub noise_control: Option<NoiseControlState>,
    pub eq: Option<EqState>,
    pub bass: Option<BassState>,
    pub low_latency: Option<bool>,
    pub in_ear: Option<bool>,
    pub personal_sound: Option<bool>,
    pub spatial: Option<String>,
    pub spatial_available: Vec<String>,
    pub mic_mode: Option<String>,
    pub mic_mode_available: Vec<String>,
    pub leakage: Option<String>,
}

impl DeviceState {
    pub fn apply_command(&mut self, cmd: &SetCommand) {
        match cmd {
            SetCommand::Anc(mode) => {
                if let Some(nc) = &mut self.noise_control {
                    nc.current = Some(mode.clone());
                } else {
                    self.noise_control = Some(NoiseControlState {
                        current: Some(mode.clone()),
                        available: vec![
                            "off".into(),
                            "transparency".into(),
                            "low".into(),
                            "mid".into(),
                            "high".into(),
                            "adaptive".into(),
                        ],
                    });
                }
            }
            SetCommand::EqPreset(preset) => {
                if let Some(eq) = &mut self.eq {
                    eq.preset = Some(preset.clone());
                } else {
                    self.eq = Some(EqState {
                        preset: Some(preset.clone()),
                        available: vec![preset.clone()],
                        custom: [0, 0, 0],
                    });
                }
            }
            SetCommand::EqCustom(bands) => {
                let clamped = [
                    bands[0].clamp(-6, 6),
                    bands[1].clamp(-6, 6),
                    bands[2].clamp(-6, 6),
                ];
                if let Some(eq) = &mut self.eq {
                    eq.custom = clamped;
                    eq.preset = Some("custom".to_string());
                } else {
                    self.eq = Some(EqState {
                        preset: Some("custom".to_string()),
                        available: vec!["balanced".into(), "custom".into()],
                        custom: clamped,
                    });
                }
            }
            SetCommand::BassOff => {
                if let Some(bass) = &mut self.bass {
                    bass.enabled = false;
                }
            }
            SetCommand::BassLevel(level) => {
                if let Some(bass) = &mut self.bass {
                    bass.enabled = true;
                    bass.level = (*level).clamp(1, bass.max_level.max(1));
                } else {
                    self.bass = Some(BassState {
                        enabled: true,
                        level: (*level).clamp(1, 5),
                        max_level: 5,
                    });
                }
            }
            SetCommand::LowLatency(enabled) => {
                self.low_latency = Some(*enabled);
            }
            SetCommand::InEar(enabled) => {
                self.in_ear = Some(*enabled);
            }
            SetCommand::PersonalSound(enabled) => {
                self.personal_sound = Some(*enabled);
            }
            SetCommand::Spatial(mode) => {
                self.spatial = Some(mode.clone());
            }
            SetCommand::MicMode(mode) => {
                self.mic_mode = Some(mode.clone());
            }
        }
    }

    pub fn demo_presets() -> Vec<DeviceState> {
        vec![
            Self::demo_ear_2(),
            Self::demo_ear_a(),
            Self::demo_cmf_buds_pro_2(),
        ]
    }

    pub fn demo_summaries() -> Vec<DeviceSummary> {
        Self::demo_presets()
            .into_iter()
            .map(|d| DeviceSummary {
                id: d.device.clone(),
                name: d.device,
                address: d.address,
                connected: true,
            })
            .collect()
    }

    pub fn demo_ear_2() -> Self {
        Self {
            device: "Nothing Ear (2)".to_string(),
            model_id: Some("B155".to_string()),
            kind: DeviceKind::Earbuds,
            firmware: Some("1.0.1.52".to_string()),
            address: Some("2C:BE:EB:12:4A:90".to_string()),
            battery: BatteryState {
                left: Some(BatteryCell {
                    level: 85,
                    charging: false,
                }),
                right: Some(BatteryCell {
                    level: 90,
                    charging: false,
                }),
                case: Some(BatteryCell {
                    level: 68,
                    charging: true,
                }),
                single: None,
            },
            noise_control: Some(NoiseControlState {
                current: Some("high".to_string()),
                available: vec![
                    "off".into(),
                    "transparency".into(),
                    "low".into(),
                    "mid".into(),
                    "high".into(),
                    "adaptive".into(),
                ],
            }),
            eq: Some(EqState {
                preset: Some("custom".to_string()),
                available: vec![
                    "balanced".into(),
                    "voice".into(),
                    "treble".into(),
                    "bass".into(),
                    "custom".into(),
                    "advanced".into(),
                ],
                custom: [3, 0, 2],
            }),
            bass: Some(BassState {
                enabled: true,
                level: 2,
                max_level: 5,
            }),
            low_latency: Some(false),
            in_ear: Some(true),
            personal_sound: Some(true),
            spatial: Some("off".to_string()),
            spatial_available: vec![
                "off".into(),
                "fixed".into(),
                "concert".into(),
                "theatre".into(),
            ],
            mic_mode: Some("clear-voice".to_string()),
            mic_mode_available: vec!["standard".into(), "clear-voice".into()],
            leakage: Some("good".to_string()),
        }
    }

    pub fn demo_ear_a() -> Self {
        Self {
            device: "Nothing Ear (a)".to_string(),
            model_id: Some("B162".to_string()),
            kind: DeviceKind::Earbuds,
            firmware: Some("1.0.2.14".to_string()),
            address: Some("2C:BE:EB:88:1F:03".to_string()),
            battery: BatteryState {
                left: Some(BatteryCell {
                    level: 18,
                    charging: false,
                }),
                right: Some(BatteryCell {
                    level: 44,
                    charging: false,
                }),
                case: Some(BatteryCell {
                    level: 95,
                    charging: false,
                }),
                single: None,
            },
            noise_control: Some(NoiseControlState {
                current: Some("transparency".to_string()),
                available: vec![
                    "off".into(),
                    "transparency".into(),
                    "low".into(),
                    "mid".into(),
                    "high".into(),
                    "adaptive".into(),
                ],
            }),
            eq: Some(EqState {
                preset: Some("balanced".to_string()),
                available: vec![
                    "balanced".into(),
                    "voice".into(),
                    "treble".into(),
                    "bass".into(),
                    "custom".into(),
                ],
                custom: [1, -1, 2],
            }),
            bass: Some(BassState {
                enabled: false,
                level: 1,
                max_level: 5,
            }),
            low_latency: Some(true),
            in_ear: Some(true),
            personal_sound: None,
            spatial: None,
            spatial_available: Vec::new(),
            mic_mode: None,
            mic_mode_available: Vec::new(),
            leakage: None,
        }
    }

    pub fn demo_cmf_buds_pro_2() -> Self {
        Self {
            device: "CMF Buds Pro 2".to_string(),
            model_id: Some("B172".to_string()),
            kind: DeviceKind::Earbuds,
            firmware: Some("1.1.0.08".to_string()),
            address: Some("84:D3:52:41:C0:7E".to_string()),
            battery: BatteryState {
                left: Some(BatteryCell {
                    level: 72,
                    charging: false,
                }),
                right: Some(BatteryCell {
                    level: 70,
                    charging: false,
                }),
                case: Some(BatteryCell {
                    level: 50,
                    charging: false,
                }),
                single: None,
            },
            noise_control: Some(NoiseControlState {
                current: Some("adaptive".to_string()),
                available: vec![
                    "off".into(),
                    "transparency".into(),
                    "low".into(),
                    "mid".into(),
                    "high".into(),
                    "adaptive".into(),
                ],
            }),
            eq: Some(EqState {
                preset: Some("electronic".to_string()),
                available: vec![
                    "rock".into(),
                    "electronic".into(),
                    "pop".into(),
                    "vocals".into(),
                    "classical".into(),
                    "custom".into(),
                ],
                custom: [4, 0, 1],
            }),
            bass: Some(BassState {
                enabled: true,
                level: 4,
                max_level: 5,
            }),
            low_latency: Some(false),
            in_ear: Some(true),
            personal_sound: None,
            spatial: Some("fixed".to_string()),
            spatial_available: vec!["off".into(), "fixed".into()],
            mic_mode: None,
            mic_mode_available: Vec::new(),
            leakage: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceSummary {
    pub id: String,
    pub name: String,
    pub address: Option<String>,
    pub connected: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionMode {
    Live,
    Demo,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionStatus {
    Connecting,
    Connected,
    DemoMode,
    Disconnected(String),
    BinaryNotFound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetCommand {
    Anc(String),
    EqPreset(String),
    EqCustom([i8; 3]),
    BassOff,
    BassLevel(u8),
    LowLatency(bool),
    InEar(bool),
    PersonalSound(bool),
    Spatial(String),
    MicMode(String),
}

impl SetCommand {
    pub fn to_watch_line(&self) -> String {
        match self {
            Self::Anc(v) => format!("anc {v}"),
            Self::EqPreset(v) => format!("eq {v}"),
            Self::EqCustom([b, m, t]) => {
                format!(
                    "eq-custom {} {} {}",
                    (*b).clamp(-6, 6),
                    (*m).clamp(-6, 6),
                    (*t).clamp(-6, 6)
                )
            }
            Self::BassOff => "bass off".to_string(),
            Self::BassLevel(lvl) => format!("bass {lvl}"),
            Self::LowLatency(on) => format!("low-latency {}", on_off(*on)),
            Self::InEar(on) => format!("in-ear {}", on_off(*on)),
            Self::PersonalSound(on) => format!("personal-sound {}", on_off(*on)),
            Self::Spatial(v) => format!("spatial {v}"),
            Self::MicMode(v) => format!("mic-mode {v}"),
        }
    }

    pub fn to_set_args(&self) -> Vec<String> {
        match self {
            Self::Anc(v) => vec!["anc".into(), v.clone()],
            Self::EqPreset(v) => vec!["eq".into(), v.clone()],
            Self::EqCustom([b, m, t]) => vec![
                "eq-custom".into(),
                (*b).clamp(-6, 6).to_string(),
                (*m).clamp(-6, 6).to_string(),
                (*t).clamp(-6, 6).to_string(),
            ],
            Self::BassOff => vec!["bass".into(), "off".into()],
            Self::BassLevel(lvl) => vec!["bass".into(), lvl.to_string()],
            Self::LowLatency(on) => vec!["low-latency".into(), on_off(*on).to_string()],
            Self::InEar(on) => vec!["in-ear".into(), on_off(*on).to_string()],
            Self::PersonalSound(on) => vec!["personal-sound".into(), on_off(*on).to_string()],
            Self::Spatial(v) => vec!["spatial".into(), v.clone()],
            Self::MicMode(v) => vec!["mic-mode".into(), v.clone()],
        }
    }

    #[cfg(test)]
    pub fn to_cli_args(&self) -> Vec<String> {
        let mut args = vec!["set".to_string()];
        args.extend(self.to_set_args());
        args
    }
}

fn on_off(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchMessage {
    State(DeviceState),
    Ack { cmd: String },
    Error { message: String },
    Disconnected,
    Unknown(String),
}

pub fn parse_watch_line(line: &str) -> WatchMessage {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return WatchMessage::Unknown(String::new());
    }

    let Ok(val) = serde_json::from_str::<Value>(trimmed) else {
        return WatchMessage::Unknown(trimmed.to_string());
    };

    if let Some(kind) = val.get("type").and_then(|v| v.as_str()) {
        match kind {
            "ack" => {
                let cmd = val
                    .get("cmd")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                return WatchMessage::Ack { cmd };
            }
            "error" => {
                let message = val
                    .get("message")
                    .or_else(|| val.get("error"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown error")
                    .to_string();
                return WatchMessage::Error { message };
            }
            "disconnected" => return WatchMessage::Disconnected,
            "state" | "status" => {
                if let Some(inner) = val.get("state").or_else(|| val.get("data")) {
                    return WatchMessage::State(parse_status_json(inner));
                }
                return WatchMessage::State(parse_status_json(&val));
            }
            _ => {}
        }
    }

    if val.get("device").is_some()
        || val.get("battery").is_some()
        || val.get("noise_control").is_some()
        || val.get("anc").is_some()
        || val.get("eq").is_some()
    {
        return WatchMessage::State(parse_status_json(&val));
    }

    WatchMessage::Unknown(trimmed.to_string())
}

pub fn parse_status_json(val: &Value) -> DeviceState {
    let model_obj = val.get("model").and_then(Value::as_object);
    let device = val
        .get("device")
        .or_else(|| val.get("name"))
        .or_else(|| model_obj.and_then(|m| m.get("name")))
        .and_then(Value::as_str)
        .unwrap_or("Nothing Audio")
        .to_string();

    let model_id = model_obj
        .and_then(|m| {
            m.get("base")
                .or_else(|| m.get("id"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .or_else(|| opt_str(val, &["model_id", "model", "sku"]));
    let kind_str = model_obj
        .and_then(|m| m.get("kind").and_then(Value::as_str).map(str::to_string))
        .or_else(|| opt_str(val, &["kind", "form_factor"]));
    let kind = kind_str
        .as_deref()
        .map(DeviceKind::from_str_lossy)
        .unwrap_or(DeviceKind::Earbuds);
    let firmware = opt_str(val, &["firmware", "fw", "version"]);
    let address = opt_str(val, &["address", "mac", "addr"]);

    let battery = parse_battery(val.get("battery"));
    let noise_control = parse_noise_control(val.get("noise_control").or_else(|| val.get("anc")));
    let eq = parse_eq(val.get("eq"));
    let bass = parse_bass(val.get("bass").or_else(|| val.get("ultra_bass")));

    let low_latency = opt_bool(val, &["low_latency", "lowLatency"]);
    let in_ear = opt_bool(val, &["in_ear", "in_ear_detection", "inEar"]);
    let personal_sound = opt_bool(val, &["personal_sound", "personalSound"]);

    let (spatial, spatial_available) =
        parse_mode_field(val.get("spatial").or_else(|| val.get("spatial_audio")));
    let (mic_mode, mic_mode_available) =
        parse_mode_field(val.get("mic_mode").or_else(|| val.get("micMode")));
    let leakage = opt_str(val, &["leakage", "seal", "fit_test"]);

    DeviceState {
        device,
        model_id,
        kind,
        firmware,
        address,
        battery,
        noise_control,
        eq,
        bass,
        low_latency,
        in_ear,
        personal_sound,
        spatial,
        spatial_available,
        mic_mode,
        mic_mode_available,
        leakage,
    }
}

pub fn parse_list_output(raw: &str) -> Vec<DeviceSummary> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    if trimmed.starts_with('[')
        && let Ok(Value::Array(items)) = serde_json::from_str::<Value>(trimmed)
    {
        let parsed: Vec<DeviceSummary> = items
            .iter()
            .filter_map(|item| {
                let name = item
                    .get("name")
                    .or_else(|| item.get("device"))
                    .and_then(Value::as_str)?
                    .to_string();
                let address = opt_str(item, &["address", "mac", "addr"]);
                let id = opt_str(item, &["id", "address", "mac"])
                    .unwrap_or_else(|| name.clone());
                let connected = item
                    .get("connected")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                Some(DeviceSummary {
                    id,
                    name,
                    address,
                    connected,
                })
            })
            .collect();
        if !parsed.is_empty() {
            return parsed;
        }
    }

    let mut out = Vec::new();
    for line in trimmed.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        // Handle JSON-lines from `list` if ever emitted.
        if line.starts_with('{')
            && let Ok(obj) = serde_json::from_str::<Value>(line)
            && let Some(name) = obj
                .get("name")
                .or_else(|| obj.get("device"))
                .and_then(Value::as_str)
        {
            let address = opt_str(&obj, &["address", "mac", "addr"]);
            let id = opt_str(&obj, &["id", "address", "mac"])
                .unwrap_or_else(|| name.to_string());
            let connected = obj
                .get("connected")
                .and_then(Value::as_bool)
                .unwrap_or(true);
            out.push(DeviceSummary {
                id,
                name: name.to_string(),
                address,
                connected,
            });
            continue;
        }

        // Skip obvious table/header lines without useful data.
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("no paired")
            || lower.starts_with("no devices")
            || lower.starts_with("devices:")
            || lower.starts_with("---")
        {
            continue;
        }

        // Support formats like:
        // "2C:BE:EE:A2:62:04  connected     CMF Headphone Pro"
        // "Nothing Ear (2) [2C:BE:EB:12:4A:90]"
        // "Nothing Ear (2) (2C:BE:EB:12:4A:90)"
        // "2C:BE:EB:12:4A:90  Nothing Ear (2)"
        // "* Nothing Ear (2) - 2C:BE:EB:12:4A:90"
        let cleaned = line.trim_start_matches(['*', '-', '•', ' ']);
        let (name, address, connected) = extract_name_and_mac(cleaned);
        if !name.is_empty() {
            let id = address.clone().unwrap_or_else(|| name.clone());
            out.push(DeviceSummary {
                id,
                name,
                address,
                connected,
            });
        }
    }

    out
}

fn extract_name_and_mac(line: &str) -> (String, Option<String>, bool) {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let mut mac_idx = None;
    let mut mac_val = None;

    for (idx, tok) in tokens.iter().enumerate() {
        let candidate = tok.trim_matches(|c| matches!(c, '(' | ')' | '[' | ']' | ','));
        if looks_like_mac(candidate) {
            mac_idx = Some(idx);
            mac_val = Some(candidate.to_string());
            break;
        }
    }

    if let Some(idx) = mac_idx {
        let mut status_connected: Option<bool> = None;
        let mut rest = Vec::new();
        for (i, tok) in tokens.iter().enumerate() {
            if i == idx || *tok == "-" || *tok == "|" {
                continue;
            }
            let lower = tok.to_ascii_lowercase();
            match lower.as_str() {
                "connected" if status_connected.is_none() => {
                    status_connected = Some(true);
                }
                "disconnected" | "paired" if status_connected.is_none() => {
                    status_connected = Some(false);
                }
                _ => rest.push(*tok),
            }
        }
        let name = rest.join(" ").trim().to_string();
        let connected = status_connected.unwrap_or(true);
        if name.is_empty() {
            (mac_val.clone().unwrap_or_default(), mac_val, connected)
        } else {
            (name, mac_val, connected)
        }
    } else {
        (line.trim().to_string(), None, true)
    }
}

fn looks_like_mac(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    parts.len() == 6
        && parts
            .iter()
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

fn opt_str(val: &Value, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(v) = val.get(*k)
            && !v.is_null()
            && let Some(s) = v.as_str()
        {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    None
}

fn opt_bool(val: &Value, keys: &[&str]) -> Option<bool> {
    for k in keys {
        if let Some(v) = val.get(*k)
            && !v.is_null()
        {
            if let Some(b) = v.as_bool() {
                return Some(b);
            }
            if let Some(s) = v.as_str() {
                match s.trim().to_ascii_lowercase().as_str() {
                    "on" | "true" | "enabled" => return Some(true),
                    "off" | "false" | "disabled" => return Some(false),
                    _ => {}
                }
            }
        }
    }
    None
}

fn parse_battery(val: Option<&Value>) -> BatteryState {
    let Some(val) = val else {
        return BatteryState::default();
    };
    if val.is_null() {
        return BatteryState::default();
    }

    if let Some(arr) = val.as_array() {
        let mut bat = BatteryState::default();
        for item in arr {
            let Some(id) = item.get("id").and_then(Value::as_str) else {
                continue;
            };
            let cell = parse_battery_cell(Some(item));
            match id.trim().to_ascii_lowercase().as_str() {
                "left" => bat.left = cell,
                "right" => bat.right = cell,
                "case" => bat.case = cell,
                "single" | "main" => bat.single = cell,
                _ => {}
            }
        }
        return bat;
    }

    BatteryState {
        left: parse_battery_cell(val.get("left")),
        right: parse_battery_cell(val.get("right")),
        case: parse_battery_cell(val.get("case")),
        single: parse_battery_cell(val.get("single").or_else(|| val.get("main"))),
    }
}

fn parse_battery_cell(val: Option<&Value>) -> Option<BatteryCell> {
    let val = val?;
    if val.is_null() {
        return None;
    }

    if let Some(num) = val.as_u64() {
        return Some(BatteryCell {
            level: num.min(100) as u8,
            charging: false,
        });
    }

    if let Some(obj) = val.as_object() {
        let level = obj
            .get("level")
            .or_else(|| obj.get("percent"))
            .or_else(|| obj.get("percentage"))
            .or_else(|| obj.get("value"))
            .and_then(Value::as_u64)?;
        let charging = obj
            .get("charging")
            .or_else(|| obj.get("is_charging"))
            .and_then(Value::as_bool)
            .unwrap_or(false);
        return Some(BatteryCell {
            level: level.min(100) as u8,
            charging,
        });
    }

    None
}

fn parse_noise_control(val: Option<&Value>) -> Option<NoiseControlState> {
    let val = val?;
    if val.is_null() {
        return None;
    }

    if let Some(s) = val.as_str() {
        return Some(NoiseControlState {
            current: Some(s.to_string()),
            available: vec![
                "off".into(),
                "transparency".into(),
                "low".into(),
                "mid".into(),
                "high".into(),
                "adaptive".into(),
            ],
        });
    }

    let obj = val.as_object()?;
    let current = obj
        .get("current")
        .or_else(|| obj.get("mode"))
        .or_else(|| obj.get("value"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let available = parse_str_array(obj.get("available"));
    Some(NoiseControlState { current, available })
}

fn parse_eq(val: Option<&Value>) -> Option<EqState> {
    let val = val?;
    if val.is_null() {
        return None;
    }

    if let Some(s) = val.as_str() {
        return Some(EqState {
            preset: Some(s.to_string()),
            available: Vec::new(),
            custom: [0, 0, 0],
        });
    }

    let obj = val.as_object()?;
    let preset = obj
        .get("preset")
        .or_else(|| obj.get("current"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let available = parse_str_array(obj.get("available"));

    let mut custom = [0i8; 3];
    if let Some(arr) = obj.get("custom").and_then(Value::as_array) {
        for (idx, item) in arr.iter().take(3).enumerate() {
            if let Some(n) = item.as_i64() {
                custom[idx] = n.clamp(-6, 6) as i8;
            }
        }
    }

    Some(EqState {
        preset,
        available,
        custom,
    })
}

fn parse_bass(val: Option<&Value>) -> Option<BassState> {
    let val = val?;
    if val.is_null() {
        return None;
    }

    if let Some(b) = val.as_bool() {
        return Some(BassState {
            enabled: b,
            level: 1,
            max_level: 5,
        });
    }

    if let Some(n) = val.as_u64() {
        return Some(BassState {
            enabled: n > 0,
            level: n.clamp(1, 5) as u8,
            max_level: 5,
        });
    }

    let obj = val.as_object()?;
    let enabled = obj.get("enabled").and_then(Value::as_bool).unwrap_or(false);
    let level = obj
        .get("level")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .clamp(1, 10) as u8;

    let max_level = if let Some(arr) = obj.get("levels").and_then(Value::as_array) {
        arr.iter()
            .filter_map(Value::as_u64)
            .max()
            .unwrap_or(5)
            .clamp(1, 10) as u8
    } else if let Some(max) = obj.get("max").and_then(Value::as_u64) {
        max.clamp(1, 10) as u8
    } else {
        5
    };

    Some(BassState {
        enabled,
        level: level.min(max_level),
        max_level,
    })
}

fn parse_mode_field(val: Option<&Value>) -> (Option<String>, Vec<String>) {
    let Some(val) = val else {
        return (None, Vec::new());
    };
    if val.is_null() {
        return (None, Vec::new());
    }

    if let Some(s) = val.as_str() {
        return (Some(s.to_string()), Vec::new());
    }

    if let Some(b) = val.as_bool() {
        return (
            Some(if b { "fixed".into() } else { "off".into() }),
            vec!["off".into(), "fixed".into()],
        );
    }

    if let Some(obj) = val.as_object() {
        let current = obj
            .get("current")
            .or_else(|| obj.get("mode"))
            .and_then(Value::as_str)
            .map(str::to_string);
        let available = parse_str_array(obj.get("available"));
        return (current, available);
    }

    (None, Vec::new())
}

fn parse_str_array(val: Option<&Value>) -> Vec<String> {
    val.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_full_status_with_numeric_batteries() {
        let json: Value = serde_json::from_str(
            r#"{
                "device": "Nothing Ear (2)",
                "model_id": "B155",
                "kind": "earbuds",
                "firmware": "1.0.1.52",
                "battery": {
                    "left": 85,
                    "right": 90,
                    "case": 75
                },
                "low_latency": true,
                "in_ear": true,
                "noise_control": {
                    "current": "transparency",
                    "available": ["off", "transparency", "high", "mid", "low", "adaptive"]
                },
                "eq": {
                    "preset": "custom",
                    "available": ["balanced", "voice", "treble", "bass", "custom"],
                    "custom": [3, -2, 5]
                },
                "bass": {
                    "enabled": true,
                    "level": 2,
                    "levels": [1, 5]
                },
                "spatial": {
                    "current": "concert",
                    "available": ["off", "fixed", "concert", "theatre"]
                }
            }"#,
        )
        .unwrap();

        let state = parse_status_json(&json);
        assert_eq!(state.device, "Nothing Ear (2)");
        assert_eq!(state.model_id.as_deref(), Some("B155"));
        assert_eq!(state.kind, DeviceKind::Earbuds);
        assert_eq!(state.firmware.as_deref(), Some("1.0.1.52"));
        assert_eq!(
            state.battery.left,
            Some(BatteryCell {
                level: 85,
                charging: false
            })
        );
        assert_eq!(
            state.battery.right,
            Some(BatteryCell {
                level: 90,
                charging: false
            })
        );
        assert_eq!(
            state.battery.case,
            Some(BatteryCell {
                level: 75,
                charging: false
            })
        );
        assert_eq!(state.low_latency, Some(true));
        assert_eq!(state.in_ear, Some(true));
        assert_eq!(
            state.noise_control.as_ref().unwrap().current.as_deref(),
            Some("transparency")
        );
        let eq = state.eq.as_ref().unwrap();
        assert_eq!(eq.preset.as_deref(), Some("custom"));
        assert_eq!(eq.custom, [3, -2, 5]);
        let bass = state.bass.as_ref().unwrap();
        assert!(bass.enabled);
        assert_eq!(bass.level, 2);
        assert_eq!(bass.max_level, 5);
        assert_eq!(state.spatial.as_deref(), Some("concert"));
        assert_eq!(state.spatial_available.len(), 4);
    }

    #[test]
    fn parse_status_with_battery_objects_and_null_fields() {
        let json: Value = serde_json::from_str(
            r#"{
                "device": "Nothing Headphone (1)",
                "kind": "headphone",
                "battery": {
                    "left": null,
                    "right": null,
                    "case": null,
                    "single": { "level": 64, "charging": true }
                },
                "anc": "high",
                "eq": null,
                "bass": null,
                "low_latency": null
            }"#,
        )
        .unwrap();

        let state = parse_status_json(&json);
        assert_eq!(state.kind, DeviceKind::Headphone);
        assert_eq!(state.battery.left, None);
        assert_eq!(
            state.battery.single,
            Some(BatteryCell {
                level: 64,
                charging: true
            })
        );
        assert_eq!(
            state.noise_control.as_ref().unwrap().current.as_deref(),
            Some("high")
        );
        assert!(state.eq.is_none());
        assert!(state.bass.is_none());
        assert!(state.low_latency.is_none());
    }

    #[test]
    fn parse_watch_stream_messages() {
        assert_eq!(
            parse_watch_line(r#"{"type":"ack","cmd":"anc high"}"#),
            WatchMessage::Ack {
                cmd: "anc high".into()
            }
        );
        assert_eq!(
            parse_watch_line(r#"{"type":"error","message":"device busy"}"#),
            WatchMessage::Error {
                message: "device busy".into()
            }
        );
        assert_eq!(
            parse_watch_line(r#"{"type":"disconnected"}"#),
            WatchMessage::Disconnected
        );

        let snapshot = parse_watch_line(
            r#"{"device":"CMF Buds","kind":"earbuds","battery":{"left":50,"right":55,"case":80}}"#,
        );
        match snapshot {
            WatchMessage::State(st) => {
                assert_eq!(st.device, "CMF Buds");
                assert_eq!(st.battery.left.unwrap().level, 50);
            }
            other => panic!("expected State, got {other:?}"),
        }
    }

    #[test]
    fn set_command_formatting() {
        let cmd = SetCommand::EqCustom([9, -8, 2]);
        assert_eq!(cmd.to_watch_line(), "eq-custom 6 -6 2");
        assert_eq!(cmd.to_cli_args(), vec!["set", "eq-custom", "6", "-6", "2"]);

        let anc = SetCommand::Anc("adaptive".into());
        assert_eq!(anc.to_watch_line(), "anc adaptive");
        assert_eq!(anc.to_cli_args(), vec!["set", "anc", "adaptive"]);

        assert_eq!(SetCommand::BassOff.to_watch_line(), "bass off");
        assert_eq!(SetCommand::BassLevel(3).to_watch_line(), "bass 3");
        assert_eq!(SetCommand::LowLatency(true).to_watch_line(), "low-latency on");
        assert_eq!(SetCommand::InEar(false).to_watch_line(), "in-ear off");
    }

    #[test]
    fn parse_list_text_and_json() {
        let text = "\
Nothing Ear (2) (2C:BE:EB:12:4A:90)
* CMF Buds Pro 2 - 84:D3:52:41:C0:7E
";
        let list = parse_list_output(text);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "Nothing Ear (2)");
        assert_eq!(list[0].address.as_deref(), Some("2C:BE:EB:12:4A:90"));
        assert_eq!(list[1].name, "CMF Buds Pro 2");
        assert_eq!(list[1].address.as_deref(), Some("84:D3:52:41:C0:7E"));

        let json_list = parse_list_output(
            r#"[{"name":"Nothing Ear (a)","address":"AA:BB:CC:DD:EE:FF","connected":false}]"#,
        );
        assert_eq!(json_list.len(), 1);
        assert_eq!(json_list[0].name, "Nothing Ear (a)");
        assert!(!json_list[0].connected);
    }

    #[test]
    fn parse_real_cmf_headphone_pro_list_and_status() {
        let list_raw = "\
2C:BE:EE:A2:62:04  connected     CMF Headphone Pro
11:22:33:44:55:66  disconnected  Nothing Ear (2)
";
        let devices = parse_list_output(list_raw);
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0].name, "CMF Headphone Pro");
        assert_eq!(devices[0].address.as_deref(), Some("2C:BE:EE:A2:62:04"));
        assert_eq!(devices[0].id, "2C:BE:EE:A2:62:04");
        assert!(devices[0].connected);
        assert_eq!(devices[1].name, "Nothing Ear (2)");
        assert!(!devices[1].connected);

        let status_json: Value = serde_json::from_str(
            r#"{"type":"state","address":"2C:BE:EE:A2:62:04","name":"CMF Headphone Pro","model":{"base":"B175","id":"73C9EB","name":"CMF Headphone Pro","kind":"headphone"},"firmware":"1.0.1.49","battery":[{"id":"single","level":100,"charging":false}],"anc":{"mode":"high","available":["off","transparency","high","mid","low","adaptive"]},"eq":{"preset":"pop","available":["rock","electronic","pop","vocals","classical","custom"],"custom":null},"spatial":{"mode":"off","available":["off","concert","theatre"]},"bass":null,"callTransparency":null,"flatEq":null,"inEar":null,"leakage":null,"longBatteryMode":null,"lowLatency":false,"micMode":null,"personalSound":false,"personalizedAnc":null,"superMic":null,"walkieTalkie":null}"#,
        )
        .unwrap();

        let state = parse_status_json(&status_json);
        assert_eq!(state.device, "CMF Headphone Pro");
        assert_eq!(state.model_id.as_deref(), Some("B175"));
        assert_eq!(state.kind, DeviceKind::Headphone);
        assert_eq!(state.firmware.as_deref(), Some("1.0.1.49"));
        assert_eq!(
            state.battery.single,
            Some(BatteryCell {
                level: 100,
                charging: false
            })
        );
        assert_eq!(
            state.noise_control.as_ref().unwrap().current.as_deref(),
            Some("high")
        );
        assert_eq!(
            state.eq.as_ref().unwrap().preset.as_deref(),
            Some("pop")
        );
        assert_eq!(state.spatial.as_deref(), Some("off"));
        assert_eq!(state.low_latency, Some(false));
        assert_eq!(state.personal_sound, Some(false));
    }
}
