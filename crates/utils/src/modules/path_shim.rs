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
    let handle = init_prepare(scope, main_library_path)?;
    init_commit(handle)
}

#[derive(Debug)]
pub struct PathShimInitHandle {
    scope: Scope,
    path_name: &'static str,
    new_path: String,
}

pub fn init_prepare(
    scope: Scope,
    main_library_path: &Path,
) -> PathShimResult<Option<PathShimInitHandle>> {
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
        return Ok(None);
    }

    current_path_vec.push(path_shim_path.as_ref());
    let new_path = current_path_vec.join(";");

    Ok(Some(PathShimInitHandle {
        scope,
        path_name,
        new_path,
    }))
}

pub fn init_commit(handle: Option<PathShimInitHandle>) -> PathShimResult<()> {
    if let Some(h) = handle {
        env_var::set(&h.scope, h.path_name, &h.new_path)?;
    }
    Ok(())
}

pub async fn add(
    scope: Scope,
    main_library_path: &Path,
    name: &str,
    target_path: &Path,
    is_gui: bool,
) -> PathShimResult<()> {
    let handle = add_prepare(scope, main_library_path, name, target_path, is_gui).await?;
    add_commit(handle).await
}

#[derive(Debug)]
pub struct PathShimAddHandle {
    bin_path: PathBuf,
    shim_bytes: &'static [u8],
    shim_config_path: PathBuf,
    target_path_str: String,
}

pub async fn add_prepare(
    scope: Scope,
    main_library_path: &Path,
    name: &str,
    target_path: &Path,
    is_gui: bool,
) -> PathShimResult<PathShimAddHandle> {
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
    let shim_config_path = path_shim_config_path.join(format!("{name}.shim"));

    Ok(PathShimAddHandle {
        bin_path,
        shim_bytes,
        shim_config_path,
        target_path_str: target_path.to_string_lossy().into_owned(),
    })
}

pub async fn add_commit(handle: PathShimAddHandle) -> PathShimResult<()> {
    tokio::fs::write(&handle.bin_path, handle.shim_bytes)
        .await
        .map_err(|source| PathShimError::WriteFile {
            path: handle.bin_path,
            source,
        })?;

    tokio::fs::write(&handle.shim_config_path, handle.target_path_str.as_bytes())
        .await
        .map_err(|source| PathShimError::WriteFile {
            path: handle.shim_config_path,
            source,
        })?;

    Ok(())
}

pub async fn delete(scope: Scope, main_library_path: &Path, name: &str) -> PathShimResult<()> {
    let handle = delete_prepare(scope, main_library_path, name)?;
    delete_commit(handle).await
}

#[derive(Debug)]
pub struct PathShimDeleteHandle {
    pub bin_path: PathBuf,
    pub shim_config_path: PathBuf,
}

pub fn delete_prepare(
    scope: Scope,
    main_library_path: &Path,
    name: &str,
) -> PathShimResult<PathShimDeleteHandle> {
    let path_shim_path = resolve_shim_path(scope, main_library_path);
    let path_shim_config_path = path_shim_path.join("config");

    let bin_path = path_shim_path.join(format!("{name}.exe"));
    let shim_config_path = path_shim_config_path.join(format!("{name}.shim"));

    Ok(PathShimDeleteHandle {
        bin_path,
        shim_config_path,
    })
}

pub async fn delete_commit(handle: PathShimDeleteHandle) -> PathShimResult<()> {
    if handle.bin_path.exists() {
        tokio::fs::remove_file(&handle.bin_path)
            .await
            .map_err(|source| PathShimError::RemoveFile {
                path: handle.bin_path,
                source,
            })?;
    }

    if handle.shim_config_path.exists() {
        tokio::fs::remove_file(&handle.shim_config_path)
            .await
            .map_err(|source| PathShimError::RemoveFile {
                path: handle.shim_config_path,
                source,
            })?;
    }

    Ok(())
}

fn resolve_shim_path(scope: Scope, main_library_path: &Path) -> PathBuf {
    let path_shim_path = main_library_path.join("path_shim");

    match scope {
        Scope::CurrentUser => path_shim_path.join("user"),
        Scope::AllUsers => path_shim_path.join("system"),
    }
}
