use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

#[test]
fn explicit_url_wins_over_environment() {
    let mut command = Command::cargo_bin("gdmcp").unwrap();
    command
        .env("GODOT_MCP_URL", "not-a-url")
        .env("GODOT_MCP_TOKEN", "test-token-0123456789")
        .args([
            "--json",
            "--url",
            "http://127.0.0.1:1",
            "--timeout",
            "1",
            "doctor",
        ])
        .assert()
        .code(4)
        .stdout(predicate::str::contains("SERVICE_UNREACHABLE"));
}

#[test]
fn explicit_url_bypasses_the_project_token_contract() {
    let project_dir = tempfile::tempdir().unwrap();
    fs::write(
        project_dir.path().join("project.godot"),
        "config/name=\"Explicit Route\"\n",
    )
    .unwrap();

    Command::cargo_bin("gdmcp")
        .unwrap()
        .env_remove("GODOT_MCP_TOKEN")
        .env_remove("GODOT_MCP_URL")
        .args([
            "--json",
            "--project-path",
            project_dir.path().to_str().unwrap(),
            "--url",
            "http://127.0.0.1:1",
            "--timeout",
            "1",
            "doctor",
        ])
        .assert()
        .code(4)
        .stdout(predicate::str::contains("SERVICE_UNREACHABLE"));
}

#[test]
fn managed_project_uses_the_fixed_http_endpoint() {
    let project_dir = tempfile::tempdir().unwrap();
    fs::write(
        project_dir.path().join("project.godot"),
        "config/name=\"CLI Smoke Project\"\n",
    )
    .unwrap();
    fs::create_dir_all(project_dir.path().join(".gdmcp")).unwrap();
    fs::write(
        project_dir.path().join(".gdmcp").join("token"),
        "project-token-0123456789\n",
    )
    .unwrap();
    Command::cargo_bin("gdmcp")
        .unwrap()
        .env_remove("GODOT_MCP_URL")
        .env("GODOT_MCP_PROJECT_PATH", project_dir.path())
        .args(["--json", "--timeout", "1", "doctor"])
        .assert()
        .code(4)
        .stdout(predicate::str::contains("127.0.0.1:9080"));
}

#[test]
fn missing_project_token_is_a_configuration_error() {
    let project_dir = tempfile::tempdir().unwrap();
    fs::write(
        project_dir.path().join("project.godot"),
        "config/name=\"Missing Token Project\"\n",
    )
    .unwrap();

    Command::cargo_bin("gdmcp")
        .unwrap()
        .env_remove("GODOT_MCP_TOKEN")
        .env_remove("GODOT_MCP_URL")
        .env("GODOT_MCP_PROJECT_PATH", project_dir.path())
        .args(["--json", "doctor"])
        .assert()
        .code(3)
        .stdout(predicate::str::contains(".gdmcp"))
        .stdout(predicate::str::contains("token"));
}
