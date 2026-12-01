//! Collects system information for the README header.

use std::process::Command;

pub struct SystemInfo {
    pub cpu: String,
    pub threads: String,
    pub os: String,
    pub kernel: Option<String>,
    pub rustc: String,
    pub date: String,
}

pub fn collect() -> SystemInfo {
    SystemInfo {
        cpu: cpu_model().unwrap_or_else(|| "Unknown".into()),
        threads: std::thread::available_parallelism()
            .map(|n| n.to_string())
            .unwrap_or_else(|_| "Unknown".into()),
        os: os_name().unwrap_or_else(|| std::env::consts::OS.into()),
        kernel: kernel(),
        rustc: command(&["rustc", "--version"]).unwrap_or_else(|| "Unknown".into()),
        date: command(&["date", "+%Y-%m-%d %H:%M:%S"]).unwrap_or_else(|| "Unknown".into()),
    }
}

fn cpu_model() -> Option<String> {
    if cfg!(target_os = "macos") {
        return command(&["sysctl", "-n", "machdep.cpu.brand_string"]);
    }
    let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    cpuinfo
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split_once(':'))
        .map(|(_, v)| v.trim().to_string())
}

fn os_name() -> Option<String> {
    if cfg!(target_os = "macos") {
        let name = command(&["sw_vers", "-productName"])?;
        let version = command(&["sw_vers", "-productVersion"])?;
        return Some(format!("{name} {version}"));
    }
    let release = std::fs::read_to_string("/etc/os-release").ok()?;
    release
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .map(|v| v.trim_matches('"').to_string())
}

fn kernel() -> Option<String> {
    std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
        .or_else(|| command(&["uname", "-r"]))
}

fn command(args: &[&str]) -> Option<String> {
    let out = Command::new(args[0]).args(&args[1..]).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
}
