use crate::{
    config::config,
    input::Input,
    instance::{EntryPointTarget, Instance},
    porter::{Porter, utils::exe},
    prelude::*,
    provider::vfs::{Enum as _, Vfs},
    resource::{
        Ownership, Resource,
        implementations::List,
        windows::fs::{RelPath, dir::Dir, file::Content},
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
        instance_id: &str,
    ) -> Result<(Instance, Vec<Resource>)> {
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

        // todo: exe detection logic

        config! {
            exe_path: ChildPath { extensions: ["exe", "ps1", "bat", "cmd"] },
        };

        let exe_details = exe::get_details(vfs.open(&exe_path)?, &exe_path)?;
        let install_path = install_path.join(&RelPath::new([&exe_details.name])?);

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

        let resources = vec![Resource {
            ownership: Ownership::Full,
            kind: List::FsDir(Dir {
                path: install_path,
                tracked: vfs.list()?,
                content: Some(Content {
                    source_path: fs.path.clone(),
                    rel_path: RelPath::default(),
                }),
            }),
        }];

        todo!()
    }
}
