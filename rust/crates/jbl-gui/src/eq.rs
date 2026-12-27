// eq.rs — PipeWire EQ backend.
//
// The EQ is a `libpipewire-module-filter-chain` sink (`jbl_quantum_eq`) installed via a
// config fragment in `~/.config/pipewire/pipewire.conf.d/`. It chains 10 builtin `bq_peaking`
// biquads (31 Hz to 16 kHz, Q = 1.0), all flat by default, so the chain is transparent when no
// gain is set.
//
//   * discover()     — find the EQ node id + the EQ / JBL sink names (pw-dump + pactl).
//   * enable/disable — switch the default sink between the EQ sink and the JBL sink (pactl).
//   * apply_gains()  — push the 10 band gains through the node's `Props` param in one
//                      `pw-cli set-param` call; the filter recomputes its coefficients from
//                      the new gains while it processes audio (verified live, exact 12 dB).

use serde_json::Value;
use std::process::Command;

const EQ_NODE_NAME: &str = "jbl_quantum_eq";

#[derive(Clone)]
pub struct EqInfo {
    /// PipeWire node id of the EQ sink (target of the per-band `pw-cli set-param` calls).
    pub node_id: u64,
    /// pactl sink name of the EQ sink (the default sink when EQ is enabled).
    pub eq_sink: String,
    /// pactl sink name of the JBL hardware sink (restored when EQ is disabled).
    pub jbl_sink: String,
}

fn pw_dump() -> Option<Value> {
    let out = Command::new("pw-dump").output().ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

fn pactl(args: &[&str]) -> bool {
    Command::new("pactl")
        .args(args)
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn set_default_sink(name: &str) -> bool {
    pactl(&["set-default-sink", name])
}

/// Sink names visible to PulseAudio/PipeWire, via `pactl list sinks short`.
fn sink_names() -> Vec<String> {
    let out = match Command::new("pactl").args(["list", "sinks", "short"]).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split('\t').nth(1).map(|s| s.to_string()))
        .collect()
}

/// Find the EQ node + sink names. Returns None when the EQ is not installed.
pub fn discover() -> Option<EqInfo> {
    let dump = pw_dump()?;
    let arr = dump.as_array()?;

    let mut node_id = None;
    let mut node = None;
    for n in arr {
        if n["info"]["props"].get("node.name").and_then(Value::as_str) == Some(EQ_NODE_NAME) {
            node_id = n["id"].as_u64();
            node = Some(n);
            break;
        }
    }
    let node_id = node_id?;
    let node = node?;

    let sinks = sink_names();
    // Match the EQ sink by its exact pactl name (== the filter-chain node.name). A substring
    // match on "jbl_quantum" is unsafe: the hardware sink is named "...JBL_Quantum610...",
    // which lowercases to "...jbl_quantum610..." and would collide with it.
    let eq_sink = sinks
        .iter()
        .find(|s| s.eq_ignore_ascii_case(EQ_NODE_NAME))
        .cloned()
        .unwrap_or_else(|| EQ_NODE_NAME.to_string());
    // The JBL hardware sink is any other sink whose name mentions JBL. The old
    // `!contains("jbl_quantum")` guard excluded it for exactly the collision above.
    let jbl_sink = sinks
        .iter()
        .find(|s| {
            let l = s.to_ascii_lowercase();
            l.contains("jbl") && s.as_str() != eq_sink.as_str()
        })
        .cloned()
        .unwrap_or_default();

    if std::env::var("JBL_EQ_DEBUG").is_ok() {
        eprintln!("[jbl-eq] discovered node {node_id}");
        eprintln!("[jbl-eq] eq_sink={eq_sink} jbl_sink={jbl_sink}");
        if let Some(plist) = node["info"]["params"].as_array() {
            for p in plist {
                let desc = p["info"]
                    .as_object()
                    .map(|o| {
                        o.iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    })
                    .unwrap_or_default();
                eprintln!(
                    "[jbl-eq]   param {}: {desc}",
                    p["id"].as_u64().unwrap_or(0)
                );
            }
        }
    }

    Some(EqInfo {
        node_id,
        eq_sink,
        jbl_sink,
    })
}

/// Route audio through the EQ (make it the default sink).
pub fn enable(info: &EqInfo) -> bool {
    set_default_sink(&info.eq_sink)
}

/// Bypass the EQ (restore the JBL hardware sink as default).
pub fn disable(info: &EqInfo) -> bool {
    if info.jbl_sink.is_empty() {
        return false;
    }
    set_default_sink(&info.jbl_sink)
}

/// Apply 10 per-band gains (dB) to the live EQ node.
///
/// The builtin filter-chain exposes every biquad control through the node's `Props` param as a
/// flat `[name, value, ...]` list, so all ten band gains go out in one
/// `pw-cli set-param <node> Props` call. The filter picks the new gains up while it processes
/// audio — no restart needed. Verified live: a 1 kHz tone measured exactly 12 dB quieter when
/// band 5 went from +12 dB to 0 dB.
pub fn apply_gains(info: &EqInfo, gains: &[f32; 10]) -> bool {
    let mut params: Vec<Value> = Vec::with_capacity(gains.len() * 2);
    for (i, db) in gains.iter().enumerate() {
        params.push(Value::String(format!("eq_band_{i}:Gain")));
        params.push(Value::from(*db as f64));
    }
    let props = serde_json::json!({ "params": params });
    let node = info.node_id.to_string();
    let ok = Command::new("pw-cli")
        .args(["set-param", &node, "Props", &props.to_string()])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if std::env::var("JBL_EQ_DEBUG").is_ok() {
        eprintln!("[jbl-eq] apply_gains node {node} ok={ok}: {props}");
    }
    ok
}