use std::path::PathBuf;

use gpui::{
    AsyncApp, Context, Div, ElementId, FontWeight, SharedString, WeakEntity, Window, div,
    prelude::*, px, relative,
};

use crate::backend::{BackendEvent, BackendHandle, BackendRequest};
use crate::model::{
    BassState, BatteryCell, ConnectionMode, ConnectionStatus, DeviceState, DeviceSummary, EqState,
    NoiseControlState, SetCommand,
};
use crate::theme::{
    self, ACTIVE_PILL_BG, ACTIVE_PILL_TEXT, BG_PRIMARY, BG_SURFACE, BG_SURFACE_HOVER, BORDER_CARD,
    CHARGING_GREEN, NOTHING_RED, NOTHING_RED_SOFT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SUBTLE, color,
};

pub struct NothingApp {
    backend: BackendHandle,
    mode: ConnectionMode,
    status: ConnectionStatus,
    devices: Vec<DeviceSummary>,
    selected_device_id: Option<String>,
    state: Option<DeviceState>,
    feedback: Option<(bool, String)>,
}

impl NothingApp {
    pub fn new(
        initial_mode: ConnectionMode,
        initial_device: Option<String>,
        bin_override: Option<PathBuf>,
        cx: &mut Context<Self>,
    ) -> Self {
        let (backend, event_rx) =
            BackendHandle::spawn(initial_mode, initial_device.clone(), bin_override);

        cx.spawn(async move |this: WeakEntity<NothingApp>, cx: &mut AsyncApp| {
            while let Ok(ev) = event_rx.recv().await {
                let alive = this
                    .update(cx, |app, cx| {
                        app.apply_event(ev);
                        cx.notify();
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();

        Self {
            backend,
            mode: initial_mode,
            status: match initial_mode {
                ConnectionMode::Demo => ConnectionStatus::DemoMode,
                ConnectionMode::Live => ConnectionStatus::Connecting,
            },
            devices: Vec::new(),
            selected_device_id: initial_device,
            state: None,
            feedback: None,
        }
    }

    fn apply_event(&mut self, ev: BackendEvent) {
        match ev {
            BackendEvent::DevicesListed(devices) => {
                if self.selected_device_id.is_none()
                    && let Some(first) = devices.first()
                {
                    self.selected_device_id = Some(first.id.clone());
                }
                self.devices = devices;
            }
            BackendEvent::StateUpdated(state) => {
                if self.selected_device_id.is_none() {
                    self.selected_device_id = Some(state.device.clone());
                }
                self.state = Some(state);
            }
            BackendEvent::StatusChanged(status) => {
                self.status = status;
            }
            BackendEvent::CommandFeedback { ok, message } => {
                self.feedback = Some((ok, message));
            }
        }
    }

    fn switch_mode(&mut self, mode: ConnectionMode, cx: &mut Context<Self>) {
        if self.mode == mode {
            return;
        }
        self.mode = mode;
        self.selected_device_id = None;
        self.state = None;
        self.devices.clear();
        self.status = match mode {
            ConnectionMode::Demo => ConnectionStatus::DemoMode,
            ConnectionMode::Live => ConnectionStatus::Connecting,
        };
        self.backend.send(BackendRequest::SwitchMode(mode));
        cx.notify();
    }

    fn select_device(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected_device_id = Some(id.clone());
        self.backend.send(BackendRequest::SelectDevice(Some(id)));
        cx.notify();
    }

    fn send_cmd(&mut self, cmd: SetCommand, cx: &mut Context<Self>) {
        if let Some(state) = &mut self.state {
            state.apply_command(&cmd);
        }
        self.backend.send(BackendRequest::SendCommand(cmd));
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.backend.send(BackendRequest::Refresh);
        cx.notify();
    }

    fn render_header(&self, cx: &mut Context<Self>) -> Div {
        let dot_color = match &self.status {
            ConnectionStatus::Connected => CHARGING_GREEN,
            ConnectionStatus::DemoMode => NOTHING_RED,
            ConnectionStatus::Connecting => TEXT_MUTED,
            ConnectionStatus::Disconnected(_) | ConnectionStatus::BinaryNotFound => NOTHING_RED,
        };

        let subtitle = if let Some(st) = &self.state {
            let mut parts = vec![st.device.clone()];
            if let Some(model) = &st.model_id {
                parts.push(model.clone());
            }
            if let Some(fw) = &st.firmware {
                parts.push(format!("FW {fw}"));
            }
            parts.join(" · ")
        } else {
            match &self.status {
                ConnectionStatus::Connecting => "Connecting to nothingctl...".to_string(),
                ConnectionStatus::BinaryNotFound => "nothingctl CLI not found".to_string(),
                ConnectionStatus::Disconnected(reason) => reason.clone(),
                ConnectionStatus::DemoMode => "Demo Mode".to_string(),
                ConnectionStatus::Connected => "Connected".to_string(),
            }
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .pb_2()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().w(px(8.0)).h(px(8.0)).rounded(px(999.0)).bg(color(dot_color)))
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(color(TEXT_PRIMARY))
                                    .child("NOTHINGCTL"),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_MUTED))
                            .child(subtitle),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .p(px(2.0))
                            .rounded(px(999.0))
                            .bg(color(BG_SURFACE))
                            .border_1()
                            .border_color(color(BORDER_CARD))
                            .child(self.mode_tab(
                                "mode-live",
                                "LIVE",
                                self.mode == ConnectionMode::Live,
                                cx.listener(|this, _, _, cx| {
                                    this.switch_mode(ConnectionMode::Live, cx);
                                }),
                            ))
                            .child(self.mode_tab(
                                "mode-demo",
                                "DEMO",
                                self.mode == ConnectionMode::Demo,
                                cx.listener(|this, _, _, cx| {
                                    this.switch_mode(ConnectionMode::Demo, cx);
                                }),
                            )),
                    )
                    .child(
                        theme::pill_button("btn-refresh", "Refresh", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.refresh(cx);
                            },
                        )),
                    ),
            )
    }

    fn mode_tab(
        &self,
        id: &'static str,
        label: &'static str,
        active: bool,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> impl IntoElement {
        let base = div()
            .id(id)
            .cursor_pointer()
            .px_2p5()
            .py_1()
            .rounded(px(999.0))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .on_click(on_click);

        if active {
            base.bg(color(ACTIVE_PILL_BG))
                .text_color(color(ACTIVE_PILL_TEXT))
        } else {
            base.text_color(color(TEXT_MUTED))
                .hover(|s| s.text_color(color(TEXT_PRIMARY)))
        }
        .child(label)
    }

    fn render_device_strip(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.devices.len() <= 1 {
            return None;
        }

        let mut row = div().flex().flex_wrap().gap_2();
        for (idx, dev) in self.devices.iter().enumerate() {
            let is_selected = self
                .selected_device_id
                .as_ref()
                .is_some_and(|id| id == &dev.id || id == &dev.name)
                || self
                    .state
                    .as_ref()
                    .is_some_and(|st| st.device == dev.name);
            let dev_id = dev.id.clone();
            row = row.child(
                theme::pill_button(
                    ElementId::Name(SharedString::from(format!("dev-pill-{idx}"))),
                    dev.name.clone(),
                    is_selected,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_device(dev_id.clone(), cx);
                })),
            );
        }
        Some(row)
    }

    fn render_banner(&self, cx: &mut Context<Self>) -> Option<Div> {
        match &self.status {
            ConnectionStatus::BinaryNotFound => Some(
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .p_4()
                    .rounded(px(14.0))
                    .bg(color(NOTHING_RED_SOFT))
                    .border_1()
                    .border_color(color(NOTHING_RED))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_PRIMARY))
                            .child("nothingctl binary not found"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_PRIMARY))
                            .child("Install it with: cargo install --git https://github.com/FormalSnake/nothingctl"),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .pt_1()
                            .child(
                                theme::accent_pill_button("banner-demo", "Try Demo Mode", true)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.switch_mode(ConnectionMode::Demo, cx);
                                    })),
                            )
                            .child(
                                theme::pill_button("banner-retry", "Retry", false).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.refresh(cx);
                                    }),
                                ),
                            ),
                    ),
            ),
            ConnectionStatus::Disconnected(reason) => Some(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded(px(14.0))
                    .bg(color(NOTHING_RED_SOFT))
                    .border_1()
                    .border_color(color(NOTHING_RED))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_PRIMARY))
                            .child("Device disconnected"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_PRIMARY))
                            .child(format!("{reason}. Ensure your Nothing/CMF device is paired and connected via Bluetooth.")),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .pt_1()
                            .child(
                                theme::accent_pill_button("banner-reconnect", "Reconnect", true)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.refresh(cx);
                                    })),
                            )
                            .child(
                                theme::pill_button("banner-switch-demo", "Switch to Demo", false)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.switch_mode(ConnectionMode::Demo, cx);
                                    })),
                            ),
                    ),
            ),
            ConnectionStatus::Connecting if self.state.is_none() => Some(
                theme::card().child(
                    div()
                        .text_sm()
                        .text_color(color(TEXT_MUTED))
                        .child("Waiting for Bluetooth RFCOMM snapshot from nothingctl watch..."),
                ),
            ),
            _ => None,
        }
    }

    fn render_battery_card(&self, state: &DeviceState) -> Option<Div> {
        if state.battery.is_empty() {
            return None;
        }

        let mut card = theme::card().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(theme::section_label("Battery"))
                .child(
                    div()
                        .text_xs()
                        .text_color(color(TEXT_SUBTLE))
                        .child(state.kind.label().to_string()),
                ),
        );

        if let Some(single) = state.battery.single {
            card = card.child(self.battery_tile("BATTERY", Some(single)));
        } else {
            card = card.child(
                div()
                    .flex()
                    .gap_2p5()
                    .child(self.battery_tile("LEFT", state.battery.left))
                    .child(self.battery_tile("RIGHT", state.battery.right))
                    .child(self.battery_tile("CASE", state.battery.case)),
            );
        }

        Some(card)
    }

    fn battery_tile(&self, label: &'static str, cell: Option<BatteryCell>) -> Div {
        let pct_text = cell
            .map(|c| format!("{}%", c.level))
            .unwrap_or_else(|| "—".to_string());
        let level = cell.map(|c| c.level).unwrap_or(0);
        let charging = cell.is_some_and(|c| c.charging);
        let bar_color = if cell.is_some() && level <= 20 {
            NOTHING_RED
        } else if charging {
            CHARGING_GREEN
        } else {
            TEXT_PRIMARY
        };

        div()
            .flex_1()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(px(10.0))
            .bg(color(BG_SURFACE))
            .border_1()
            .border_color(color(BORDER_CARD))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_MUTED))
                            .child(label),
                    )
                    .when(charging, |el| {
                        el.child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(color(CHARGING_GREEN))
                                .child("CHG"),
                        )
                    }),
            )
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(color(TEXT_PRIMARY))
                    .child(pct_text),
            )
            .child(
                div()
                    .w_full()
                    .h(px(4.0))
                    .rounded(px(999.0))
                    .bg(color(BG_SURFACE_HOVER))
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative((level as f32 / 100.0).clamp(0.0, 1.0)))
                            .rounded(px(999.0))
                            .bg(color(bar_color)),
                    ),
            )
    }

    fn render_anc_card(&self, nc: &NoiseControlState, cx: &mut Context<Self>) -> Div {
        let current = nc.current.as_deref().unwrap_or("");
        let is_anc_active = matches!(current, "low" | "mid" | "high" | "adaptive" | "nc");
        let available = &nc.available;

        let has_mode = |m: &str| available.is_empty() || available.iter().any(|a| a == m);
        let anc_levels: Vec<&str> = ["low", "mid", "high", "adaptive"]
            .into_iter()
            .filter(|m| has_mode(m))
            .collect();

        let default_anc_target = if anc_levels.contains(&"high") {
            "high"
        } else if let Some(first) = anc_levels.first() {
            first
        } else if has_mode("nc") {
            "nc"
        } else {
            "high"
        };

        let mut card = theme::card().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(theme::section_label("Noise Control"))
                .child(
                    div()
                        .text_xs()
                        .text_color(color(TEXT_MUTED))
                        .child(current.to_uppercase()),
                ),
        );

        let mut top_row = div().flex().gap_2();
        if has_mode("off") {
            top_row = top_row.child(
                theme::pill_button("anc-off", "OFF", current == "off")
                    .flex_1()
                    .flex()
                    .justify_center()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.send_cmd(SetCommand::Anc("off".into()), cx);
                    })),
            );
        }
        if has_mode("transparency") {
            top_row = top_row.child(
                theme::pill_button("anc-trans", "TRANSPARENCY", current == "transparency")
                    .flex_1()
                    .flex()
                    .justify_center()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.send_cmd(SetCommand::Anc("transparency".into()), cx);
                    })),
            );
        }
        let anc_target = default_anc_target.to_string();
        top_row = top_row.child(
            theme::accent_pill_button("anc-on", "ANC", is_anc_active)
                .flex_1()
                .flex()
                .justify_center()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.send_cmd(SetCommand::Anc(anc_target.clone()), cx);
                })),
        );
        card = card.child(top_row);

        if is_anc_active && !anc_levels.is_empty() {
            let mut level_row = div().flex().flex_wrap().gap_2().pt_1();
            for lvl in anc_levels {
                let lvl_owned = lvl.to_string();
                let label = lvl.to_uppercase();
                level_row = level_row.child(
                    theme::pill_button(
                        ElementId::Name(SharedString::from(format!("anc-lvl-{lvl}"))),
                        label,
                        current == lvl,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.send_cmd(SetCommand::Anc(lvl_owned.clone()), cx);
                    })),
                );
            }
            card = card.child(level_row);
        }

        card
    }

    fn render_eq_card(&self, eq: &EqState, cx: &mut Context<Self>) -> Div {
        let presets: Vec<String> = if eq.available.is_empty() {
            vec![
                "balanced".into(),
                "voice".into(),
                "treble".into(),
                "bass".into(),
                "custom".into(),
            ]
        } else {
            eq.available.clone()
        };

        let current_preset = eq.preset.as_deref().unwrap_or("");
        let mut preset_row = div().flex().flex_wrap().gap_2();
        for preset in &presets {
            let preset_owned = preset.clone();
            let label = title_case(preset);
            preset_row = preset_row.child(
                theme::pill_button(
                    ElementId::Name(SharedString::from(format!("eq-preset-{preset}"))),
                    label,
                    current_preset == preset,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.send_cmd(SetCommand::EqPreset(preset_owned.clone()), cx);
                })),
            );
        }

        let custom = eq.custom;
        let band_names = ["BASS", "MID", "TREBLE"];

        let mut bands_col = div().flex().flex_col().gap_2p5().pt_1();
        for (idx, name) in band_names.iter().enumerate() {
            let val = custom[idx].clamp(-6, 6);
            let formatted = if val > 0 {
                format!("+{val} dB")
            } else {
                format!("{val} dB")
            };

            let mut dec_cmd_bands = custom;
            dec_cmd_bands[idx] = (val - 1).clamp(-6, 6);
            let mut inc_cmd_bands = custom;
            inc_cmd_bands[idx] = (val + 1).clamp(-6, 6);

            let mut bars = div().flex().flex_1().items_center().gap_1();
            for step in -6..=6 {
                let is_lit = if val == 0 {
                    step == 0
                } else if val > 0 {
                    step > 0 && step <= val
                } else {
                    step < 0 && step >= val
                };
                let bar_color = if is_lit {
                    if step == 0 { TEXT_PRIMARY } else { NOTHING_RED }
                } else {
                    BG_SURFACE_HOVER
                };

                let mut next_bands = custom;
                next_bands[idx] = step;
                bars = bars.child(
                    div()
                        .id(ElementId::Name(SharedString::from(format!(
                            "eq-seg-{idx}-{step}"
                        ))))
                        .cursor_pointer()
                        .flex_1()
                        .h(px(14.0))
                        .rounded(px(3.0))
                        .bg(color(bar_color))
                        .hover(|s| s.bg(color(TEXT_MUTED)))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.send_cmd(SetCommand::EqCustom(next_bands), cx);
                        })),
                );
            }

            bands_col = bands_col.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .child(
                        div()
                            .w(px(56.0))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_MUTED))
                            .child(*name),
                    )
                    .child(
                        theme::pill_button(
                            ElementId::Name(SharedString::from(format!("eq-dec-{idx}"))),
                            "-",
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.send_cmd(SetCommand::EqCustom(dec_cmd_bands), cx);
                        })),
                    )
                    .child(bars)
                    .child(
                        theme::pill_button(
                            ElementId::Name(SharedString::from(format!("eq-inc-{idx}"))),
                            "+",
                            false,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.send_cmd(SetCommand::EqCustom(inc_cmd_bands), cx);
                        })),
                    )
                    .child(
                        div()
                            .w(px(44.0))
                            .flex()
                            .justify_end()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_PRIMARY))
                            .child(formatted),
                    ),
            );
        }

        theme::card()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(theme::section_label("Equalizer"))
                    .child(
                        theme::pill_button("eq-reset", "RESET", false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.send_cmd(SetCommand::EqCustom([0, 0, 0]), cx);
                            },
                        )),
                    ),
            )
            .child(preset_row)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_2()
                    .border_t_1()
                    .border_color(color(BORDER_CARD))
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_SUBTLE))
                            .child("CUSTOM 3-BAND EQ (-6 TO +6 dB)"),
                    )
                    .child(bands_col),
            )
    }

    fn render_audio_enhancements_card(
        &self,
        bass: Option<&BassState>,
        spatial: Option<&str>,
        spatial_available: &[String],
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if bass.is_none() && spatial.is_none() && spatial_available.is_empty() {
            return None;
        }

        let mut card = theme::card().child(theme::section_label("Audio Enhancements"));

        if let Some(bass) = bass {
            let mut row = div().flex().flex_wrap().items_center().gap_2().child(
                theme::pill_button("bass-off", "OFF", !bass.enabled).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.send_cmd(SetCommand::BassOff, cx);
                    },
                )),
            );

            for lvl in 1..=bass.max_level.max(1) {
                let active = bass.enabled && bass.level == lvl;
                row = row.child(
                    theme::accent_pill_button(
                        ElementId::Name(SharedString::from(format!("bass-lvl-{lvl}"))),
                        format!("LVL {lvl}"),
                        active,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.send_cmd(SetCommand::BassLevel(lvl), cx);
                    })),
                );
            }

            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_MUTED))
                            .child("Ultra Bass"),
                    )
                    .child(row),
            );
        }

        if spatial.is_some() || !spatial_available.is_empty() {
            let modes: Vec<String> = if spatial_available.is_empty() {
                vec![
                    "off".into(),
                    "fixed".into(),
                    "concert".into(),
                    "theatre".into(),
                ]
            } else {
                spatial_available.to_vec()
            };
            let current = spatial.unwrap_or("off");

            let mut row = div().flex().flex_wrap().gap_2();
            for mode in modes {
                let mode_owned = mode.clone();
                row = row.child(
                    theme::pill_button(
                        ElementId::Name(SharedString::from(format!("spatial-{mode}"))),
                        title_case(&mode),
                        current == mode,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.send_cmd(SetCommand::Spatial(mode_owned.clone()), cx);
                    })),
                );
            }

            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_MUTED))
                            .child("Spatial Audio"),
                    )
                    .child(row),
            );
        }

        Some(card)
    }

    fn render_device_controls_card(
        &self,
        state: &DeviceState,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let has_toggles = state.low_latency.is_some()
            || state.in_ear.is_some()
            || state.personal_sound.is_some();
        let has_mic = state.mic_mode.is_some() || !state.mic_mode_available.is_empty();

        if !has_toggles && !has_mic && state.leakage.is_none() {
            return None;
        }

        let mut card = theme::card().child(theme::section_label("Device Controls"));

        if let Some(enabled) = state.low_latency {
            card = card.child(self.toggle_row(
                "toggle-low-latency",
                "Low Latency Mode",
                "Reduce Bluetooth audio delay for gaming and video",
                enabled,
                cx.listener(move |this, _, _, cx| {
                    this.send_cmd(SetCommand::LowLatency(!enabled), cx);
                }),
            ));
        }

        if let Some(enabled) = state.in_ear {
            card = card.child(self.toggle_row(
                "toggle-in-ear",
                "In-Ear Detection",
                "Automatically pause playback when earbuds are removed",
                enabled,
                cx.listener(move |this, _, _, cx| {
                    this.send_cmd(SetCommand::InEar(!enabled), cx);
                }),
            ));
        }

        if let Some(enabled) = state.personal_sound {
            card = card.child(self.toggle_row(
                "toggle-personal-sound",
                "Personalized Sound",
                "Apply calibrated hearing profile compensation",
                enabled,
                cx.listener(move |this, _, _, cx| {
                    this.send_cmd(SetCommand::PersonalSound(!enabled), cx);
                }),
            ));
        }

        if has_mic {
            let modes = if state.mic_mode_available.is_empty() {
                vec!["standard".into(), "clear-voice".into()]
            } else {
                state.mic_mode_available.clone()
            };
            let current = state.mic_mode.as_deref().unwrap_or("");
            let mut row = div().flex().flex_wrap().gap_2();
            for mode in modes {
                let mode_owned = mode.clone();
                row = row.child(
                    theme::pill_button(
                        ElementId::Name(SharedString::from(format!("mic-{mode}"))),
                        title_case(&mode),
                        current == mode,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.send_cmd(SetCommand::MicMode(mode_owned.clone()), cx);
                    })),
                );
            }

            card = card.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .pt_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_MUTED))
                            .child("Microphone Mode"),
                    )
                    .child(row),
            );
        }

        if let Some(leakage) = &state.leakage {
            card = card.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .pt_1()
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_MUTED))
                            .child("Ear Tip Seal"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_PRIMARY))
                            .child(title_case(leakage)),
                    ),
            );
        }

        Some(card)
    }

    fn toggle_row(
        &self,
        id: &'static str,
        title: &'static str,
        desc: &'static str,
        on: bool,
        on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> Div {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .py_1()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(color(TEXT_PRIMARY))
                            .child(title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_SUBTLE))
                            .child(desc),
                    ),
            )
            .child(theme::toggle_switch(id, on).on_click(on_click))
    }

    fn render_footer(&self) -> Div {
        let (status_label, status_color) = match &self.feedback {
            Some((true, msg)) => (msg.clone(), TEXT_MUTED),
            Some((false, msg)) => (msg.clone(), NOTHING_RED),
            None => match &self.status {
                ConnectionStatus::Connected => ("Live RFCOMM watch stream active".into(), TEXT_MUTED),
                ConnectionStatus::DemoMode => ("Demo mode — changes stay simulated".into(), TEXT_MUTED),
                ConnectionStatus::Connecting => ("Connecting...".into(), TEXT_MUTED),
                ConnectionStatus::BinaryNotFound => ("nothingctl binary missing".into(), NOTHING_RED),
                ConnectionStatus::Disconnected(_) => ("Disconnected".into(), NOTHING_RED),
            },
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .px_3()
            .py_2()
            .rounded(px(10.0))
            .bg(color(theme::BG_CARD))
            .border_1()
            .border_color(color(BORDER_CARD))
            .child(
                div()
                    .text_xs()
                    .text_color(color(status_color))
                    .child(status_label),
            )
    }
}

