import {
    EntryInput,
    getFileMetadata,
    Config,
    Section,
    extract,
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

export async function config(entry_input: EntryInput): Promise<Config> {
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
            } as Section,
            {
                name: "Config",
                config: [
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
            } as Section,
        ],
        archive: [] as Section[],
        dir: [] as Section[],
        executable: [] as Section[],
    } as const;
}

export async function install(inputs: unknown) {
    const tasks = [];
    const { entry_input, lib_app, user_inputs } = inputs as {
        entry_input: EntryInput;
        lib_app: {
            library_path: string;
            install_path: string;
            temp_path: string;
            contents_path: string;
            full_exe_path: string | null;
            app: {
                id: string;
                scope: "current_user" | "all_users";
                exe_path: string | null;
                archive_password: string | null;
                info: {
                    name: string;
                    version: string | null;
                    publisher: string | null;
                };
                config: {
                    desktop_shortcut: boolean;
                    start_menu_shortcut: boolean;
                    registry_key: boolean;
                };
            };
        };
        user_inputs: {
            name?: string;
            version?: string;
            publisher?: string;
            desktop_shortcut?: boolean;
            start_menu_shortcut?: boolean;
            register_uninstall?: boolean;
        };
    };

    const temp_path = lib_app.temp_path;
    const contents_path = lib_app.contents_path;

    if (entry_input.type === "executable") {
        const path = entry_input.path;
        const file_name = path.split(/[/\\]/).pop();
        if (file_name) {
            tasks.push({
                type: "dir",
                dir: {
                    type: "copy",
                    from: path,
                    to: `${temp_path}\\${file_name}`,
                },
            });
        }
    } else if (entry_input.type === "archive") {
        tasks.push({
            type: "archive",
            archive: {
                type: "extract",
                archive_path: entry_input.archive_path,
                destination_path: temp_path,
                password: lib_app.app.archive_password,
            },
        });
    } else if (entry_input.type === "dir") {
        tasks.push({
            type: "dir",
            dir: {
                type: "copy",
                from: entry_input.path,
                to: temp_path,
            },
        });
    }

    tasks.push({
        type: "dir",
        dir: {
            type: "move",
            from: temp_path,
            to: contents_path,
        },
    });

    const exe_path = lib_app.app.exe_path;
    if (exe_path) {
        const target_path = `${contents_path}\\${exe_path}`;

        if (
            user_inputs.desktop_shortcut ??
            lib_app.app.config.desktop_shortcut
        ) {
            tasks.push({
                type: "shortcut",
                shortcut: {
                    type: "create",
                    shortcut_dir_path: "desktop",
                    shortcut_name: user_inputs.name ?? lib_app.app.info.name,
                    shortcut_icon_path: null,
                    target_path: target_path,
                },
            });
        }

        if (
            user_inputs.start_menu_shortcut ??
            lib_app.app.config.start_menu_shortcut
        ) {
            tasks.push({
                type: "shortcut",
                shortcut: {
                    type: "create",
                    shortcut_dir_path: {
                        type: "start_menu",
                        scope: lib_app.app.scope,
                        id: lib_app.app.id,
                    },
                    shortcut_name: user_inputs.name ?? lib_app.app.info.name,
                    shortcut_icon_path: null,
                    target_path: target_path,
                },
            });
        }

        if (user_inputs.register_uninstall ?? lib_app.app.config.registry_key) {
            const values: [string, string][] = [
                ["Comments", "Installed with AppPorter"],
                ["DisplayIcon", target_path],
                ["DisplayName", user_inputs.name ?? lib_app.app.info.name],
                ["InstallLocation", contents_path],
                ["NoModify", "0"],
                ["NoRemove", "0"],
                ["NoRepair", "0"],
            ];

            const version = user_inputs.version ?? lib_app.app.info.version;
            if (version) {
                values.push(["DisplayVersion", version]);
            }

            const publisher =
                user_inputs.publisher ?? lib_app.app.info.publisher;
            if (publisher) {
                values.push(["Publisher", publisher]);
            }

            tasks.push({
                type: "registry",
                registry: {
                    type: "create",
                    key_path: {
                        type: "uninstall",
                        scope: lib_app.app.scope,
                        name: `AppPorter ${lib_app.app.id}`,
                    },
                    value: values,
                },
            });
        }
    }

    return tasks;
}
