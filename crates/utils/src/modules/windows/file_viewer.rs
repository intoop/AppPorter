use std::collections::{HashMap, HashSet};

use futures_util::future::BoxFuture;
use tokio::process::Command;

use crate::prelude::*;

const EXECUTABLE_EXTENSIONS: [&str; 6] = [".exe", ".bat", ".cmd", ".ps1", ".sh", ".jar"];

fn split_archive_parts(path: &str) -> Vec<&str> {
    path.split(['\\', '/'])
        .map(str::trim)
        .filter(|p| !p.is_empty() && *p != "." && *p != "..")
        .collect()
}

fn path_depth(path: &str) -> usize {
    path.matches('\\').count()
}

fn node_parent_key(key: &str) -> Option<&str> {
    key.rsplit_once('\\').map(|x| x.0)
}

fn build_tree_from_node_map(mut nodes_map: HashMap<String, FileTreeNode>) -> Vec<FileTreeNode> {
    let mut root_nodes = Vec::new();
    let mut sorted_keys: Vec<_> = nodes_map.keys().cloned().collect();
    sorted_keys.sort_by_key(|key| std::cmp::Reverse(path_depth(key)));

    for key in sorted_keys {
        if let Some(node) = nodes_map.remove(&key) {
            if let Some(parent_key) = node_parent_key(&key)
                && let Some(parent_node) = nodes_map.get_mut(parent_key)
                && let Some(children) = &mut parent_node.children
            {
                children.push(node);
                continue;
            }
            root_nodes.push(node);
        }
    }

    root_nodes
}

fn is_executable_file_name(name: &str) -> bool {
    let lower_name = name.to_ascii_lowercase();
    EXECUTABLE_EXTENSIONS
        .iter()
        .any(|ext| lower_name.ends_with(ext))
}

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

pub async fn build_file_tree(path: &str, password: Option<&str>) -> Result<Vec<FileTreeNode>> {
    let source_type = determine_path_source(path).await?;

    match source_type {
        PathSource::Archive => build_archive_file_tree(path, password).await,
        PathSource::Folder => build_folder_file_tree(path).await,
    }
}

async fn determine_path_source(path: &str) -> Result<PathSource> {
    let path_buf = PathBuf::from(path);

    let metadata = tokio::fs::metadata(&path_buf)
        .await
        .with_context(|| format!("Failed to read metadata for {}", path_buf.display()))?;

    if metadata.is_dir() {
        Ok(PathSource::Folder)
    } else {
        Ok(PathSource::Archive)
    }
}

async fn build_archive_file_tree(path: &str, password: Option<&str>) -> Result<Vec<FileTreeNode>> {
    let paths = get_archive_content(path, password).await?;
    let mut dir_map = HashSet::new();
    let mut all_nodes = HashMap::new();

    for path in &paths {
        let mut cur = String::new();
        let parts = split_archive_parts(path);
        if parts.is_empty() {
            continue;
        }
        for part in parts.iter().take(parts.len() - 1) {
            cur = if cur.is_empty() {
                (*part).to_owned()
            } else {
                format!("{cur}\\{part}")
            };
            dir_map.insert(cur.clone());
        }
    }

    for path in paths {
        if path.trim().is_empty() {
            continue;
        }
        let parts = split_archive_parts(&path);
        if parts.is_empty() {
            continue;
        }
        let mut cur = String::new();
        for (i, &part) in parts.iter().enumerate() {
            cur = if cur.is_empty() {
                part.to_owned()
            } else {
                format!("{cur}\\{part}")
            };
            let is_last = i == parts.len() - 1;
            let is_file = is_last && !dir_map.contains(&cur);
            all_nodes.entry(cur.clone()).or_insert(FileTreeNode {
                key: cur.clone(),
                name: part.to_owned(),
                path: cur.clone(),
                node_type: if is_file {
                    "file".to_owned()
                } else {
                    "directory".to_owned()
                },
                level: i,
                children: if is_file { None } else { Some(Vec::new()) },
                expanded: false,
                has_children: false,
            });
        }
    }

    let mut root_nodes = build_tree_from_node_map(all_nodes);

    set_has_children(&mut root_nodes);
    sort_nodes(&mut root_nodes);
    if root_nodes.len() == 1 && root_nodes[0].children.is_some() {
        root_nodes[0].expanded = true;
    }
    Ok(root_nodes)
}

