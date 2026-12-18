use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::thread;

use serde_json::Value;

use crate::model::{
    ConnectionMode, ConnectionStatus, DeviceState, DeviceSummary, SetCommand, WatchMessage,
    parse_list_output, parse_status_json, parse_watch_line,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FeedbackMessage {
    DemoActive,
    BinaryNotFound,
    WatchAck(String),
    WatchError(String),
    DemoCommand(String),
    SetCommandOk(String),
    SetCommandFailed(String),
    BinaryUnavailable,
    InvokeFailed(String),
    SwitchedDevice(String),
}

#[derive(Debug, Clone)]
pub enum BackendEvent {
    DevicesListed(Vec<DeviceSummary>),
    StateUpdated(DeviceState),
    StatusChanged(ConnectionStatus),
    CommandFeedback { ok: bool, message: FeedbackMessage },
}

#[derive(Debug, Clone)]
pub enum BackendRequest {
    SwitchMode(ConnectionMode),
    SelectDevice(Option<String>),
    Refresh,
    SendCommand(SetCommand),
    Shutdown,
}

enum WorkerMsg {
    Request(BackendRequest),
    WatchStdout { generation: u64, line: String },
    WatchExited { generation: u64, detail: String },
}

pub struct BackendHandle {
    tx: mpsc::Sender<WorkerMsg>,
    worker: Option<thread::JoinHandle<()>>,
}

impl BackendHandle {
    pub fn spawn(
        initial_mode: ConnectionMode,
        initial_device: Option<String>,
        bin_override: Option<PathBuf>,
    ) -> (Self, async_channel::Receiver<BackendEvent>) {
        let (event_tx, event_rx) = async_channel::unbounded();
        let (worker_tx, worker_rx) = mpsc::channel();
        let internal_tx = worker_tx.clone();

        let worker = thread::Builder::new()
            .name("nothingctl-backend".into())
            .spawn(move || {
                run_worker(
                    initial_mode,
                    initial_device,
                    bin_override,
                    worker_rx,
                    internal_tx,
                    event_tx,
                );
            })
            .expect("failed to spawn backend worker thread");

        (
            Self {
                tx: worker_tx,
                worker: Some(worker),
            },
            event_rx,
        )
    }

    pub fn send(&self, req: BackendRequest) {
        let _ = self.tx.send(WorkerMsg::Request(req));
    }
}

impl Drop for BackendHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(WorkerMsg::Request(BackendRequest::Shutdown));
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

pub fn resolve_nothingctl_bin(override_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = override_path
        && path.is_file()
    {
        return Some(path.to_path_buf());
    }

    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join("nothingctl");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    if let Some(home) = env::var_os("HOME") {
        let cargo_bin = PathBuf::from(home).join(".cargo/bin/nothingctl");
        if cargo_bin.is_file() {
            return Some(cargo_bin);
        }
    }

    None
}

struct ActiveWatch {
    generation: u64,
    child: Child,
    stdin: Option<ChildStdin>,
}

fn stop_watch(active: &mut Option<ActiveWatch>) {
    if let Some(mut watch) = active.take() {
        drop(watch.stdin.take());
        let _ = watch.child.kill();
        let _ = watch.child.wait();
    }
}

struct WorkerState {
    mode: ConnectionMode,
    selected_device: Option<String>,
    bin_override: Option<PathBuf>,
    resolved_bin: Option<PathBuf>,
    active_watch: Option<ActiveWatch>,
    generation: u64,
    demo_devices: Vec<DeviceState>,
    demo_index: usize,
    internal_tx: mpsc::Sender<WorkerMsg>,
    event_tx: async_channel::Sender<BackendEvent>,
}

impl WorkerState {
    fn emit(&self, ev: BackendEvent) {
        let _ = self.event_tx.send_blocking(ev);
    }

    fn enter_demo_mode(&mut self) {
        stop_watch(&mut self.active_watch);
        self.mode = ConnectionMode::Demo;

        if let Some(target) = &self.selected_device
            && let Some(idx) = self
                .demo_devices
                .iter()
                .position(|d| d.device.eq_ignore_ascii_case(target))
        {
            self.demo_index = idx;
        }

        self.emit(BackendEvent::DevicesListed(DeviceState::demo_summaries()));
        self.emit(BackendEvent::StatusChanged(ConnectionStatus::DemoMode));
        self.emit(BackendEvent::StateUpdated(
            self.demo_devices[self.demo_index].clone(),
        ));
        self.emit(BackendEvent::CommandFeedback {
            ok: true,
            message: FeedbackMessage::DemoActive,
        });
    }

    fn enter_live_mode(&mut self) {
        stop_watch(&mut self.active_watch);
        self.mode = ConnectionMode::Live;

        let bin = resolve_nothingctl_bin(self.bin_override.as_deref());
        self.resolved_bin = bin.clone();

        let Some(bin_path) = bin else {
            self.emit(BackendEvent::DevicesListed(Vec::new()));
            self.emit(BackendEvent::StatusChanged(ConnectionStatus::BinaryNotFound));
            self.emit(BackendEvent::CommandFeedback {
                ok: false,
                message: FeedbackMessage::BinaryNotFound,
            });
            return;
        };

        self.emit(BackendEvent::StatusChanged(ConnectionStatus::Connecting));

        let devices = match run_list(&bin_path) {
            Ok(list) => list,
            Err(err) => {
                self.emit(BackendEvent::DevicesListed(Vec::new()));
                self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
                    if err.is_empty() {
                        "nothingctl list failed".to_string()
                    } else {
                        err
                    },
                )));
                return;
            }
        };
        self.emit(BackendEvent::DevicesListed(devices.clone()));

        if devices.is_empty() {
            self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
                "No paired Nothing/CMF device found via nothingctl list".to_string(),
            )));
            return;
        }

        let target = if let Some(sel) = &self.selected_device {
            devices.iter().find(|d| {
                d.id == *sel
                    || d.address.as_deref() == Some(sel.as_str())
                    || d.name.eq_ignore_ascii_case(sel)
            })
        } else {
            devices
                .iter()
                .find(|d| d.connected)
                .or_else(|| devices.first())
        };

        let Some(target) = target else {
            let requested = self.selected_device.as_deref().unwrap_or("device");
            self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
                format!("Device not found in nothingctl list: {requested}"),
            )));
            return;
        };

        self.selected_device = Some(target.id.clone());

        if !target.connected {
            self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
                format!("{} is not connected", target.name),
            )));
            return;
        }

        match run_status_json(&bin_path, self.selected_device.as_deref()) {
            Ok(state) => {
                self.emit(BackendEvent::StateUpdated(state));
                self.emit(BackendEvent::StatusChanged(ConnectionStatus::Connected));
            }
            Err(err) => {
                self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
                    if err.is_empty() {
                        "Failed to read device status".to_string()
                    } else {
                        err
                    },
                )));
                return;
            }
        }

        self.start_watch(&bin_path);
    }

    fn start_watch(&mut self, bin_path: &Path) {
        stop_watch(&mut self.active_watch);
        self.generation += 1;
        let generation = self.generation;

        let mut cmd = Command::new(bin_path);
        cmd.arg("watch");
        if let Some(dev) = &self.selected_device {
            cmd.args(["--device", dev]);
        }
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(err) => {
                self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
                    format!("Failed to start nothingctl watch: {err}"),
                )));
                return;
            }
        };

        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        let tx_out = self.internal_tx.clone();
        thread::Builder::new()
            .name(format!("nothingctl-watch-out-{generation}"))
            .spawn(move || {
                let stderr_handle = stderr.map(|mut err_pipe| {
                    thread::spawn(move || {
                        let mut buf = String::new();
                        let _ = err_pipe.read_to_string(&mut buf);
                        buf
                    })
                });

                if let Some(out) = stdout {
                    let reader = BufReader::new(out);
                    for line in reader.lines().map_while(Result::ok) {
                        if tx_out
                            .send(WorkerMsg::WatchStdout { generation, line })
                            .is_err()
                        {
                            break;
                        }
                    }
                }

                let stderr_text = stderr_handle
                    .and_then(|h| h.join().ok())
                    .unwrap_or_default();
                let detail = stderr_text
                    .lines()
                    .rev()
                    .find(|l| !l.trim().is_empty())
                    .map(|l| l.trim().to_string())
                    .unwrap_or_else(|| "nothingctl watch stream closed".to_string());

                let _ = tx_out.send(WorkerMsg::WatchExited { generation, detail });
            })
            .ok();

        self.active_watch = Some(ActiveWatch {
            generation,
            child,
            stdin,
        });
    }

    fn handle_watch_stdout(&mut self, generation: u64, line: &str) {
        if self
            .active_watch
            .as_ref()
            .is_none_or(|w| w.generation != generation)
        {
            return;
        }

        match parse_watch_line(line) {
            WatchMessage::State(state) => {
                self.emit(BackendEvent::StatusChanged(ConnectionStatus::Connected));
                self.emit(BackendEvent::StateUpdated(state));
            }
            WatchMessage::Ack { cmd } => {
                self.emit(BackendEvent::CommandFeedback {
                    ok: true,
                    message: FeedbackMessage::WatchAck(cmd),
                });
            }
            WatchMessage::Error { message } => {
                self.emit(BackendEvent::CommandFeedback {
                    ok: false,
                    message: FeedbackMessage::WatchError(message),
                });
            }
            WatchMessage::Disconnected => {
                self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
                    "Bluetooth device disconnected".to_string(),
                )));
            }
            WatchMessage::Unknown(_) => {}
        }
    }

    fn handle_watch_exited(&mut self, generation: u64, detail: String) {
        if self
            .active_watch
            .as_ref()
            .is_none_or(|w| w.generation != generation)
        {
            return;
        }

        if let Some(mut w) = self.active_watch.take() {
            let _ = w.child.wait();
        }

        if let Some(bin_path) = &self.resolved_bin
            && let Ok(devices) = run_list(bin_path)
        {
            self.emit(BackendEvent::DevicesListed(devices.clone()));
            let is_still_connected = self.selected_device.as_ref().is_some_and(|sel| {
                devices
                    .iter()
                    .any(|d| d.connected && (d.id == *sel || d.name == *sel))
            });
            if is_still_connected
                && let Ok(state) = run_status_json(bin_path, self.selected_device.as_deref())
            {
                self.emit(BackendEvent::StateUpdated(state));
                self.emit(BackendEvent::StatusChanged(ConnectionStatus::Connected));
                return;
            }
        }

        self.emit(BackendEvent::StatusChanged(ConnectionStatus::Disconnected(
            detail,
        )));
    }

    fn handle_send_command(&mut self, cmd: SetCommand) {
        match self.mode {
            ConnectionMode::Demo => {
                self.demo_devices[self.demo_index].apply_command(&cmd);
                self.emit(BackendEvent::StateUpdated(
                    self.demo_devices[self.demo_index].clone(),
                ));
                self.emit(BackendEvent::CommandFeedback {
                    ok: true,
                    message: FeedbackMessage::DemoCommand(cmd.to_watch_line()),
                });
            }
            ConnectionMode::Live => {
                let watch_line = cmd.to_watch_line();
                if let Some(watch) = &mut self.active_watch
                    && let Some(stdin) = &mut watch.stdin
                    && writeln!(stdin, "{watch_line}").is_ok()
                    && stdin.flush().is_ok()
                {
                    return;
                }

                // Fallback to `nothingctl set ...` when watch stdin is unavailable.
                let Some(bin_path) = self.resolved_bin.clone() else {
                    self.emit(BackendEvent::CommandFeedback {
                        ok: false,
                        message: FeedbackMessage::BinaryUnavailable,
                    });
                    return;
                };

                let mut proc_cmd = Command::new(&bin_path);
                proc_cmd.arg("set");
                if let Some(dev) = &self.selected_device {
                    proc_cmd.args(["--device", dev]);
                }
                proc_cmd.args(cmd.to_set_args());

                match proc_cmd.output() {
                    Ok(out) if out.status.success() => {
                        self.emit(BackendEvent::CommandFeedback {
                            ok: true,
                            message: FeedbackMessage::SetCommandOk(watch_line),
                        });
                        if let Ok(state) =
                            run_status_json(&bin_path, self.selected_device.as_deref())
                        {
                            self.emit(BackendEvent::StatusChanged(ConnectionStatus::Connected));
                            self.emit(BackendEvent::StateUpdated(state));
                        }
                    }
                    Ok(out) => {
                        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                        self.emit(BackendEvent::CommandFeedback {
                            ok: false,
                            message: FeedbackMessage::SetCommandFailed(if err.is_empty() {
                                watch_line
                            } else {
                                err
                            }),
                        });
                    }
                    Err(err) => {
                        self.emit(BackendEvent::CommandFeedback {
                            ok: false,
                            message: FeedbackMessage::InvokeFailed(err.to_string()),
                        });
                    }
                }
            }
        }
    }

    fn handle_select_device(&mut self, device: Option<String>) {
        self.selected_device = device.clone();
        match self.mode {
            ConnectionMode::Demo => {
                if let Some(target) = device
                    && let Some(idx) = self
                        .demo_devices
                        .iter()
                        .position(|d| d.device == target || d.address.as_deref() == Some(&target))
                {
                    self.demo_index = idx;
                    self.emit(BackendEvent::StateUpdated(
                        self.demo_devices[self.demo_index].clone(),
                    ));
                    self.emit(BackendEvent::CommandFeedback {
                        ok: true,
                        message: FeedbackMessage::SwitchedDevice(
                            self.demo_devices[idx].device.clone(),
                        ),
                    });
                }
            }
            ConnectionMode::Live => {
                self.enter_live_mode();
            }
        }
    }
}

