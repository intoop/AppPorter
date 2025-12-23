use std::collections::HashMap;

use futures_util::future::BoxFuture;
use tokio::process::Command;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ArchivePreviewError {
    #[error("Failed to read metadata for {path}")]
    Metadata {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read directory {path}")]
    ReadDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read directory entry in {path}")]
    ReadDirEntry {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to compute relative path for {path}")]
    RelativePath { path: PathBuf },
    #[error("Failed to obtain 7-Zip path")]
    SevenZip(#[source] anyhow::Error),
    #[error("Failed to execute archive listing command")]
    Command(#[source] std::io::Error),
    #[error("Wrong archive password")]
    WrongPassword,
    #[error("Archive listing failed: {message}")]
    CommandFailure { message: String },
}

pub type ArchivePreviewResult<T> = Result<T, ArchivePreviewError>;

#[derive(Copy, Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub enum PathSource {
    Folder,
    Archive,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct FileTreeNode {
    pub key: String,
    pub name: String,
    pub path: String,
    pub node_type: String,
    pub children: Option<Vec<Self>>,
    pub expanded: bool,
    pub level: usize,
    pub has_children: bool,
}

pub async fn build_file_tree(
    path: &str,
    password: Option<&str>,
) -> ArchivePreviewResult<Vec<FileTreeNode>> {
    let source_type = determine_path_source(path).await?;

    match source_type {
        PathSource::Archive => build_archive_file_tree(path, password).await,
        PathSource::Folder => build_folder_file_tree(path).await,
    }
}

async fn determine_path_source(path: &str) -> ArchivePreviewResult<PathSource> {
    let path_buf = PathBuf::from(path);

    let metadata =
        tokio::fs::metadata(&path_buf)
            .await
            .map_err(|source| ArchivePreviewError::Metadata {
                path: path_buf.clone(),
                source,
            })?;

    if metadata.is_dir() {
        Ok(PathSource::Folder)
    } else {
        Ok(PathSource::Archive)
    }
}

async fn build_archive_file_tree(
    path: &str,
    password: Option<&str>,
) -> ArchivePreviewResult<Vec<FileTreeNode>> {
    let paths = get_archive_content(path, password).await?;
    let mut dir_map = HashMap::new();
    let mut all_nodes = HashMap::new();
    for path in &paths {
        let mut cur = String::new();
        let parts: Vec<_> = path.split('\\').filter(|p| !p.is_empty()).collect();
        let Some(&last_part) = parts.last() else {
            continue;
        };
        for part in parts.iter().take_while(|&&p| p != last_part) {
            cur = if cur.is_empty() {
                (*part).to_string()
            } else {
                format!("{cur}\\{part}")
            };
            dir_map.insert(cur.clone(), true);
        }
    }
    for path in paths {
        if path.trim().is_empty() {
            continue;
        }
        let parts: Vec<&str> = path.split('\\').filter(|p| !p.is_empty()).collect();
        let mut cur = String::new();
        for (i, &part) in parts.iter().enumerate() {
            cur = if cur.is_empty() {
                part.to_owned()
            } else {
                format!("{cur}\\{part}")
            };
            let is_last = i == parts.len() - 1;
            let is_file = is_last && !dir_map.contains_key(&cur);
            all_nodes.entry(cur.clone()).or_insert(FileTreeNode {
                key: cur.clone(),
                name: part.to_owned(),
                path: cur.clone(),
                node_type: if is_file {
                    "file".into()
                } else {
                    "directory".into()
                },
                level: i,
                children: if is_file { None } else { Some(Vec::new()) },
                expanded: false,
                has_children: false,
            });
        }
    }

    let mut root_nodes = Vec::new();
    let mut nodes_map = all_nodes;

    let mut sorted_keys: Vec<_> = nodes_map.keys().cloned().collect();
    sorted_keys.sort_by_key(|b| std::cmp::Reverse(b.matches('\\').count()));

    for key in sorted_keys {
        if let Some(node) = nodes_map.remove(&key) {
            let parent_key = key.rsplit_once('\\').map(|x| x.0);
            if let Some(parent_key) = parent_key
                && let Some(parent_node) = nodes_map.get_mut(parent_key)
                && let Some(children) = &mut parent_node.children
            {
                children.push(node);
                continue;
            }
            root_nodes.push(node);
        }
    }
    set_has_children(&mut root_nodes);
    sort_nodes(&mut root_nodes);
    if root_nodes.len() == 1 && root_nodes[0].children.is_some() {
        root_nodes[0].expanded = true;
    }
    Ok(root_nodes)
}

async fn build_folder_file_tree(path: &str) -> ArchivePreviewResult<Vec<FileTreeNode>> {
    let root_path = PathBuf::from(path);
    let mut all_nodes = HashMap::new();

    collect_folder_nodes(&root_path, &root_path, &mut all_nodes).await?;

    let mut root_nodes = Vec::new();
    let mut sorted_keys: Vec<_> = all_nodes.keys().cloned().collect();
    sorted_keys.sort_by_key(|b| std::cmp::Reverse(b.matches('\\').count()));

    for key in sorted_keys {
        if let Some(node) = all_nodes.remove(&key) {
            let parent_key = key.rsplit_once('\\').map(|x| x.0);
            if let Some(parent_key) = parent_key
                && let Some(parent_node) = all_nodes.get_mut(parent_key)
                && let Some(children) = &mut parent_node.children
            {
                children.push(node);
                continue;
            }
            root_nodes.push(node);
        }
    }

    set_has_children(&mut root_nodes);
    sort_nodes(&mut root_nodes);
    if root_nodes.len() == 1 && root_nodes[0].children.is_some() {
        root_nodes[0].expanded = true;
    }
    Ok(root_nodes)
}

fn collect_folder_nodes<'a>(
    current_path: &'a Path,
    root_path: &'a Path,
    all_nodes: &'a mut HashMap<String, FileTreeNode>,
) -> BoxFuture<'a, ArchivePreviewResult<()>> {
    Box::pin(async move {
        let mut entries = tokio::fs::read_dir(current_path).await.map_err(|source| {
            ArchivePreviewError::ReadDir {
                path: current_path.to_path_buf(),
                source,
            }
        })?;

        while let Some(entry) =
            entries
                .next_entry()
                .await
                .map_err(|source| ArchivePreviewError::ReadDirEntry {
                    path: current_path.to_path_buf(),
                    source,
                })?
        {
            let entry_path = entry.path();
            let relative_path = entry_path.strip_prefix(root_path).map_err(|_| {
                ArchivePreviewError::RelativePath {
                    path: entry_path.clone(),
                }
            })?;
            let relative_str = relative_path.to_string_lossy().replace('/', "\\");

            let is_dir = entry_path.is_dir();
            let level = relative_str.matches('\\').count();

            let node = FileTreeNode {
                key: relative_str.clone(),
                name: entry.file_name().to_string_lossy().to_string(),
                path: relative_str.clone(),
                node_type: if is_dir {
                    "directory".to_string()
                } else {
                    "file".to_string()
                },
                level,
                children: if is_dir { Some(Vec::new()) } else { None },
                expanded: false,
                has_children: false,
            };

            all_nodes.insert(relative_str.clone(), node);

            if is_dir {
                collect_folder_nodes(&entry_path, root_path, all_nodes).await?;
            }
        }

        Ok(())
    })
}

fn sort_nodes(nodes: &mut Vec<FileTreeNode>) {
    nodes.sort_by(|a, b| {
        if a.node_type == b.node_type {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
        } else if a.node_type == "directory" {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });
    for n in nodes {
        if let Some(ref mut c) = n.children
            && !c.is_empty()
        {
            sort_nodes(c);
        }
    }
}

fn set_has_children(nodes: &mut [FileTreeNode]) {
    for n in nodes.iter_mut() {
        if let Some(ref mut c) = n.children {
            n.has_children = !c.is_empty();
            set_has_children(c);
        } else {
            n.has_children = false;
        }
    }
}

pub fn toggle_node_expansion(
    mut tree: Vec<FileTreeNode>,
    target_key: &str,
) -> ArchivePreviewResult<Vec<FileTreeNode>> {
    fn update(nodes: &mut [FileTreeNode], key: &str) -> bool {
        for n in nodes {
            if n.key == key {
                n.expanded = !n.expanded;
                return true;
            }
            if let Some(ref mut c) = n.children
                && update(c, key)
            {
                return true;
            }
        }
        false
    }

    update(&mut tree, target_key);
    Ok(tree)
}

pub fn flatten_tree(nodes: &[FileTreeNode]) -> ArchivePreviewResult<Vec<FileTreeNode>> {
    fn flat(nodes: &[FileTreeNode]) -> Vec<FileTreeNode> {
        let mut res = Vec::new();
        let exts = [".exe", ".bat", ".cmd", ".ps1", ".sh", ".jar"];
        let mut sorted = nodes.to_owned();
        sorted.sort_by(|a, b| {
            if a.node_type != b.node_type {
                if a.node_type == "directory" {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            } else if a.node_type == "directory" {
                a.name.to_lowercase().cmp(&b.name.to_lowercase())
            } else {
                let a_exec = exts.iter().any(|e| a.name.to_lowercase().ends_with(e));
                let b_exec = exts.iter().any(|e| b.name.to_lowercase().ends_with(e));
                if a_exec && !b_exec {
                    std::cmp::Ordering::Less
                } else if !a_exec && b_exec {
                    std::cmp::Ordering::Greater
                } else {
                    a.name.to_lowercase().cmp(&b.name.to_lowercase())
                }
            }
        });
        for n in sorted {
            res.push(n.clone());
            if n.node_type == "directory"
                && n.expanded
                && let Some(c) = &n.children
            {
                res.extend(flat(c));
            }
        }
        res
    }

    Ok(flat(nodes))
}

pub async fn get_archive_content(
    path: &str,
    password: Option<&str>,
) -> ArchivePreviewResult<Vec<String>> {
    let output = Command::new(
        crate::archive::get_7z_path()
            .await
            .map_err(|e| ArchivePreviewError::SevenZip(e.into()))?,
    )
    .args(["l", path, "-y", &format!("-p{}", password.unwrap_or(""))])
    .creation_flags(0x0800_0000)
    .output()
    .await
    .map_err(ArchivePreviewError::Command)?;

    if !output.status.success() {
        let error_str = String::from_utf8_lossy(&output.stderr);
        if error_str.contains("Cannot open encrypted archive. Wrong password?") {
            return Err(ArchivePreviewError::WrongPassword);
        }
        return Err(ArchivePreviewError::CommandFailure {
            message: error_str.to_string(),
        });
    }

    let output_str = String::from_utf8_lossy(&output.stdout);
    let paths = crate::archive::parse_7z_output(&output_str);
    Ok(paths)
}
