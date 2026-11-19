use crate::utils::{mock, workspace};

const DISABLED: &str = r#"{"enabled":false}"#;
const EMPTY: &[u8] = &[];

async fn check(steps: Vec<mock::Step>) -> std::process::Output {
    let directory = workspace::create().await;
    let state = tempfile::tempdir().expect("state directory");
    let (base, server) = mock::serve_all(steps).await;
    let root = directory.path();
    let state_path = state.path();
    let output = workspace::command()
        .current_dir(root)
        .env("GITHUB_TOKEN", "mock-token")
        .env("GITHUB_API_URL", base)
        .env("XDG_STATE_HOME", state_path)
        .arg("check")
        .output()
        .await
        .expect("run check");
    let timeout = std::time::Duration::from_secs(5);
    tokio::time::timeout(timeout, server)
        .await
        .expect("expected requests finished")
        .expect("server task")
        .expect("requests matched");
    output
}

#[tokio::test]
async fn aligned_settings_pass() {
    let topics = workspace::fixture("topics").to_string();
    let steps = workspace::read_steps(&topics, DISABLED);
    let output = check(steps).await;
    let code: i32 = 0;
    assert_eq!(output.status.code(), Some(code));
    assert_eq!(output.stdout, b"GitHub settings are up to date\n");
    assert_eq!(output.stderr, EMPTY);
}

#[tokio::test]
async fn drift_fails_with_the_diff() {
    let steps = workspace::read_steps(r#"{"names":[]}"#, DISABLED);
    let output = check(steps).await;
    let code: i32 = 1;
    assert_eq!(output.status.code(), Some(code));
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 stdout");
    assert!(stdout.contains("~ topics"));
    assert!(stdout.contains("agent-configuration"));
    assert!(stdout.ends_with("Plan: 0 to create, 1 to update, 0 to delete\n\n"));
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 stderr");
    let line = stderr.strip_suffix('\n').expect("one final newline");
    let heading = line.strip_prefix("  ").expect("diagnostic indentation");
    let (marker, message) = heading.split_once(' ').expect("diagnostic heading");
    assert!(matches!(marker, "x" | "\u{d7}"));
    assert_eq!(
        message,
        "Live GitHub settings do not match github-settings.json"
    );
}

#[tokio::test]
async fn failed_read_reports_an_error() {
    let output = check(vec![mock::get(
        workspace::REPOSITORY,
        403,
        r#"{"message":"Resource not accessible by token"}"#,
    )])
    .await;
    assert!(!output.status.success());
    assert_eq!(output.stdout, EMPTY);
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 stderr");
    assert!(stderr.contains("Resource not accessible by token"));
}