fn run_worker(
    initial_mode: ConnectionMode,
    initial_device: Option<String>,
    bin_override: Option<PathBuf>,
    rx: mpsc::Receiver<WorkerMsg>,
    internal_tx: mpsc::Sender<WorkerMsg>,
    event_tx: async_channel::Sender<BackendEvent>,
) {
    let mut state = WorkerState {
        mode: initial_mode,
        selected_device: initial_device,
        bin_override,
        resolved_bin: None,
        active_watch: None,
        generation: 0,
        demo_devices: DeviceState::demo_presets(),
        demo_index: 0,
        internal_tx,
        event_tx,
    };

    match initial_mode {
        ConnectionMode::Demo => state.enter_demo_mode(),
        ConnectionMode::Live => state.enter_live_mode(),
    }

    while let Ok(msg) = rx.recv() {
        match msg {
            WorkerMsg::Request(req) => match req {
                BackendRequest::SwitchMode(ConnectionMode::Demo) => state.enter_demo_mode(),
                BackendRequest::SwitchMode(ConnectionMode::Live) => state.enter_live_mode(),
                BackendRequest::SelectDevice(dev) => state.handle_select_device(dev),
                BackendRequest::Refresh => match state.mode {
                    ConnectionMode::Demo => state.enter_demo_mode(),
                    ConnectionMode::Live => state.enter_live_mode(),
                },
                BackendRequest::SendCommand(cmd) => state.handle_send_command(cmd),
                BackendRequest::Shutdown => {
                    stop_watch(&mut state.active_watch);
                    break;
                }
            },
            WorkerMsg::WatchStdout { generation, line } => {
                state.handle_watch_stdout(generation, &line);
            }
            WorkerMsg::WatchExited { generation, detail } => {
                state.handle_watch_exited(generation, detail);
            }
        }
    }

    stop_watch(&mut state.active_watch);
}

fn run_list(bin_path: &Path) -> Result<Vec<DeviceSummary>, String> {
    let out = Command::new(bin_path)
        .arg("list")
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    Ok(parse_list_output(&text))
}

fn run_status_json(bin_path: &Path, device: Option<&str>) -> Result<DeviceState, String> {
    let mut cmd = Command::new(bin_path);
    cmd.args(["status", "--json"]);
    if let Some(dev) = device {
        cmd.args(["--device", dev]);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let val: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    Ok(parse_status_json(&val))
}
