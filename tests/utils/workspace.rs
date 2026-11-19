use super::mock;

pub const REPOSITORY: &str = "repos/jruz/agent-config";

pub fn read_steps(topics: &str, actions: &str) -> Vec<mock::Step> {
    let settings = fixture("settings").to_string();
    let labels = fixture("labels").to_string();
    let protection = serde_json::json!({
        "allow_deletions": {"enabled": false},
        "allow_force_pushes": {"enabled": true},
        "enforce_admins": {"enabled": true},
        "required_linear_history": {"enabled": true},
        "required_status_checks": null
    });
    vec![
        mock::get(REPOSITORY, 200, &settings),
        mock::get(
            &format!("{REPOSITORY}/branches/main/protection"),
            200,
            &protection.to_string(),
        ),
        mock::get(&format!("{REPOSITORY}/topics"), 200, topics),
        mock::get(&format!("{REPOSITORY}/actions/permissions"), 200, actions),
        mock::get(&format!("{REPOSITORY}/vulnerability-alerts"), 204, ""),
        mock::get(
            &format!("{REPOSITORY}/automated-security-fixes"),
            200,
            r#"{"enabled":false}"#,
        ),
        mock::get(
            &format!("{REPOSITORY}/labels?per_page=100&page=1"),
            200,
            &labels,
        ),
    ]
}

pub fn command() -> tokio::process::Command {
    tokio::process::Command::new(env!("CARGO_BIN_EXE_github-settings"))
}

pub fn fixture(key: &str) -> serde_json::Value {
    let declaration: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/declaration.json")).expect("fixture");
    declaration.get(key).expect("fixture key").clone()
}

pub async fn create() -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("temporary directory");
    git(&directory, &["init", "--quiet"]).await;
    git(
        &directory,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/jruz/agent-config.git",
        ],
    )
    .await;
    let declaration = include_str!("../fixtures/declaration.json");
    let file = directory.path().join("github-settings.json");
    tokio::fs::write(file, declaration)
        .await
        .expect("write declaration");
    directory
}

async fn git(directory: &tempfile::TempDir, arguments: &[&str]) {
    let root = directory.path();
    let status = tokio::process::Command::new("git")
        .current_dir(root)
        .args(arguments)
        .status()
        .await
        .expect("run git");
    assert!(status.success());
}
