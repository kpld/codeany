//! `codeany status` and `codeany doctor`: inspect CodeAny core health,
//! version, devices, built-in skills, and local capabilities.

use anyhow::Result;
use codeany_core::{agl_bridge, cli_install, device_cli::desktop_call, paths};
use serde_json::{Value, json};

pub fn is_command(arg: &str) -> bool {
    matches!(arg, "status" | "doctor")
}

pub fn run(args: &[String]) -> i32 {
    let want_json = args.iter().any(|a| a == "--json");
    let doctor = args.first().map(String::as_str) == Some("doctor");
    match collect(doctor) {
        Ok(report) => {
            if want_json {
                println!("{}", serde_json::to_string_pretty(&report).unwrap_or_default());
            } else {
                print_human(&report, doctor);
            }
            0
        }
        Err(err) => {
            eprintln!("codeany: {err:#}");
            1
        }
    }
}

pub fn collect(doctor: bool) -> Result<Value> {
    let hello = desktop_call("hello", Value::Null);
    let running = hello.is_ok();
    let device_state = if running {
        desktop_call("devices.state", json!({})).ok()
    } else {
        None
    };
    let skills_dir = paths::home().join("skills").join(codeany_skills::SKILL_NAME);
    let skills_synced = skills_dir.join("SKILL.md").is_file();
    let linked_skills = codeany_skills::linked_dirs(
        &skills_dir,
        &paths::user_home(),
        &agl_bridge::user_skill_home_overrides(),
    );
    let cli_status = cli_install::status();
    let settings = collect_settings();

    let mut report = json!({
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "home": paths::home(),
        "service_running": running,
        "service": hello.as_ref().ok().cloned().unwrap_or(Value::Null),
        "settings": settings,
        "cli": cli_status,
        "skills": {
            "dir": skills_dir,
            "synced": skills_synced,
            "linked": linked_skills,
            "auto_disabled": cli_install::is_skills_auto_disabled(),
            "topics": codeany_skills::topics(),
        },
        "devices_state": device_state.unwrap_or(Value::Null),
    });

    if doctor && running {
        if let Ok(agents) = codeany_core::device_cli::call(None, "agents.list", json!({})) {
            let ready: Vec<&str> = agents
                .as_array()
                .into_iter()
                .flatten()
                .filter(|a| a["available"].as_bool().unwrap_or(false))
                .filter_map(|a| a["id"].as_str())
                .collect();
            report["ready_agents"] = json!(ready);
        }
        report["computer_use_supported"] = json!(agl::computer::supported());
        if let Ok(browser) = codeany_core::device_cli::call(None, "browser.status", json!({})) {
            report["browser"] = browser;
        }
        if let Ok(computer) = codeany_core::device_cli::call(None, "computer.permissions", json!({ "request": false })) {
            report["computer"] = computer;
        }
    }
    Ok(report)
}

fn collect_settings() -> Value {
    let typo = codeany_core::db::Db::open(&paths::database())
        .ok()
        .and_then(|db| db.setting::<Value>("typography"))
        .map(|raw| codeany_core::threads::Typography::migrate_from_raw(&raw))
        .unwrap_or_default();
    let cfg = agl::config::Config::load().unwrap_or_default();
    let defaults = agl::config::Config::default();

    let is_power_saver = cfg.idle_timeout_secs == 180
        && cfg.max_live == 2
        && cfg.history_limit == 500
        && cfg.history_image_limit == 4
        && cfg.tool_output_limit == 8192
        && cfg.session_ttl_secs == 259200
        && cfg.approval_timeout_secs == 300
        && cfg.stall_timeout_secs == 60
        && cfg.turn_timeout_secs == 900
        && typo.stream_throttle_ms == 100
        && typo.thumbnail_max_px == 480
        && typo.reduce_animations;
    let is_balanced = cfg.idle_timeout_secs == defaults.idle_timeout_secs
        && cfg.max_live == defaults.max_live
        && cfg.history_limit == defaults.history_limit
        && cfg.history_image_limit == defaults.history_image_limit
        && cfg.tool_output_limit == defaults.tool_output_limit
        && cfg.session_ttl_secs == defaults.session_ttl_secs
        && cfg.approval_timeout_secs == defaults.approval_timeout_secs
        && cfg.stall_timeout_secs == defaults.stall_timeout_secs
        && cfg.turn_timeout_secs == defaults.turn_timeout_secs
        && typo.stream_throttle_ms == 50
        && typo.thumbnail_max_px == 720
        && !typo.reduce_animations;
    let is_high_perf = cfg.idle_timeout_secs == 1800
        && cfg.max_live == 8
        && cfg.history_limit == 2000
        && cfg.history_image_limit == 16
        && cfg.tool_output_limit == 32768
        && cfg.session_ttl_secs == 2592000
        && cfg.approval_timeout_secs == 1800
        && cfg.stall_timeout_secs == 300
        && cfg.turn_timeout_secs == 0
        && typo.stream_throttle_ms == 0
        && typo.thumbnail_max_px == 0
        && !typo.reduce_animations;
    let preset = if is_power_saver {
        "power_saver"
    } else if is_balanced {
        "balanced"
    } else if is_high_perf {
        "high_performance"
    } else {
        "custom"
    };

    json!({
        "preset": preset,
        "reduce_animations": typo.reduce_animations,
        "stream_throttle_ms": typo.stream_throttle_ms,
        "thumbnail_max_px": typo.thumbnail_max_px,
    })
}

