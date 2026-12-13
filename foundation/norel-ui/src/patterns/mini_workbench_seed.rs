//! Example-only data for the diagnostics workbench.
use super::{DiagnosticEntry, EventSeverity, WORKBENCH_ROW_COUNT};

pub(super) const MODULES: [&str; 7] = [
    "render-engine",
    "worker-pool",
    "layout-sync",
    "tls-proxy",
    "quic-mux",
    "policy-gate",
    "sandbox-io",
];

pub(super) const MESSAGES: [&str; 8] = [
    "Frame pacing settled within 6.4ms / 渲染帧间隔稳定",
    "VirtualList viewport synchronized / 虚拟列表视口已同步",
    "HCT tonal palette projected to ThemeColor / 色板映射完成",
    "Slow TLS handshake retry detected / 检测到握手重试延迟",
    "Overlay scroll-bleed guard verified / 浮层防滚轮穿透正常",
    "IME composition buffer committed cleanly / 中文输入提交成功",
    "Worker queue depth above soft budget / 工作队列接近软阈值",
    "Strict sandbox policy rejected probe / 策略拦截未授权探测",
];

pub(super) const MESSAGES_LOWER: [&str; 8] = [
    "frame pacing settled within 6.4ms / 渲染帧间隔稳定",
    "virtuallist viewport synchronized / 虚拟列表视口已同步",
    "hct tonal palette projected to themecolor / 色板映射完成",
    "slow tls handshake retry detected / 检测到握手重试延迟",
    "overlay scroll-bleed guard verified / 浮层防滚轮穿透正常",
    "ime composition buffer committed cleanly / 中文输入提交成功",
    "worker queue depth above soft budget / 工作队列接近软阈值",
    "strict sandbox policy rejected probe / 策略拦截未授权探测",
];

/// Generates `WORKBENCH_ROW_COUNT` compact `Copy` diagnostic entries with zero per-row heap strings.
#[must_use]
pub fn generate_entries() -> Vec<DiagnosticEntry> {
    let mut entries = Vec::with_capacity(WORKBENCH_ROW_COUNT);
    for ix in 0..WORKBENCH_ROW_COUNT {
        let severity = if ix.is_multiple_of(37) {
            EventSeverity::Error
        } else if ix.is_multiple_of(13) {
            EventSeverity::Warning
        } else if ix.is_multiple_of(5) {
            EventSeverity::Success
        } else {
            EventSeverity::Info
        };

        entries.push(DiagnosticEntry {
            seq: (ix + 1) as u32,
            severity,
            module_ix: (ix % MODULES.len()) as u8,
            msg_ix: (ix % MESSAGES.len()) as u8,
            latency_ms: ((ix * 17) % 140) as u16 + 2,
            pinned: ix < 4 || ix.is_multiple_of(997),
        });
    }
    entries
}
