//! JBL Quantum for Linux — CLI. Talks to the Quantum610/910 dongle over hidraw.

use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{Parser, Subcommand};
use jbl_core::device::Device;
use jbl_core::presets;
use jbl_core::protocol::feature;

#[derive(Parser)]
#[command(
    name = "jbl",
    version,
    about = "Control the JBL Quantum 610/910 dongle over hidraw.",
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Battery, mute, link, balance, lighting, versions, serial
    Status,
    /// Battery percentage only
    Battery,
    /// Hardware + firmware version
    Version,
    /// Serial / lot string
    Serial,
    /// Earcup logo lighting
    Light {
        #[command(subcommand)]
        sub: LightSub,
    },
    /// Sidetone level 0..255
    Sidetone { value: u8 },
    /// Standby timer (minutes) 0..255
    Standby { value: u8 },
    /// Boom-mic LED 0/1
    Led { value: u8 },
    /// Live interrupt-event log (0 = forever)
    Monitor {
        #[arg(default_value_t = 0)]
        seconds: i32,
    },
}

#[derive(Subcommand)]
enum LightSub {
    On,
    Off,
    State,
    /// Solid color R G B
    Color { r: u8, g: u8, b: u8 },
    /// Stock preset: survival | dystopia | sniper | spectrum
    Preset { name: String },
    /// Factory "SOUND IS SURVIVAL"
    Factory,
    /// Software spectrum: solid hue step (interval s, optional duration s)
    Cycle {
        #[arg(default_value_t = 0.15)]
        interval: f64,
        #[arg(default_value_t = 0.0)]
        duration: f64,
    },
}

fn open() -> Result<Device, ExitCode> {
    Device::open().map_err(|_| {
        eprintln!(
            "error: JBL Quantum dongle not found (0ecb:205c/2088).\n \
             Plug in the dongle, or fix permissions:\n \
             \x20 sudo install -m644 tools/99-jbl-quantum.rules /etc/udev/rules.d/\n \
             \x20 sudo udevadm control --reload && sudo udevadm trigger"
        );
        ExitCode::FAILURE
    })
}

fn ok_str(b: bool) -> &'static str {
    if b {
        "ok"
    } else {
        "FAIL"
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Status => cmd_status(),
        Cmd::Battery => cmd_battery(),
        Cmd::Version => cmd_version(),
        Cmd::Serial => cmd_serial(),
        Cmd::Light { sub } => cmd_light(sub),
        Cmd::Sidetone { value } => cmd_simple_set(value, feature::SIDETONE_SET, "sidetone"),
        Cmd::Standby { value } => cmd_simple_set(value, feature::STANDBY, "standby"),
        Cmd::Led { value } => cmd_led(value),
        Cmd::Monitor { seconds } => cmd_monitor(seconds),
    }
}

fn cmd_status() -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    let s = dev.status();
    println!("\n\x1b[1mJBL Quantum — status\x1b[0m");
    println!("----------------------------------------");
    match s.battery {
        Some(b) => println!("  Battery      : {:3}%", b),
        None => println!("  Battery      : n/a"),
    }
    if let Some(m) = s.mute {
        println!(
            "  Mic mute     : {}",
            if m != 0 { "unmuted" } else { "MUTED" }
        );
    }
    if let Some(l) = s.link {
        println!(
            "  Link         : {}",
            if l != 0 { "connected" } else { "off / out of range" }
        );
    }
    if let Some(v) = s.balance {
        let label = if v == 0 {
            "full Game"
        } else if v == 16 {
            "full Chat"
        } else {
            "mid"
        };
        println!("  Game/Chat    : {:2}  ({})", v, label);
    }
    if let Some(ls) = s.lighting {
        println!(
            "  Lighting     : {}",
            if ls != 0 { "on" } else { "off" }
        );
    }
    if let Some(st) = s.sidetone {
        println!("  Sidetone     : {}", st);
    }
    if let Some(sb) = s.standby {
        println!("  Standby      : {}", sb);
    }
    if let Some((maj, min)) = s.hw {
        println!("  HW version   : {}.{}", maj, min);
    }
    if let Some((a, b, c)) = s.fw {
        println!("  FW version   : {}.{}.{}", a, b, c);
    }
    if let Some(ser) = s.serial {
        println!("  Serial       : {}", ser);
    }
    println!("\n  device: {}", s.path);
    ExitCode::SUCCESS
}

