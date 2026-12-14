use std::collections::VecDeque;

use norel_ui::{
    FieldErrors, FormValidate, PageSlice, RecordCoordinator, require_non_empty, require_range,
};

pub const TELEMETRY_WINDOW: usize = 36;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceStatus {
    Online,
    Offline,
    Fault,
}

impl DeviceStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Online => "Online",
            Self::Offline => "Offline",
            Self::Fault => "Fault",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusFilter {
    #[default]
    All,
    Online,
    Fault,
    Offline,
}

impl StatusFilter {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Online => "online",
            Self::Fault => "fault",
            Self::Offline => "offline",
        }
    }

    pub fn from_slug(s: &str) -> Self {
        match s {
            "online" => Self::Online,
            "fault" => Self::Fault,
            "offline" => Self::Offline,
            _ => Self::All,
        }
    }

    pub const fn matches(self, status: DeviceStatus) -> bool {
        match self {
            Self::All => true,
            Self::Online => matches!(status, DeviceStatus::Online),
            Self::Fault => matches!(status, DeviceStatus::Fault),
            Self::Offline => matches!(status, DeviceStatus::Offline),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerMode {
    Eco,
    Balanced,
    Performance,
}

impl PowerMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Eco => "Eco (Low Thermal)",
            Self::Balanced => "Balanced",
            Self::Performance => "Performance",
        }
    }

    pub const fn temp_bias(self) -> f64 {
        match self {
            Self::Eco => -5.5,
            Self::Balanced => 0.0,
            Self::Performance => 7.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceRecord {
    pub id: String,
    pub label: String,
    pub subsystem: String,
    pub status: DeviceStatus,
    pub sample_rate_hz: u32,
    pub max_temp_c: f32,
    pub power_mode: PowerMode,
    pub alerts_enabled: bool,
    pub alert_threshold_c: Option<f32>,
}

impl DeviceRecord {
    pub fn matches_query(&self, query: &str, filter: StatusFilter) -> bool {
        if !filter.matches(self.status) {
            return false;
        }
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        self.id.to_lowercase().contains(&q)
            || self.label.to_lowercase().contains(&q)
            || self.subsystem.to_lowercase().contains(&q)
            || self.status.label().to_lowercase().contains(&q)
    }
}

impl FormValidate for DeviceRecord {
    fn validate(&self) -> FieldErrors {
        let mut errs = FieldErrors::new();
        require_non_empty(&mut errs, "label", &self.label, "Device alias is required");
        require_range(
            &mut errs,
            "sample_rate_hz",
            self.sample_rate_hz,
            1,
            100,
            "Sample rate must be between 1 and 100 Hz",
        );
        require_range(
            &mut errs,
            "max_temp_c",
            self.max_temp_c,
            35.0,
            95.0,
            "Thermal ceiling must be between 35°C and 95°C",
        );
        if self.alerts_enabled {
            match self.alert_threshold_c {
                None => errs.insert(
                    "alert_threshold_c",
                    "Enter an alert threshold while thermal alerts are enabled",
                ),
                Some(th) if !(25.0..=95.0).contains(&th) => errs.insert(
                    "alert_threshold_c",
                    "Alert threshold must be between 25°C and 95°C",
                ),
                Some(th) if th > self.max_temp_c => errs.insert(
                    "alert_threshold_c",
                    "Alert threshold cannot exceed the thermal ceiling",
                ),
                Some(_) => {}
            }
        }
        errs
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TelemetryPoint {
    pub tick: u64,
    pub label: String,
    pub temp_c: f64,
    pub load_pct: f64,
    pub voltage_v: f64,
    pub latency_ms: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TelemetrySnapshot {
    pub device_id: String,
    pub status: DeviceStatus,
    pub points: Vec<TelemetryPoint>,
    pub latest_temp_c: f64,
    pub latest_load_pct: f64,
    pub latest_voltage_v: f64,
    pub latest_latency_ms: f64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceLogEntry {
    pub seq: u64,
    pub severity: &'static str,
    pub timestamp: String,
    pub message: String,
}

/// Deterministic in-memory telemetry simulator (zero real hardware, zero control commands).
#[derive(Clone, Debug)]
pub struct SimulatedFleet {
    tick: u64,
    history: VecDeque<TelemetryPoint>,
}

impl SimulatedFleet {
    pub fn new(initial: &DeviceRecord) -> Self {
        let mut sim = Self {
            tick: 0,
            history: VecDeque::with_capacity(TELEMETRY_WINDOW),
        };
        for _ in 0..16 {
            let _ = sim.step(initial);
        }
        sim
    }

    pub fn reseed(&mut self, device: &DeviceRecord) -> TelemetrySnapshot {
        self.history.clear();
        let mut snap = self.step(device);
        for _ in 0..15 {
            snap = self.step(device);
        }
        snap
    }

    pub fn step(&mut self, device: &DeviceRecord) -> TelemetrySnapshot {
        self.tick = self.tick.saturating_add(1);
        let phase = (self.tick as f64) * 0.35 + (device.id.len() as f64) * 0.7;
        let (temp, load, volt, lat) = match device.status {
            DeviceStatus::Offline => (24.0, 0.0, 0.0, 0.0),
            DeviceStatus::Online => (
                (44.0 + device.power_mode.temp_bias() + phase.sin() * 4.2).clamp(25.0, 95.0),
                (38.0 + (phase * 0.8).cos() * 14.0 + (device.sample_rate_hz as f64) * 0.25)
                    .clamp(5.0, 98.0),
                24.0 + (phase * 0.5).sin() * 0.18,
                (1.8 + (phase * 1.1).sin().abs() * 1.9).clamp(0.5, 25.0),
            ),
            DeviceStatus::Fault => (
                (79.5 + phase.sin() * 5.5).clamp(60.0, 98.0),
                (88.0 + (phase * 1.4).cos() * 8.0).clamp(60.0, 100.0),
                21.4 + (phase * 0.7).sin() * 0.65,
                (14.5 + (phase * 1.7).sin().abs() * 9.0).clamp(8.0, 45.0),
            ),
        };
        let pt = TelemetryPoint {
            tick: self.tick,
            label: format!("T+{:03}", self.tick),
            temp_c: temp,
            load_pct: load,
            voltage_v: volt,
            latency_ms: lat,
        };
        if self.history.len() >= TELEMETRY_WINDOW {
            let _ = self.history.pop_front();
        }
        self.history.push_back(pt.clone());
        TelemetrySnapshot {
            device_id: device.id.clone(),
            status: device.status,
            points: self.history.iter().cloned().collect(),
            latest_temp_c: pt.temp_c,
            latest_load_pct: pt.load_pct,
            latest_voltage_v: pt.voltage_v,
            latest_latency_ms: pt.latency_ms,
        }
    }
}

pub fn sample_devices() -> Vec<DeviceRecord> {
    vec![
        DeviceRecord {
            id: "arm-ctrl-01".into(),
            label: "6-Axis Arm Controller".into(),
            subsystem: "Motion".into(),
            status: DeviceStatus::Online,
            sample_rate_hz: 20,
            max_temp_c: 75.0,
            power_mode: PowerMode::Balanced,
            alerts_enabled: true,
            alert_threshold_c: Some(68.0),
        },
        DeviceRecord {
            id: "lidar-front-02".into(),
            label: "Front Solid-State LiDAR".into(),
            subsystem: "Perception".into(),
            status: DeviceStatus::Online,
            sample_rate_hz: 30,
            max_temp_c: 70.0,
            power_mode: PowerMode::Performance,
            alerts_enabled: true,
            alert_threshold_c: Some(64.0),
        },
        DeviceRecord {
            id: "bms-pack-03".into(),
            label: "48V Battery Pack BMS".into(),
            subsystem: "Power".into(),
            status: DeviceStatus::Fault,
            sample_rate_hz: 10,
            max_temp_c: 65.0,
            power_mode: PowerMode::Eco,
            alerts_enabled: true,
            alert_threshold_c: Some(58.0),
        },
        DeviceRecord {
            id: "imu-core-04".into(),
            label: "Redundant IMU Core".into(),
            subsystem: "Navigation".into(),
            status: DeviceStatus::Online,
            sample_rate_hz: 50,
            max_temp_c: 72.0,
            power_mode: PowerMode::Balanced,
            alerts_enabled: false,
            alert_threshold_c: None,
        },
        DeviceRecord {
            id: "thermal-cam-05".into(),
            label: "LWIR Thermal Imager".into(),
            subsystem: "Perception".into(),
            status: DeviceStatus::Offline,
            sample_rate_hz: 15,
            max_temp_c: 68.0,
            power_mode: PowerMode::Eco,
            alerts_enabled: false,
            alert_threshold_c: None,
        },
        DeviceRecord {
            id: "nav-edge-06".into(),
            label: "SLAM Compute Node".into(),
            subsystem: "Compute".into(),
            status: DeviceStatus::Online,
            sample_rate_hz: 25,
            max_temp_c: 85.0,
            power_mode: PowerMode::Performance,
            alerts_enabled: true,
            alert_threshold_c: Some(78.0),
        },
    ]
}

pub fn build_device_coordinator(
    devices: Vec<DeviceRecord>,
) -> (RecordCoordinator<String, DeviceRecord>, DeviceRecord) {
    RecordCoordinator::new(
        devices,
        |d: &DeviceRecord| d.id.clone(),
        || DeviceRecord {
            id: "new-dev".into(),
            label: String::new(),
            subsystem: "General".into(),
            status: DeviceStatus::Offline,
            sample_rate_hz: 10,
            max_temp_c: 70.0,
            power_mode: PowerMode::Balanced,
            alerts_enabled: false,
            alert_threshold_c: None,
        },
    )
}

/// Generates a deterministic page of simulated device events (up to 3 pages of 6 rows).
pub fn simulated_event_page(device_id: &str, page: usize) -> PageSlice<DeviceLogEntry, usize> {
    const PAGE_SIZE: usize = 6;
    const MAX_PAGES: usize = 3;
    let start = page * PAGE_SIZE;
    let templates = [
        ("INFO", "Telemetry frame synchronized within jitter budget"),
        ("INFO", "Watchdog heartbeat acknowledged"),
        ("WARN", "Bus voltage dipped 0.4V under peak actuator load"),
        (
            "INFO",
            "Parameter checksum verified against simulated shadow",
        ),
        ("WARN", "Thermal margin below 10°C nominal cushion"),
        ("INFO", "Diagnostic self-test completed cleanly"),
    ];
    let items = (0..PAGE_SIZE)
        .map(|i| {
            let seq = (start + i + 1) as u64;
            let (sev, msg) = templates[(start + i) % templates.len()];
            DeviceLogEntry {
                seq,
                severity: sev,
                timestamp: format!("12:{:02}:{:02}", (seq / 6) % 60, (seq * 7) % 60),
                message: format!("[{device_id}] {msg}"),
            }
        })
        .collect();
    let next_cursor = (page + 1 < MAX_PAGES).then_some(page + 1);
    PageSlice::new(items, next_cursor)
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
