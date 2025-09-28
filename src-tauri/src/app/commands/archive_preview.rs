use crate::{
    core::utils::{get_7z_path, parse_7z_list_output},
    prelude::*,
};
use futures_util::future::BoxFuture;
use std::collections::HashMap;
use tokio::process::Command;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) enum PathSource {
    Folder,
    Archive,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub(crate) struct FileTreeNode {
    pub(crate) key: String,
    pub(crate) name: String,
    pub(crate) path: String,
    pub(crate) node_type: String,
    pub(crate) children: Option<Vec<FileTreeNode>>,
    pub(crate) expanded: bool,
    pub(crate) level: u32,
    pub(crate) has_children: bool,
}

#[command(async)]
#[specta]
pub(crate) async fn build_file_tree(
    path: &str,
    password: Option<&str>,
) -> Result<Vec<FileTreeNode>> {
    println!("[DEBUG] build_file_tree called with path: {}", path);
    let source_type = determine_path_source(path).await?;
    println!("[DEBUG] determined source_type: {:?}", source_type);

    match source_type {
        PathSource::Archive => {
            println!("[DEBUG] processing as archive");
            build_archive_file_tree(path, password).await
        }
        PathSource::Folder => {
            println!("[DEBUG] processing as folder");
            build_folder_file_tree(path).await
        }
    }
}

async fn determine_path_source(path: &str) -> Result<PathSource> {
    let path_buf = PathBuf::from(path);
    println!(
        "[DEBUG] determine_path_source: checking path_buf: {:?}",
        path_buf
    );

    let metadata = match fs::metadata(&path_buf).await {
        Ok(metadata) => {
            println!("[DEBUG] metadata retrieved successfully");
            metadata
        }
        Err(e) => {
            println!("[DEBUG] failed to get metadata: {:?}", e);
            return Err(err!("Failed to get metadata: {}", e));
        }
    };

    if metadata.is_dir() {
        println!("[DEBUG] path is directory");
        Ok(PathSource::Folder)
    } else {
        println!("[DEBUG] path is file (archive)");
        Ok(PathSource::Archive)
    }
}

async fn build_archive_file_tree(path: &str, password: Option<&str>) -> Result<Vec<FileTreeNode>> {
    println!("[DEBUG] build_archive_file_tree: getting archive content");
    let paths = get_archive_content(path, password).await?;
    println!(
        "[DEBUG] build_archive_file_tree: found {} paths",
        paths.len()
    );
    let mut dir_map = HashMap::new();
    let mut all_nodes = HashMap::new();
    for path in &paths {
        let mut cur = String::new();
        for part in path
            .split('\\')
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .iter()
            .take_while(|&&p| p != path.split('\\').next_back().unwrap())
        {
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
        for (i, part) in parts.iter().enumerate() {
            cur = if cur.is_empty() {
                part.to_string()
            } else {
                format!("{cur}\\{part}")
            };
            let is_last = i == parts.len() - 1;
            let is_file = is_last && !dir_map.contains_key(&cur);
            all_nodes.entry(cur.clone()).or_insert(FileTreeNode {
                key: cur.clone(),
                name: part.to_string(),
                path: cur.clone(),
                node_type: if is_file {
                    "file".into()
                } else {
                    "directory".into()
                },
                level: i as u32,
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
    println!(
        "[DEBUG] build_archive_file_tree: returning {} root nodes",
        root_nodes.len()
    );
    Ok(root_nodes)
}

async fn build_folder_file_tree(path: &str) -> Result<Vec<FileTreeNode>> {
    println!(
        "[DEBUG] build_folder_file_tree: processing folder: {}",
        path
    );
    let root_path = PathBuf::from(path);
    let mut all_nodes = HashMap::new();

    println!("[DEBUG] build_folder_file_tree: collecting folder nodes");
    collect_folder_nodes(&root_path, &root_path, &mut all_nodes).await?;
    println!(
        "[DEBUG] build_folder_file_tree: collected {} nodes",
        all_nodes.len()
    );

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
    println!(
        "[DEBUG] build_folder_file_tree: returning {} root nodes",
        root_nodes.len()
    );
    Ok(root_nodes)
}

fn collect_folder_nodes<'a>(
    current_path: &'a Path,
    root_path: &'a Path,
    all_nodes: &'a mut HashMap<String, FileTreeNode>,
) -> BoxFuture<'a, Result<()>> {
    Box::pin(async move {
        println!(
            "[DEBUG] collect_folder_nodes: reading directory: {:?}",
            current_path
        );
        let mut entries = match fs::read_dir(current_path).await {
            Ok(entries) => entries,
            Err(e) => {
                println!(
                    "[DEBUG] collect_folder_nodes: failed to read directory: {:?}",
                    e
                );
                return Err(err!("Failed to read directory: {}", e));
            }
        };

        while let Some(entry) = entries.next_entry().await? {
            let entry_path = entry.path();
            println!(
                "[DEBUG] collect_folder_nodes: processing entry: {:?}",
                entry_path
            );
            let relative_path = entry_path
                .strip_prefix(root_path)
                .map_err(|_| err!("Failed to compute relative path"))?;
            let relative_str = relative_path.to_string_lossy().replace('/', "\\");
            println!(
                "[DEBUG] collect_folder_nodes: relative_str: {}",
                relative_str
            );

            let is_dir = entry_path.is_dir();
            let level = relative_str.matches('\\').count() as u32;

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
            println!(
                "[DEBUG] collect_folder_nodes: added node: {} (type: {})",
                relative_str,
                if is_dir { "directory" } else { "file" }
            );

            if is_dir {
                println!(
                    "[DEBUG] collect_folder_nodes: recursing into directory: {:?}",
                    entry_path
                );
                collect_folder_nodes(&entry_path, root_path, all_nodes).await?;
            }
        }

        Ok(())
    })
}

fn sort_nodes(nodes: &mut Vec<FileTreeNode>) {
    nodes.sort_by(|a, b| {
        if a.node_type != b.node_type {
            if a.node_type == "directory" {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        } else {
            a.name.to_lowercase().cmp(&b.name.to_lowercase())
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

#[command(async)]
#[specta]
pub(crate) fn toggle_node_expansion(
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

#[command(async)]
#[specta]
pub(crate) fn flatten_tree(nodes: Vec<FileTreeNode>) -> Result<Vec<FileTreeNode>> {
    fn flat(nodes: Vec<FileTreeNode>) -> Vec<FileTreeNode> {
        let mut res = Vec::new();
        let exts = [".exe", ".bat", ".cmd", ".ps1", ".sh", ".jar"];
        let mut sorted = nodes.to_vec();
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
                res.extend(flat(c.clone()));
            }
        }
        res
    }

    Ok(flat(nodes))
}

pub(crate) async fn get_archive_content(path: &str, password: Option<&str>) -> Result<Vec<String>> {
    println!("[DEBUG] get_archive_content: processing archive: {}", path);
    println!(
        "[DEBUG] get_archive_content: password provided: {}",
        password.is_some()
    );

    let output = Command::new(get_7z_path().await?)
        .args(["l", path, "-y", &format!("-p{}", password.unwrap_or(""))])
        .creation_flags(0x08000000)
        .output()
        .await?;

    if !output.status.success() {
        let error_str = String::from_utf8_lossy(&output.stderr);
        println!(
            "[DEBUG] get_archive_content: 7z command failed: {}",
            error_str
        );
        if error_str.contains("Cannot open encrypted archive. Wrong password?") {
            return Err(err!("Wrong password"));
        }
        return Err(err!("{}", error_str));
    }

    let output_str = String::from_utf8_lossy(&output.stdout);
    println!(
        "[DEBUG] get_archive_content: 7z output length: {}",
        output_str.len()
    );
    let paths = parse_7z_list_output(&output_str);
    println!("[DEBUG] get_archive_content: parsed {} paths", paths.len());
    Ok(paths)
}
