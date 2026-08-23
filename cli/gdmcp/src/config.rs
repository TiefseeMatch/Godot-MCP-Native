use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

use directories::ProjectDirs;
use serde::Deserialize;

use crate::{cli::Cli, error::CliError};

#[derive(Debug, Clone)]
pub struct Config {
    pub base_url: String,
    pub token: Option<String>,
    pub timeout: Duration,
}

#[derive(Debug, Default, Deserialize)]
struct FileConfig {
    url: Option<String>,
    timeout_seconds: Option<u64>,
    token_env: Option<String>,
}

impl Config {
    pub fn load(cli: &Cli) -> Result<Self, CliError> {
        let file = load_file_config()?;
        let project_path = resolve_project_path(cli);
        let explicit_endpoint = cli.url.is_some()
            || env::var("GODOT_MCP_URL").is_ok()
            || file.url.is_some();
        let base_url = cli
            .url
            .clone()
            .or_else(|| env::var("GODOT_MCP_URL").ok())
            .or(file.url)
            .unwrap_or_else(|| "http://127.0.0.1:9080".to_string())
            .trim_end_matches('/')
            .to_string();
        if !base_url.starts_with("http://") && !base_url.starts_with("https://") {
            return Err(CliError::Configuration(
                "URL must start with http:// or https://".to_string(),
            ));
        }

        let token_env = cli
            .token_env
            .clone()
            .or(file.token_env)
            .unwrap_or_else(|| "GODOT_MCP_TOKEN".to_string());
        let environment_token = env::var(token_env).ok().filter(|value| !value.is_empty());
        let token = match environment_token {
            Some(token) => Some(token),
            None if explicit_endpoint => None,
            None => load_project_token(project_path.as_deref())?,
        };
        if project_path.is_some() && !explicit_endpoint && token.is_none() {
            return Err(CliError::Configuration(
                "managed Godot projects require .gdmcp/token; run godot-addons init --apply"
                    .to_string(),
            ));
        }

        let timeout_seconds = cli
            .timeout
            .or_else(|| {
                env::var("GODOT_MCP_TIMEOUT")
                    .ok()
                    .and_then(|value| value.parse().ok())
            })
            .or(file.timeout_seconds)
            .unwrap_or(30);
        Ok(Self {
            base_url,
            token,
            timeout: Duration::from_secs(timeout_seconds.clamp(1, 300)),
        })
    }
}

fn load_file_config() -> Result<FileConfig, CliError> {
    let Some(project_dirs) = ProjectDirs::from("dev", "GodotMCP", "gdmcp") else {
        return Ok(FileConfig::default());
    };
    let path: PathBuf = project_dirs.config_dir().join("config.toml");
    if !path.exists() {
        return Ok(FileConfig::default());
    }
    let content = fs::read_to_string(path)?;
    toml::from_str(&content).map_err(|error| CliError::Configuration(error.to_string()))
}

fn resolve_project_path(cli: &Cli) -> Option<PathBuf> {
    cli.project_path
        .clone()
        .or_else(|| env::var_os("GODOT_MCP_PROJECT_PATH").map(PathBuf::from))
        .or_else(|| {
            let current = env::current_dir().ok()?;
            current.join("project.godot").is_file().then_some(current)
        })
}

fn load_project_token(project_path: Option<&Path>) -> Result<Option<String>, CliError> {
    let Some(project_path) = project_path else {
        return Ok(None);
    };
    let project_root = if project_path.is_file() {
        project_path.parent().unwrap_or(project_path)
    } else {
        project_path
    };
    let token_path = project_root.join(".gdmcp").join("token");
    if !token_path.is_file() {
        return Ok(None);
    }
    let token = fs::read_to_string(&token_path)?.trim().to_string();
    if token.len() < 16 {
        return Err(CliError::Configuration(format!(
            "{} must contain a token of at least 16 characters",
            token_path.display()
        )));
    }
    Ok(Some(token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_trims_a_project_token() {
        let project = tempfile::tempdir().unwrap();
        let token_dir = project.path().join(".gdmcp");
        fs::create_dir_all(&token_dir).unwrap();
        fs::write(token_dir.join("token"), "project-token-0123456789\n").unwrap();

        assert_eq!(
            load_project_token(Some(project.path())).unwrap().as_deref(),
            Some("project-token-0123456789")
        );
    }

    #[test]
    fn rejects_a_short_project_token() {
        let project = tempfile::tempdir().unwrap();
        let token_dir = project.path().join(".gdmcp");
        fs::create_dir_all(&token_dir).unwrap();
        fs::write(token_dir.join("token"), "too-short").unwrap();

        assert!(matches!(
            load_project_token(Some(project.path())),
            Err(CliError::Configuration(_))
        ));
    }
}
