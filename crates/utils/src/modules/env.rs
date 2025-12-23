use std::sync::OnceLock;

use check_elevation::is_elevated;
use tokio::process::Command;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum EnvError {
    #[error("Failed to query user SID")]
    QuerySid(#[source] std::io::Error),
    #[error("Failed to read SID: {stderr}")]
    SidCommandFailed { stderr: String },
    #[error("SID output parse error")]
    SidParse,
}

pub type EnvResult<T> = Result<T, EnvError>;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct Env {
    pub debug: bool,
    pub elevated: bool,
    pub system_drive_letter: PathBuf,
    pub user_sid: String,
    pub username: String,
}

static CACHED_ENV: OnceLock<Env> = OnceLock::new();

impl Default for Env {
    fn default() -> Self {
        Self {
            debug: cfg!(debug_assertions),
            elevated: is_elevated().unwrap_or(false),
            system_drive_letter: std::env::var("windir")
                .map(|s| s[..1].to_owned())
                .unwrap_or("C".to_owned())
                .into(),
            user_sid: String::new(),
            username: std::env::var("USERNAME").unwrap_or("user".to_owned()),
        }
    }
}

impl Env {
    pub async fn read() -> EnvResult<Env> {
        if let Some(cached) = CACHED_ENV.get() {
            return Ok(cached.clone());
        }

        let env = Env {
            user_sid: Env::get_user_sid().await?,
            ..Default::default()
        };

        let _ = CACHED_ENV.set(env.clone());

        Ok(env)
    }

    async fn get_user_sid() -> EnvResult<String> {
        let output = Command::new("powershell")
            .args([
                "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass",
                "-Command",
                r#"Get-WmiObject Win32_UserAccount -Filter "Name='$env:USERNAME'" | Select-Object -ExpandProperty SID"#,
            ])
            .creation_flags(0x0800_0000)
            .output()
            .await
            .map_err(EnvError::QuerySid)?;

        if !output.status.success() {
            return Err(EnvError::SidCommandFailed {
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            });
        }
        let sid = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if sid.is_empty() {
            return Err(EnvError::SidParse);
        }
        Ok(sid)
    }
}