async fn build_folder_file_tree(path: &str) -> Result<Vec<FileTreeNode>> {
    let root_path = PathBuf::from(path);
    let mut all_nodes = HashMap::new();

    collect_folder_nodes(&root_path, &root_path, &mut all_nodes).await?;

    let mut root_nodes = build_tree_from_node_map(all_nodes);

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
) -> BoxFuture<'a, Result<()>> {
    Box::pin(async move {
        let mut entries = tokio::fs::read_dir(current_path)
            .await
            .with_context(|| format!("Failed to read directory {}", current_path.display()))?;

        while let Some(entry) = entries.next_entry().await.with_context(|| {
            format!(
                "Failed to read directory entry in {}",
                current_path.display()
            )
        })? {
            let entry_path = entry.path();
            let relative_path = entry_path.strip_prefix(root_path).with_context(|| {
                format!(
                    "Failed to compute relative path for {}",
                    entry_path.display()
                )
            })?;
            let relative_str = relative_path.to_string_lossy().replace('/', "\\");

            let file_type = entry.file_type().await.with_context(|| {
                format!("Failed to read file type for {}", entry_path.display())
            })?;

            let is_dir = file_type.is_dir();
            let level = path_depth(&relative_str);

            let node = FileTreeNode {
                key: relative_str.clone(),
                name: entry.file_name().to_string_lossy().into_owned(),
                path: relative_str.clone(),
                node_type: if is_dir {
                    "directory".to_owned()
                } else {
                    "file".to_owned()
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
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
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
) -> Result<Vec<FileTreeNode>> {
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

pub fn flatten_tree(nodes: &[FileTreeNode]) -> Result<Vec<FileTreeNode>> {
    fn flat(nodes: &[FileTreeNode]) -> Vec<FileTreeNode> {
        let mut res = Vec::new();
        let mut sorted = nodes.to_owned();
        sorted.sort_by(|a, b| {
            if a.node_type != b.node_type {
                if a.node_type == "directory" {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            } else if a.node_type == "directory" {
                a.name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase())
            } else {
                let a_exec = is_executable_file_name(&a.name);
                let b_exec = is_executable_file_name(&b.name);
                if a_exec && !b_exec {
                    std::cmp::Ordering::Less
                } else if !a_exec && b_exec {
                    std::cmp::Ordering::Greater
                } else {
                    a.name
                        .to_ascii_lowercase()
                        .cmp(&b.name.to_ascii_lowercase())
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

pub async fn get_archive_content(path: &str, password: Option<&str>) -> Result<Vec<String>> {
    let mut args = vec!["l".to_owned(), path.to_owned(), "-y".to_owned()];
    if let Some(password_value) = password {
        args.push(format!("-p{password_value}"));
    }

    let output = Command::new(
        crate::archive::get_7z_path()
            .await
            .context("Failed to obtain 7-Zip path")?,
    )
    .args(&args)
    .creation_flags(crate::archive::CREATE_NO_WINDOW)
    .output()
    .await
    .context("Failed to execute archive listing command")?;

    if !output.status.success() {
        let error_str = String::from_utf8_lossy(&output.stderr);
        if error_str.contains("Cannot open encrypted archive. Wrong password?") {
            anyhow::bail!("Wrong archive password");
        }
        anyhow::bail!("Archive listing failed: {error_str}");
    }

    let output_str = String::from_utf8_lossy(&output.stdout);
    let paths = crate::archive::parse_7z_output(&output_str);
    Ok(paths)
}
