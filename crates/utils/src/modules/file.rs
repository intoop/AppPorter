use std::io::Write as _;

use crate::prelude::*;

#[derive(Debug)]
pub struct WriteHandle {
    temp: tempfile::NamedTempFile,
    dest: PathBuf,
}

pub fn write(path: &Path, content: &[u8]) -> Result<WriteHandle> {
    let parent_path = path.parent().context("Invalid path")?;
    let mut temp = tempfile::NamedTempFile::new_in(parent_path).context("File system error")?;

    temp.as_file_mut()
        .write_all(content)
        .context("File system error")?;
    temp.as_file().sync_all().context("File system error")?;

    Ok(WriteHandle {
        temp,
        dest: path.to_path_buf(),
    })
}

impl WriteHandle {
    pub fn commit(self) -> Result<()> {
        self.temp
            .persist(&self.dest)
            .with_context(|| format!("Failed to persist temp file for {}", self.dest.display()))?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct CopyHandle {
    temp_path: tempfile::TempPath,
    dest: PathBuf,
}

pub fn copy(from: &Path, to: &Path) -> Result<CopyHandle> {
    let parent_path = to.parent().context("Invalid path")?;
    std::fs::create_dir_all(parent_path)
        .with_context(|| format!("Failed to create directory {}", parent_path.display()))?;
    let mut temp_file = tempfile::NamedTempFile::new_in(parent_path)
        .with_context(|| format!("Failed to create temp file in {}", parent_path.display()))?;

    std::io::copy(&mut std::fs::File::open(from)?, temp_file.as_file_mut())
        .with_context(|| format!("Failed to copy from {} to temp", from.display()))?;

    temp_file
        .as_file()
        .sync_all()
        .context("Failed to sync temp file")?;

    let temp_path = temp_file.into_temp_path();

    Ok(CopyHandle {
        temp_path,
        dest: to.to_path_buf(),
    })
}

impl CopyHandle {
    pub fn copy_commit(self) -> Result<()> {
        self.temp_path
            .persist(&self.dest)
            .with_context(|| format!("Failed to persist temp path for {}", self.dest.display()))?;
        Ok(())
    }
}
