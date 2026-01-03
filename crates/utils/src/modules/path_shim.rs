use appporter_shared::types::Scope;

use crate::{env_var, prelude::*};

#[derive(Debug, Error)]
pub enum PathShimError {
    #[error("Failed to handle environment variable")]
    EnvVar(#[from] env_var::EnvVarError),
    #[error("Failed to create directory {path}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to write file {path}")]
    WriteFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to remove file {path}")]
    RemoveFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub type PathShimResult<T> = Result<T, PathShimError>;

const SHIM_CLI_BIN: &[u8] = include_bytes!("../../resources/appporter-shim-cli.exe");
const SHIM_GUI_BIN: &[u8] = include_bytes!("../../resources/appporter-shim-gui.exe");

pub fn init(scope: Scope, main_library_path: &Path) -> PathShimResult<()> {
    let path_shim_path = resolve_shim_path(scope, main_library_path);
    let path_shim_path = path_shim_path.to_string_lossy();

    let path_name = match scope {
        Scope::CurrentUser => "Path",
        Scope::AllUsers => "path",
    };

    let current_path = env_var::read(&scope, path_name)?;

    let mut current_path_vec = current_path.split(';').collect::<Vec<_>>();

    if current_path_vec
        .iter()
        .any(|entry| entry.eq_ignore_ascii_case(path_shim_path.as_ref()))
    {
        return Ok(());
    }

    current_path_vec.push(path_shim_path.as_ref());
    let new_path = current_path_vec.join(";");
    env_var::set(&scope, path_name, &new_path)?;

    Ok(())
}

pub async fn add(
    scope: Scope,
    main_library_path: &Path,
    name: &str,
    target_path: &Path,
    is_gui: bool,
) -> PathShimResult<()> {
    let shim_bytes = if is_gui { SHIM_GUI_BIN } else { SHIM_CLI_BIN };

    let path_shim_path = resolve_shim_path(scope, main_library_path);
    let path_shim_config_path = path_shim_path.join("config");

    tokio::fs::create_dir_all(&path_shim_config_path)
        .await
        .map_err(|source| PathShimError::CreateDir {
            path: path_shim_config_path.clone(),
            source,
        })?;

    let bin_path = Path::new(&path_shim_path).join(format!("{name}.exe"));
    tokio::fs::write(&bin_path, shim_bytes)
        .await
        .map_err(|source| PathShimError::WriteFile {
            path: bin_path,
            source,
        })?;

    let shim_config_path = path_shim_config_path.join(format!("{name}.shim"));
    tokio::fs::write(&shim_config_path, target_path.to_string_lossy().as_ref())
        .await
        .map_err(|source| PathShimError::WriteFile {
            path: shim_config_path,
            source,
        })?;

    Ok(())
}

pub async fn delete(scope: Scope, main_library_path: &Path, name: &str) -> PathShimResult<()> {
    let path_shim_path = resolve_shim_path(scope, main_library_path);

    let bin_path = path_shim_path.join(format!("{name}.exe"));
    tokio::fs::remove_file(&bin_path)
        .await
        .map_err(|source| PathShimError::RemoveFile {
            path: bin_path,
            source,
        })?;

    let shim_config_path = path_shim_path.join("config").join(format!("{name}.shim"));
    tokio::fs::remove_file(&shim_config_path)
        .await
        .map_err(|source| PathShimError::RemoveFile {
            path: shim_config_path,
            source,
        })?;

    Ok(())
}

fn resolve_shim_path(scope: Scope, main_library_path: &Path) -> PathBuf {
    let path_shim_path = main_library_path.join("path_shim");

    match scope {
        Scope::CurrentUser => path_shim_path.join("user"),
        Scope::AllUsers => path_shim_path.join("system"),
    }
}
