use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

fn mobitether_bin() -> &'static str {
    env!("CARGO_BIN_EXE_mobitether-cli")
}

#[test]
fn cli_doctor_json_returns_valid_report() {
    let out = Command::new(mobitether_bin())
        .args(["doctor", "--json"])
        .output()
        .expect("failed to run mobitether doctor --json");
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let v: Value = serde_json::from_slice(&out.stdout).expect("invalid JSON from doctor");
    assert!(v["host_os"].is_string());
    assert!(v["checks"].is_array());
}

#[test]
fn cli_repro_create_and_inspect_roundtrip() {
    let dir = std::env::temp_dir().join(format!("mt-e2e-repro-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let zip_path = dir.join("poc.zip");

    let create = Command::new(mobitether_bin())
        .args([
            "repro",
            "create",
            "--title",
            "E2E Auth PoC",
            "--device-name",
            "Pixel 8",
            "--platform",
            "android",
            "--kind",
            "emulator",
            "--step",
            "Launch clean client",
            "--step",
            "Open deep link",
            "--out",
            zip_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run repro create");
    assert!(create.status.success(), "stderr: {}", String::from_utf8_lossy(&create.stderr));
    assert!(zip_path.exists());

    let inspect = Command::new(mobitether_bin())
        .args(["repro", "inspect", "--bundle", zip_path.to_str().unwrap()])
        .output()
        .expect("failed to run repro inspect");
    assert!(inspect.status.success());
    let manifest: Value = serde_json::from_slice(&inspect.stdout).expect("invalid manifest JSON");
    assert_eq!(manifest["device_name"], "Pixel 8");
    assert_eq!(manifest["mode"], "realistic_poc");
    assert_eq!(manifest["network_mock_active"], false);
    assert_eq!(manifest["proxy_tampering_active"], false);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_recipe_init_and_validate_and_a11y_audit() {
    let dir = std::env::temp_dir().join(format!("mt-e2e-oracle-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let recipe_path = dir.join("auth.recipe.json");
    let ui_tree_path = dir.join("ui-tree.json");

    let init = Command::new(mobitether_bin())
        .args([
            "recipe",
            "init",
            "--template",
            "auth-poc-realistic",
            "--out",
            recipe_path.to_str().unwrap(),
        ])
        .output()
        .expect("failed to run recipe init");
    assert!(init.status.success());

    let validate = Command::new(mobitether_bin())
        .args([
            "recipe",
            "validate",
            "--file",
            recipe_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("failed to run recipe validate");
    assert!(validate.status.success());
    let v: Value = serde_json::from_slice(&validate.stdout).expect("invalid validation JSON");
    assert_eq!(v["valid"], true);

    std::fs::write(
        &ui_tree_path,
        r#"[{"id":"btn_x","role":"Button","clickable":true,"x":10,"y":10,"width":24,"height":24,"screen":"Login"}]"#,
    )
    .unwrap();
    let audit = Command::new(mobitether_bin())
        .args([
            "oracle",
            "audit-a11y",
            "--ui-tree",
            ui_tree_path.to_str().unwrap(),
            "--json",
        ])
        .output()
        .expect("failed to run oracle audit-a11y");
    assert!(audit.status.success());
    let a11y: Value = serde_json::from_slice(&audit.stdout).expect("invalid a11y JSON");
    assert_eq!(a11y["passed"], false);
    assert_eq!(a11y["error_count"], 1);
    assert_eq!(a11y["warning_count"], 1);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mcp_stdio_server_lists_all_12_tools_and_executes_doctor() {
    let mut child = Command::new(mobitether_bin())
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn mobitether mcp");

    {
        let stdin = child.stdin.as_mut().unwrap();
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{}}}}"#
        )
        .unwrap();
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{{}}}}"#
        )
        .unwrap();
        writeln!(
            stdin,
            r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"doctor","arguments":{{}}}}}}"#
        )
        .unwrap();
    }

    let output = child.wait_with_output().expect("mcp process failed");
    assert!(output.status.success());
    let lines: Vec<Value> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("valid JSON-RPC line"))
        .collect();

    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0]["result"]["serverInfo"]["name"], "mobitether");
    let tools = lines[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 12, "expected 12 MCP tools, got {}", tools.len());
    assert!(lines[2]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("host_os"));
}
