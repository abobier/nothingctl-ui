use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    AsyncApp, Context, Div, ElementId, FontWeight, Image, ImageFormat, ImageSource, MouseButton,
    SharedString, WeakEntity, Window, WindowControlArea, div, img, prelude::*, px, relative,
};

use crate::backend::{BackendEvent, BackendHandle, BackendRequest, FeedbackMessage};
use crate::i18n::{Language, save_language};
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
    app_icon: Arc<Image>,
    lang: Language,
    mode: ConnectionMode,
    status: ConnectionStatus,
    devices: Vec<DeviceSummary>,
    selected_device_id: Option<String>,
    state: Option<DeviceState>,
    feedback: Option<(bool, FeedbackMessage)>,
}

impl NothingApp {
    pub fn new(
        initial_mode: ConnectionMode,
        initial_device: Option<String>,
        bin_override: Option<PathBuf>,
        initial_lang: Language,
        cx: &mut Context<Self>,
    ) -> Self {
        let app_icon = Arc::new(Image::from_bytes(
            ImageFormat::Png,
            crate::APP_ICON_PNG.to_vec(),
        ));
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
            app_icon,
            lang: initial_lang,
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

    fn set_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        save_language(lang);
        cx.notify();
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

    fn render_titlebar(&self, _cx: &mut Context<Self>) -> Div {
        let dot_color = match &self.status {
            ConnectionStatus::Connected => CHARGING_GREEN,
            ConnectionStatus::DemoMode => NOTHING_RED,
            ConnectionStatus::Connecting => TEXT_MUTED,
            ConnectionStatus::Disconnected(_) | ConnectionStatus::BinaryNotFound => NOTHING_RED,
        };

        div()
            .h(px(44.0))
            .w_full()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .px_4()
            .bg(color(theme::BG_CARD))
            .border_b_1()
            .border_color(color(BORDER_CARD))
            .child(
                div()
                    .id("titlebar-drag")
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, |_, window, _| {
                        window.start_window_move();
                    })
                    .child(
                        img(ImageSource::Image(self.app_icon.clone()))
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(5.0)),
                    )
                    .child(
                        div()
                            .w(px(7.0))
                            .h(px(7.0))
                            .rounded(px(999.0))
                            .bg(color(dot_color)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(color(TEXT_PRIMARY))
                            .child("nothingctl UI"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .child(
                        div()
                            .id("win-minimize")
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(999.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .bg(color(BG_SURFACE))
                            .border_1()
                            .border_color(color(BORDER_CARD))
                            .hover(|s| s.bg(color(BG_SURFACE_HOVER)))
                            .window_control_area(WindowControlArea::Min)
                            .on_click(|_, window, _| {
                                window.minimize_window();
                            })
                            .child(
                                div()
                                    .w(px(10.0))
                                    .h(px(1.5))
                                    .rounded(px(1.0))
                                    .bg(color(TEXT_PRIMARY)),
                            ),
                    )
                    .child(
                        div()
                            .id("win-close")
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(999.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .bg(color(BG_SURFACE))
                            .border_1()
                            .border_color(color(BORDER_CARD))
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_PRIMARY))
                            .hover(|s| {
                                s.bg(color(NOTHING_RED))
                                    .border_color(color(NOTHING_RED))
                            })
                            .window_control_area(WindowControlArea::Close)
                            .on_click(|_, window, cx| {
                                window.remove_window();
                                cx.quit();
                            })
                            .child("×"),
                    ),
            )
    }

    fn render_toolbar(&self, cx: &mut Context<Self>) -> Div {
        let s = self.lang.strings();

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
                ConnectionStatus::Connecting => s.connecting.to_string(),
                ConnectionStatus::BinaryNotFound => s.binary_not_found_short.to_string(),
                ConnectionStatus::Disconnected(reason) => reason.clone(),
                ConnectionStatus::DemoMode => s.demo_mode.to_string(),
                ConnectionStatus::Connected => s.connected.to_string(),
            }
        };

        let mut lang_switcher = div()
            .flex()
            .items_center()
            .p(px(2.0))
            .rounded(px(999.0))
            .bg(color(BG_SURFACE))
            .border_1()
            .border_color(color(BORDER_CARD));

        for lang in Language::ALL {
            lang_switcher = lang_switcher.child(self.segmented_tab(
                ElementId::Name(SharedString::from(format!("lang-{}", lang.code()))),
                lang.short_label(),
                self.lang == lang,
                cx.listener(move |this, _, _, cx| {
                    this.set_language(lang, cx);
                }),
            ));
        }

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .pb_1()
            .child(
                div()
                    .flex_1()
                    .text_xs()
                    .text_color(color(TEXT_MUTED))
                    .child(subtitle),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(lang_switcher)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .p(px(2.0))
                            .rounded(px(999.0))
                            .bg(color(BG_SURFACE))
                            .border_1()
                            .border_color(color(BORDER_CARD))
                            .child(self.segmented_tab(
                                "mode-live",
                                s.mode_live,
                                self.mode == ConnectionMode::Live,
                                cx.listener(|this, _, _, cx| {
                                    this.switch_mode(ConnectionMode::Live, cx);
                                }),
                            ))
                            .child(self.segmented_tab(
                                "mode-demo",
                                s.mode_demo,
                                self.mode == ConnectionMode::Demo,
                                cx.listener(|this, _, _, cx| {
                                    this.switch_mode(ConnectionMode::Demo, cx);
                                }),
                            )),
                    )
                    .child(
                        theme::pill_button("btn-refresh", s.refresh, false).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.refresh(cx);
                            },
                        )),
                    ),
            )
    }

    fn segmented_tab(
        &self,
        id: impl Into<ElementId>,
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
        let s = self.lang.strings();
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
                            .child(s.binary_not_found_title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_PRIMARY))
                            .child(s.binary_not_found_install_hint),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .pt_1()
                            .child(
                                theme::accent_pill_button("banner-demo", s.try_demo_mode, true)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.switch_mode(ConnectionMode::Demo, cx);
                                    })),
                            )
                            .child(
                                theme::pill_button("banner-retry", s.retry, false).on_click(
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
                            .child(s.disconnected_title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(color(TEXT_PRIMARY))
                            .child(self.lang.disconnected_detail(reason)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .pt_1()
                            .child(
                                theme::accent_pill_button("banner-reconnect", s.reconnect, true)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.refresh(cx);
                                    })),
                            )
                            .child(
                                theme::pill_button("banner-switch-demo", s.switch_to_demo, false)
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
                        .child(s.waiting_watch_snapshot),
                ),
            ),
            _ => None,
        }
    }

    fn render_battery_card(&self, state: &DeviceState) -> Option<Div> {
        if state.battery.is_empty() {
            return None;
        }
        let s = self.lang.strings();

        let mut card = theme::card().child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(theme::section_label(s.section_battery))
                .child(
                    div()
                        .text_xs()
                        .text_color(color(TEXT_SUBTLE))
                        .child(self.lang.device_kind(&state.kind)),
                ),
        );

        if let Some(single) = state.battery.single {
            card = card.child(self.battery_tile(s.battery_single, Some(single)));
        } else {
            card = card.child(
                div()
                    .flex()
                    .gap_2p5()
                    .child(self.battery_tile(s.battery_left, state.battery.left))
                    .child(self.battery_tile(s.battery_right, state.battery.right))
                    .child(self.battery_tile(s.battery_case, state.battery.case)),
            );
        }

        Some(card)
    }

    fn battery_tile(&self, label: &'static str, cell: Option<BatteryCell>) -> Div {
        let s = self.lang.strings();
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
                                .child(s.battery_charging_badge),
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
        let s = self.lang.strings();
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
                .child(theme::section_label(s.section_noise_control))
                .child(
                    div()
                        .text_xs()
                        .text_color(color(TEXT_MUTED))
                        .child(self.lang.anc_mode_label(current)),
                ),
        );

        let mut top_row = div().flex().gap_2();
        if has_mode("off") {
            top_row = top_row.child(
                theme::pill_button("anc-off", s.anc_off, current == "off")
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
                theme::pill_button(
                    "anc-trans",
                    s.anc_transparency,
                    current == "transparency",
                )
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
            theme::accent_pill_button("anc-on", s.anc_on, is_anc_active)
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
                let label = self.lang.anc_mode_label(lvl);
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
        let s = self.lang.strings();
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
            let label = self.lang.eq_preset_label(preset);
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
        let band_names = [s.band_bass, s.band_mid, s.band_treble];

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
                            .w(px(68.0))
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
                    .child(theme::section_label(s.section_equalizer))
                    .child(
                        theme::pill_button("eq-reset", s.eq_reset, false).on_click(cx.listener(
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
                            .child(s.eq_custom_subtitle),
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
        let s = self.lang.strings();

        let mut card = theme::card().child(theme::section_label(s.section_audio_enhancements));

        if let Some(bass) = bass {
            let mut row = div().flex().flex_wrap().items_center().gap_2().child(
                theme::pill_button("bass-off", s.off_pill, !bass.enabled).on_click(cx.listener(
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
                        self.lang.bass_level_label(lvl),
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
                            .child(s.ultra_bass),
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
                        self.lang.spatial_mode_label(&mode),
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
                            .child(s.spatial_audio),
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
        let s = self.lang.strings();
        let has_toggles = state.low_latency.is_some()
            || state.in_ear.is_some()
            || state.personal_sound.is_some();
        let has_mic = state.mic_mode.is_some() || !state.mic_mode_available.is_empty();

        if !has_toggles && !has_mic && state.leakage.is_none() {
            return None;
        }

        let mut card = theme::card().child(theme::section_label(s.section_device_controls));

        if let Some(enabled) = state.low_latency {
            card = card.child(self.toggle_row(
                "toggle-low-latency",
                s.low_latency_title,
                s.low_latency_desc,
                enabled,
                cx.listener(move |this, _, _, cx| {
                    this.send_cmd(SetCommand::LowLatency(!enabled), cx);
                }),
            ));
        }

        if let Some(enabled) = state.in_ear {
            card = card.child(self.toggle_row(
                "toggle-in-ear",
                s.in_ear_title,
                s.in_ear_desc,
                enabled,
                cx.listener(move |this, _, _, cx| {
                    this.send_cmd(SetCommand::InEar(!enabled), cx);
                }),
            ));
        }

        if let Some(enabled) = state.personal_sound {
            card = card.child(self.toggle_row(
                "toggle-personal-sound",
                s.personal_sound_title,
                s.personal_sound_desc,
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
                        self.lang.mic_mode_label(&mode),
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
                            .child(s.mic_mode_label),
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
                            .child(s.ear_tip_seal),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color(TEXT_PRIMARY))
                            .child(self.lang.leakage_label(leakage)),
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
        let s = self.lang.strings();
        let (status_label, status_color) = match &self.feedback {
            Some((true, msg)) => (self.lang.feedback_text(msg), TEXT_MUTED),
            Some((false, msg)) => (self.lang.feedback_text(msg), NOTHING_RED),
            None => match &self.status {
                ConnectionStatus::Connected => (s.footer_connected.into(), TEXT_MUTED),
                ConnectionStatus::DemoMode => (s.footer_demo.into(), TEXT_MUTED),
                ConnectionStatus::Connecting => (s.footer_connecting.into(), TEXT_MUTED),
                ConnectionStatus::BinaryNotFound => (s.footer_binary_missing.into(), NOTHING_RED),
                ConnectionStatus::Disconnected(_) => (s.footer_disconnected.into(), NOTHING_RED),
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
            .child(self.render_toolbar(cx));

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
            .flex()
            .flex_col()
            .bg(color(BG_PRIMARY))
            .text_color(color(TEXT_PRIMARY))
            .child(self.render_titlebar(cx))
            .child(
                div()
                    .id("nothingctl-scroll")
                    .flex_1()
                    .w_full()
                    .overflow_y_scroll()
                    .child(content),
            )
    }
}