fn cmd_battery() -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    match dev.status().battery {
        Some(b) => {
            println!("battery: {}%", b);
            ExitCode::SUCCESS
        }
        None => {
            eprintln!("battery: n/a");
            ExitCode::FAILURE
        }
    }
}

fn cmd_version() -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    let s = dev.status();
    match s.hw {
        Some((maj, min)) => println!("HW: {}.{}", maj, min),
        None => eprintln!("HW: n/a"),
    }
    match s.fw {
        Some((a, b, c)) => println!("FW: {}.{}.{}", a, b, c),
        None => eprintln!("FW: n/a"),
    }
    ExitCode::SUCCESS
}

fn cmd_serial() -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    match dev.status().serial {
        Some(ser) => println!("serial: {}", ser),
        None => {
            eprintln!("serial: n/a");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn cmd_simple_set(value: u8, rid: u8, label: &str) -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    let ok = dev.set_feature(rid, &[value]);
    println!("{} = {}: {}", label, value, ok_str(ok));
    ExitCode::SUCCESS
}

fn cmd_led(value: u8) -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    let ok = dev.led(value != 0);
    println!(
        "boom LED {}: {}",
        if value != 0 { "on" } else { "off" },
        ok_str(ok)
    );
    ExitCode::SUCCESS
}

fn cmd_light(sub: LightSub) -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    match sub {
        LightSub::On => {
            println!("lighting on:  {}", ok_str(dev.light_set(true)));
            ExitCode::SUCCESS
        }
        LightSub::Off => {
            println!("lighting off: {}", ok_str(dev.light_set(false)));
            ExitCode::SUCCESS
        }
        LightSub::State => match dev.light_state() {
            Some(s) => {
                println!(
                    "state: {} ({})",
                    s,
                    if s != 0 { "on" } else { "off" }
                );
                ExitCode::SUCCESS
            }
            None => ExitCode::FAILURE,
        },
        LightSub::Color { r, g, b } => {
            println!(
                "solid RGB({},{},{}): {}",
                r,
                g,
                b,
                ok_str(dev.light_color(r, g, b))
            );
            ExitCode::SUCCESS
        }
        LightSub::Preset { name } => match presets::find(&name) {
            Some(p) => {
                dev.apply_frames(p.speed, p.frames);
                println!("preset '{}' applied.", p.name);
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("unknown preset '{}'", name);
                ExitCode::FAILURE
            }
        },
        LightSub::Factory => {
            dev.apply_frames(100, presets::FACTORY);
            println!("factory preset applied.");
            ExitCode::SUCCESS
        }
        LightSub::Cycle { interval, duration } => {
            println!(
                "software spectrum: SOLID hue step every {:.2}s (Ctrl-C to stop).",
                interval
            );
            let mut hue = 0.0f64;
            let t0 = Instant::now();
            let step = Duration::from_secs_f64(interval.max(0.01));
            loop {
                let (r, g, b) = presets::hsv_to_rgb(hue);
                dev.light_color(r, g, b);
                hue = (hue + 6.0) % 360.0;
                std::thread::sleep(step);
                if duration > 0.0 && t0.elapsed().as_secs_f64() >= duration {
                    break;
                }
            }
            ExitCode::SUCCESS
        }
    }
}

fn cmd_monitor(seconds: i32) -> ExitCode {
    let dev = match open() {
        Ok(d) => d,
        Err(e) => return e,
    };
    println!(
        "monitoring interrupt events on {} (Ctrl-C to stop)...",
        dev.path()
    );
    let t_end = if seconds > 0 {
        Some(Instant::now() + Duration::from_secs(seconds as u64))
    } else {
        None
    };
    loop {
        if let Some(p) = dev.read_event(250) {
            let (name, val) = Device::decode_event(&p).unwrap_or(("unknown", None));
            match val {
                Some(v) => println!("  [{:02}] id=0x{:02X}  {:12} {}", p.len(), p[0], name, v),
                None => println!("  [{:02}] id=0x{:02X}  {}", p.len(), p[0], name),
            }
        }
        if let Some(t) = t_end {
            if Instant::now() >= t {
                break;
            }
        }
    }
    ExitCode::SUCCESS
}