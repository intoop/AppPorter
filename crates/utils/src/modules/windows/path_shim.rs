use crate::{
    prelude::*,
    windows::{env_var, types::Scope},
};

const SHIM_CLI_BIN: &[u8] = include_bytes!("../../../resources/appporter-shim-cli.exe");
const SHIM_GUI_BIN: &[u8] = include_bytes!("../../../resources/appporter-shim-gui.exe");

#[derive(Debug)]
pub struct InitHandle {
    scope: Scope,
    path_name: &'static str,
    new_path: String,
}

pub fn init(scope: Scope, main_library_path: &Path) -> Result<Option<InitHandle>> {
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

    Ok(Some(InitHandle {
        scope,
        path_name,
        new_path,
    }))
}

impl InitHandle {
    pub fn commit(self) -> Result<()> {
        env_var::set(&self.scope, self.path_name, &self.new_path)?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct AddHandle {
    bin_path: PathBuf,
    shim_bytes: &'static [u8],
    shim_config_path: PathBuf,
    target_path_str: String,
}

pub async fn add(
    scope: Scope,
    main_library_path: &Path,
    name: &str,
    target_path: &Path,
    is_gui: bool,
) -> Result<AddHandle> {
    let shim_bytes = if is_gui { SHIM_GUI_BIN } else { SHIM_CLI_BIN };

    let path_shim_path = resolve_shim_path(scope, main_library_path);
    let path_shim_config_path = path_shim_path.join("config");

    tokio::fs::create_dir_all(&path_shim_config_path)
        .await
        .with_context(|| {
            format!(
                "Failed to create directory {}",
                path_shim_config_path.display()
            )
        })?;

    let bin_path = Path::new(&path_shim_path).join(format!("{name}.exe"));
    let shim_config_path = path_shim_config_path.join(format!("{name}.shim"));

    Ok(AddHandle {
        bin_path,
        shim_bytes,
        shim_config_path,
        target_path_str: target_path.to_string_lossy().into_owned(),
    })
}

impl AddHandle {
    pub async fn commit(self) -> Result<()> {
        tokio::fs::write(&self.bin_path, self.shim_bytes)
            .await
            .with_context(|| format!("Failed to write file {}", self.bin_path.display()))?;

        tokio::fs::write(&self.shim_config_path, self.target_path_str.as_bytes())
            .await
            .with_context(|| format!("Failed to write file {}", self.shim_config_path.display()))?;

        Ok(())
    }
}

#[derive(Debug)]
pub struct DeleteHandle {
    pub bin_path: PathBuf,
    pub shim_config_path: PathBuf,
}

pub fn delete(scope: Scope, main_library_path: &Path, name: &str) -> Result<DeleteHandle> {
    let path_shim_path = resolve_shim_path(scope, main_library_path);
    let path_shim_config_path = path_shim_path.join("config");

    let bin_path = path_shim_path.join(format!("{name}.exe"));
    let shim_config_path = path_shim_config_path.join(format!("{name}.shim"));

    Ok(DeleteHandle {
        bin_path,
        shim_config_path,
    })
}

impl DeleteHandle {
    pub async fn commit(self) -> Result<()> {
        if self.bin_path.exists() {
            tokio::fs::remove_file(&self.bin_path)
                .await
                .with_context(|| format!("Failed to remove file {}", self.bin_path.display()))?;
        }

        if self.shim_config_path.exists() {
            tokio::fs::remove_file(&self.shim_config_path)
                .await
                .with_context(|| {
                    format!("Failed to remove file {}", self.shim_config_path.display())
                })?;
        }

        Ok(())
    }
}

fn resolve_shim_path(scope: Scope, main_library_path: &Path) -> PathBuf {
    let path_shim_path = main_library_path.join("path_shim");

    match scope {
        Scope::CurrentUser => path_shim_path.join("user"),
        Scope::AllUsers => path_shim_path.join("system"),
    }
}
