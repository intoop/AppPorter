use crate::{
    config::config,
    input::Input,
    instance::{EntryPoint, EntryPointTarget, ExecutableType, Instance, SimpleInstance},
    porter::{Porter, utils::exe},
    prelude::*,
    provider::vfs::{Enum as _, Vfs},
    resource::{
        Ownership, Resource,
        implementations::List,
        windows::{
            fs::{self, dir, file},
            reg::{self, key, value},
        },
    },
};
use appporter_shared::config_file::ConfigFile as _;

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PortableApp;

#[async_trait]
impl Porter for PortableApp {
    async fn declare(
        &self,
        input_value: Input,
        instance_id: &Uuid,
    ) -> Result<(SimpleInstance, Vec<Resource>)> {
        let Some(fs) = &input_value.fs else {
            return Err(Error::UnsupportedInputValue);
        };

        let mut vfs = Vfs::from_path(&fs.path)?;

        let preferences = crate::preferences::Preferences::read().await?;
        let scope = preferences.install_preferences.scope;
        let (install_path, desktop_shortcut, start_menu_shortcut, registry_key, path_entries) =
            match scope {
                Scope::CurrentUser => {
                    let pref = preferences.install_preferences.current_user;
                    (
                        pref.install_path,
                        pref.desktop_shortcut,
                        pref.start_menu_shortcut,
                        pref.registry_key,
                        pref.path_entries,
                    )
                }
                Scope::AllUsers => {
                    let pref = preferences.install_preferences.all_users;
                    (
                        pref.install_path,
                        pref.desktop_shortcut,
                        pref.start_menu_shortcut,
                        pref.registry_key,
                        pref.path_entries,
                    )
                }
            };

        let entries = vfs.list()?;

        let mut root = Vec::new();
        loop {
            let mut names = entries
                .iter()
                .filter_map(|entry| entry.path.segments().get(root.len()));
            let Some(name) = names.next().cloned() else {
                break;
            };
            if !names.all(|other| *other == name)
                || !entries
                    .iter()
                    .any(|entry| entry.path.segments().len() > root.len() + 1)
            {
                break;
            }
            root.push(name);
        }
        let root = fs::RelPath::new(root)?;

        let reference = root
            .segments()
            .last()
            .unwrap_or(&fs.file_stem)
            .to_ascii_lowercase();

        let detected = entries
            .iter()
            .filter(|entry| matches!(entry.kind, dir::EntryKind::File))
            .filter_map(|entry| {
                let name = entry.path.segments().last()?.to_ascii_lowercase();
                let (stem, extension) = name.rsplit_once('.')?;
                let rank = match extension {
                    "exe" => 1,
                    "ps1" | "bat" | "cmd" => 0,
                    _ => return None,
                };

                Some((
                    rank,
                    reference.contains(stem),
                    std::cmp::Reverse(entry.path.segments().len()),
                    entry.size.unwrap_or_default(),
                    &entry.path,
                ))
            })
            .max_by_key(|&(rank, matched, depth, size, _)| (rank, matched, depth, size))
            .map(|(.., path)| path.clone());

        config! {
            exe_path: ChildPath { extensions: ["exe", "ps1", "bat", "cmd"] } = detected,
        };

        let exe_details =
            exe::get_details(vfs.open(&exe_path)?, &exe_path).unwrap_or_else(|_| exe::Details {
                name: exe_path
                    .segments()
                    .last()
                    .and_then(|name| Path::new(name).file_stem())
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                version: String::new(),
                publisher: String::new(),
                icon: String::new(),
                executable_type: ExecutableType::Gui,
            });
        let install_path = install_path.join(&fs::RelPath::new([&exe_details.name])?);
        let exe_path = install_path.join(&fs::RelPath::new(
            exe_path
                .segments()
                .strip_prefix(root.segments())
                .code(Error::UnsupportedInputValue)?,
        )?);

        config! {
            "details" {
                name: String = exe_details.name,
                version: String = exe_details.version,
                author: String = exe_details.publisher,
                executable_type: ExecutableType = exe_details.executable_type,
            },
            "config" {
                scope: Scope = scope,
                install_path: Path = install_path,
                desktop_shortcut: Bool = desktop_shortcut,
                start_menu_shortcut: Bool = start_menu_shortcut,
                arp_registry: Bool = registry_key,
                path_entries: Bool = path_entries
            },
        };

        let entries = entries
            .into_iter()
            .filter_map(|entry| {
                let path =
                    fs::RelPath::new(entry.path.segments().strip_prefix(root.segments())?).ok()?;
                (!path.segments().is_empty()).then_some(dir::Entry { path, ..entry })
            })
            .collect();

        let mut resources = Vec::new();

        resources.push(Resource {
            ownership: Ownership::Full,
            kind: List::FsDir(dir::Dir {
                path: install_path.clone(),
                entries,
                content: Some(file::Content {
                    source_path: fs.path.clone(),
                    rel_path: root,
                }),
            }),
        });

        if desktop_shortcut {
            resources.push(Resource {
                ownership: Ownership::Full,
                kind: List::FsLink(fs::link::Link {
                    r#type: fs::link::Type::Shortcut,
                    path: exe_path.clone(),
                    target: fs::ResPath::new(fs::PathRoot::Desktop, fs::RelPath::default()),
                }),
            });
        }

        if start_menu_shortcut {
            resources.push(Resource {
                ownership: Ownership::Full,
                kind: List::FsLink(fs::link::Link {
                    r#type: fs::link::Type::Shortcut,
                    path: exe_path.clone(),
                    target: fs::ResPath::new(
                        fs::PathRoot::StartMenu { scope },
                        fs::RelPath::new(["AppPorter", &instance_id.to_string()])?,
                    ),
                }),
            });
        }

        if registry_key {
            resources.push(Resource {
                ownership: Ownership::Full,
                kind: List::RegKey(key::Key {
                    path: reg::ResPath::new(reg::PathRoot::Arp { scope }, reg::RelPath::default()),
                    entries: vec![
                        key::Entry {
                            name: Some(String::from("DisplayIcon")),
                            r#type: value::Type::Sz(exe_path.to_string()),
                        },
                        key::Entry {
                            name: Some(String::from("DisplayName")),
                            r#type: value::Type::Sz(name.clone()),
                        },
                        key::Entry {
                            name: Some(String::from("InstallLocation")),
                            r#type: value::Type::Sz(install_path.to_string()),
                        },
                        key::Entry {
                            name: Some(String::from("NoModify")),
                            r#type: value::Type::Dword(0),
                        },
                        key::Entry {
                            name: Some(String::from("NoRemove")),
                            r#type: value::Type::Dword(0),
                        },
                        key::Entry {
                            name: Some(String::from("NoRepair")),
                            r#type: value::Type::Dword(0),
                        },
                    ],
                }),
            });
        }

        if path_entries {
            resources.push(Resource {
                ownership: Ownership::Full,
                kind: List::PathShim(crate::resource::windows::path_shim::PathShim {
                    scope,
                    executable_type,
                    name: name.clone(),
                    path: exe_path.clone(),
                }),
            });
        }

        Ok((
            SimpleInstance {
                id: *instance_id,
                name: name.clone(),
                icon: None,
                author: if author.is_empty() {
                    None
                } else {
                    Some(author)
                },
                version: if version.is_empty() {
                    None
                } else {
                    Some(version)
                },
                entry_points: vec![EntryPoint {
                    name,
                    target: EntryPointTarget::Command {
                        command: exe_path.to_string(),
                        arguments: Vec::new(),
                        executable_type,
                        working_directory: None,
                    },
                    is_primary: true,
                }],
            },
            resources,
        ))
    }
}