fn print_human(report: &Value, doctor: bool) {
    println!("CodeAny {}", report["version"].as_str().unwrap_or(""));
    println!("  home:    {}", report["home"].as_str().unwrap_or(""));
    let running = report["service_running"].as_bool().unwrap_or(false);
    if running {
        let pid = report["service"]["pid"].as_u64().unwrap_or(0);
        println!("  service: running (pid {pid})");
    } else {
        println!("  service: stopped (run `codeany serve` or open CodeAny)");
    }
    if let Some(s) = report.get("settings") {
        println!(
            "  perf:    preset={} reduce_animations={} throttle={}ms thumb={}px",
            s["preset"].as_str().unwrap_or("unknown"),
            s["reduce_animations"].as_bool().unwrap_or(false),
            s["stream_throttle_ms"].as_u64().unwrap_or(0),
            s["thumbnail_max_px"].as_u64().unwrap_or(0),
        );
    }
    let cli_in_path = report["cli"]["in_path"].as_bool().unwrap_or(false);
    let cli_links = report["cli"]["installed"]
        .as_array()
        .map(|a| a.len())
        .unwrap_or(0);
    println!(
        "  cli:     {} ({} link{})",
        if cli_in_path { "on PATH" } else { "not on PATH (run `codeany cli install`)" },
        cli_links,
        if cli_links == 1 { "" } else { "s" }
    );
    let linked_count = report["skills"]["linked"]
        .as_array()
        .map(|a| a.len())
        .unwrap_or(0);
    println!(
        "  skills:  {} ({}, {} agent dir{} linked)",
        if report["skills"]["synced"].as_bool().unwrap_or(false) {
            "synced"
        } else {
            "not synced yet (run `codeany skills sync`)"
        },
        report["skills"]["dir"].as_str().unwrap_or(""),
        linked_count,
        if linked_count == 1 { "" } else { "s" }
    );
    if doctor {
        if let Some(agents) = report["ready_agents"].as_array() {
            let list: Vec<&str> = agents.iter().filter_map(Value::as_str).collect();
            println!("  agents:  {}", if list.is_empty() { "none".into() } else { list.join(", ") });
        }
        println!(
            "  computer_use: {} (enabled: {}, accessibility: {}, screen_recording: {})",
            if report["computer_use_supported"].as_bool().unwrap_or(false) {
                "supported"
            } else {
                "unsupported"
            },
            report["computer"]["enabled"].as_bool().unwrap_or(false),
            report["computer"]["accessibility"].as_bool().unwrap_or(false),
            report["computer"]["screen_recording"].as_bool().unwrap_or(false),
        );
        if report.get("browser").is_some() {
            println!(
                "  browser_use:  mode={} (extension_connected: {}, headless_available: {})",
                report["browser"]["default_mode"].as_str().unwrap_or("unknown"),
                report["browser"]["extension_connected"].as_bool().unwrap_or(false),
                report["browser"]["headless_available"].as_bool().unwrap_or(false),
            );
        }
    }
}