impl Render for NothingApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = div()
            .flex()
            .flex_col()
            .gap_3()
            .p_5()
            .w_full()
            .child(self.render_header(cx));

        if let Some(strip) = self.render_device_strip(cx) {
            content = content.child(strip);
        }

        if let Some(banner) = self.render_banner(cx) {
            content = content.child(banner);
        }

        if let Some(state) = &self.state {
            if let Some(bat) = self.render_battery_card(state) {
                content = content.child(bat);
            }
            if let Some(nc) = &state.noise_control {
                content = content.child(self.render_anc_card(nc, cx));
            }
            if let Some(eq) = &state.eq {
                content = content.child(self.render_eq_card(eq, cx));
            }
            if let Some(enh) = self.render_audio_enhancements_card(
                state.bass.as_ref(),
                state.spatial.as_deref(),
                &state.spatial_available,
                cx,
            ) {
                content = content.child(enh);
            }
            if let Some(ctrl) = self.render_device_controls_card(state, cx) {
                content = content.child(ctrl);
            }
        }

        content = content.child(self.render_footer());

        div()
            .id("nothingctl-root")
            .size_full()
            .bg(color(BG_PRIMARY))
            .text_color(color(TEXT_PRIMARY))
            .overflow_y_scroll()
            .child(content)
    }
}

fn title_case(raw: &str) -> String {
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
