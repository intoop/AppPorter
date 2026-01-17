import {
    EntryInput,
    getFileMetadata,
    extract,
    Task,
    ConfigInput,
} from "porter-sdk";

export const metadata = {
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable apps",
} as const;

export const entries = {
    archive: {
        enable_select: true,
        folderOnly: false,
        filterExtensions: [
            "exe",
            "msi",
            "bat",
            "cmd",
            "ps1",
            "vbs",
            "wsf",
            "com",
            "scr",
        ],
        selectExtensions: ["*"],
    },
    dir: {
        enable_select: true,
        folderOnly: false,
        filterExtensions: [
            "exe",
            "msi",
            "bat",
            "cmd",
            "ps1",
            "vbs",
            "wsf",
            "com",
            "scr",
        ],
        selectExtensions: ["*"],
    },
    executable: {},
} as const;

export async function config(entry_input: EntryInput) {
    let file_path: string;
    if (entry_input.type === "archive") {
        file_path = extract(
            entry_input.archive_path,
            entry_input.selected_path!,
            entry_input.password,
        );
    } else {
        file_path = entry_input.path;
    }
    const metadata = await getFileMetadata(file_path);

    return {
        all: [
            {
                name: "Details",
                config: [
                    {
                        name: "name",
                        label: "Name",
                        type: "string",
                        default: metadata.name,
                    },
                    {
                        name: "version",
                        label: "Version",
                        type: "string",
                        default: metadata.version,
                    },
                    {
                        name: "publisher",
                        label: "Publisher",
                        type: "string",
                        default: metadata.publisher,
                    },
                ],
            },
            {
                name: "Config",
                config: [
                    {
                        name: "scope",
                        label: "Install Scope",
                        type: { select: "scope" },
                        default: "current_user",
                    },
                    {
                        name: "desktop_shortcut",
                        label: "Create Desktop Shortcut",
                        type: "bool",
                        default: false,
                    },
                    {
                        name: "start_menu_shortcut",
                        label: "Create Start Menu Shortcut",
                        type: "bool",
                        default: true,
                    },
                    {
                        name: "register_uninstall",
                        label: "Create Register Entry",
                        type: "bool",
                        default: true,
                    },
                ],
            },
        ],
        archive: [],
        dir: [],
        executable: [],
    } as const;
}

export async function install<T extends EntryInput>(
    entry_input: T,
    config_input: ConfigInput<typeof config, T>,
): Promise<Task[]> {
    const tasks: Task[] = [];

    const temp_path = lib_app.temp_path;
    const contents_path = lib_app.contents_path;

    if (entry_input.type === "executable") {
        const path = entry_input.path;
        const file_name = path.split(/[/\\]/).pop();
        if (file_name) {
            tasks.push({
                "dir.copy": {
                    from: path,
                    to: `${temp_path}\\${file_name}`,
                },
            });
        }
    } else if (entry_input.type === "archive") {
        tasks.push({
            "archive.extract": {
                archive_path: entry_input.archive_path,
                destination_path: temp_path,
                password: lib_app.app.archive_password,
            },
        });
    } else if (entry_input.type === "dir") {
        tasks.push({
            "dir.copy": {
                from: entry_input.path,
                to: temp_path,
            },
        });
    }

    tasks.push({
        "dir.move": {
            from: temp_path,
            to: contents_path,
        },
    });

    const exe_path = lib_app.app.exe_path;
    if (exe_path) {
        const target_path = `${contents_path}\\${exe_path}`;

        if (
            config_input.desktop_shortcut ??
            lib_app.app.config.desktop_shortcut
        ) {
            tasks.push({
                "shortcut.create": {
                    shortcut_dir_path: "desktop",
                    shortcut_name: config_input.name ?? lib_app.app.info.name,
                    shortcut_icon_path: null,
                    target_path: target_path,
                },
            });
        }

        if (
            config_input.start_menu_shortcut ??
            lib_app.app.config.start_menu_shortcut
        ) {
            tasks.push({
                "shortcut.create": {
                    shortcut_dir_path: {
                        start_menu: {
                            scope: lib_app.app.scope,
                            id: lib_app.app.id,
                        },
                    },
                    shortcut_name: config_input.name ?? lib_app.app.info.name,
                    shortcut_icon_path: null,
                    target_path: target_path,
                },
            });
        }

        if (
            config_input.register_uninstall ??
            lib_app.app.config.registry_key
        ) {
            const values: [string, string][] = [
                ["Comments", "Installed with AppPorter"],
                ["DisplayIcon", target_path],
                ["DisplayName", config_input.name ?? lib_app.app.info.name],
                ["InstallLocation", contents_path],
                ["NoModify", "0"],
                ["NoRemove", "0"],
                ["NoRepair", "0"],
            ];

            const version = config_input.version ?? lib_app.app.info.version;
            if (version) {
                values.push(["DisplayVersion", version]);
            }

            const publisher =
                config_input.publisher ?? lib_app.app.info.publisher;
            if (publisher) {
                values.push(["Publisher", publisher]);
            }

            tasks.push({
                "registry.create": {
                    key_path: {
                        uninstall: {
                            scope: lib_app.app.scope,
                            name: `AppPorter ${lib_app.app.id}`,
                        },
                    },
                    value: values,
                },
            });
        }
    }

    return tasks;
}
