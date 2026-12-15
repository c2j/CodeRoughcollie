//! 端到端：`coderc audit` 退出码与降级报告（issue #29）。
//!
//! 仅依赖本包构建的 `coderc` 二进制与临时文件，无外部服务。

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn coderc() -> Command {
    Command::new(env!("CARGO_BIN_EXE_coderc"))
}

fn unique_temp_dir(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("coderc-e2e-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write_config(dir: &Path) -> PathBuf {
    let cfg = dir.join("roughcollie.toml");
    let toml = format!("[projects.test]\ngit_repo = \"{}\"\n", dir.display());
    std::fs::write(&cfg, toml).unwrap();
    cfg
}

fn run_audit_json(config: &Path, files: &[&Path], extra_args: &[&str], report: &Path) -> Output {
    let mut cmd = coderc();
    cmd.arg("audit")
        .arg("--project")
        .arg("test")
        .arg("--config")
        .arg(config)
        .arg("--output-format")
        .arg("json")
        .arg("--output-path")
        .arg(report)
        .env("RUST_LOG", "off");
    for f in files {
        cmd.arg("--files").arg(f);
    }
    for a in extra_args {
        cmd.arg(a);
    }
    cmd.output().unwrap()
}

#[test]
fn unreadable_file_exits_3_and_report_shows_degraded() {
    let dir = unique_temp_dir("unreadable");
    let config = write_config(&dir);
    let missing = dir.join("missing.sql");
    assert!(!missing.exists());
    let report = dir.join("report.json");

    let out = run_audit_json(&config, &[&missing], &[], &report);

    assert_eq!(out.status.code(), Some(3), "读取失败必须非零退出：stderr={}", String::from_utf8_lossy(&out.stderr));

    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&report).expect("报告文件应已生成")).expect("报告应为合法 JSON");
    assert_eq!(json["degraded"], true, "JSON 必须标记 degraded");
    assert_eq!(json["unreadable_count"], 1);
    assert_eq!(json["unreadable_files"].as_array().unwrap().len(), 1);
    assert_eq!(json["unreadable_files"][0].as_str().unwrap(), missing.to_string_lossy().as_ref());
    assert!(json["skipped_files"].as_array().unwrap().is_empty(), "读取失败不属于类型不支持跳过");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unreadable_file_with_allow_unreadable_exits_0_but_stays_degraded() {
    let dir = unique_temp_dir("allow-unreadable");
    let config = write_config(&dir);
    let missing = dir.join("missing.sql");
    let report = dir.join("report.json");

    let out = run_audit_json(&config, &[&missing], &["--allow-unreadable"], &report);

    assert_eq!(out.status.code(), Some(0), "--allow-unreadable 应放宽退出码");

    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!(json["degraded"], true, "放宽退出码不影响报告降级标记");
    assert_eq!(json["unreadable_count"], 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn all_readable_files_exit_0() {
    let dir = unique_temp_dir("readable");
    let config = write_config(&dir);
    let ok = dir.join("ok.sql");
    std::fs::write(&ok, "SELECT 1 AS x;\n").unwrap();
    let report = dir.join("report.json");

    let out = run_audit_json(&config, &[&ok], &[], &report);

    assert_eq!(out.status.code(), Some(0), "全部可读不应非零退出：stderr={}", String::from_utf8_lossy(&out.stderr));

    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&report).unwrap()).unwrap();
    assert_eq!(json["degraded"], false);
    assert_eq!(json["unreadable_count"], 0);

    let _ = std::fs::remove_dir_all(&dir);
}
