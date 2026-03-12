import {
    ConfigInput,
    EntryInput,
    SelectResults,
} from "porter-sdk/config-input";
import {
    archiveSelectPath,
    getFileMetadata,
    extractFile,
    Task,
    getLibrary,
    joinPaths,
    Metadata,
    Entries,
    generateAppId,
    InstallOperation,
    selectPath,
} from "porter-sdk/types";

export const metadata: Metadata = {
    identifier: "portable-apps",
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable apps",
} as const;

export const entries = {
    file: {
        supported_extensions: [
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
    },
    dir: {},
    archive: {},
} as const satisfies Partial<Entries>;

export async function select(entry_input: EntryInput<typeof entries>) {
    switch (entry_input.type) {
        case "file":
            return;
        case "dir":
            return { child_path: await selectPath(entry_input.path) };
        case "archive":
            return {
                child_path: await archiveSelectPath(entry_input.path),
            };
    }
}

export async function config(
    entry_input: EntryInput<typeof entries>,
    select_results: SelectResults<typeof select>,
) {
    let file_path: string;
    if (entry_input.type === "archive") {
        file_path = await extractFile(
            entry_input.path,
            select_results.child_path,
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
                    {
                        name: "executable_type",
                        label: "Executable Type",
                        type: "executable_type",
                        default: metadata.executable_type,
                    },
                ],
            },
            {
                name: "Config",
                config: [
                    {
                        name: "scope",
                        label: "Install Scope",
                        type: "scope",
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

export async function planInstall<T extends EntryInput<typeof entries>>(
    entry_input: T,
    select_results: SelectResults<typeof select>,
    config_input: ConfigInput<typeof config, T>,
): Promise<InstallOperation> {
    const tasks: Task[] = [];
    const app_id = generateAppId();

    const library_path = await getLibrary(null);
    const app_library_path = joinPaths(library_path, app_id);
    const contents_path = joinPaths(app_library_path, "contents");

    let target_path: string;
    switch (entry_input.type) {
        case "file":
            target_path = joinPaths(contents_path, entry_input.name);
            tasks.push({
                "file.copy": {
                    from: entry_input.path,
                    to: contents_path,
                },
            });
            break;
        case "dir":
            target_path = joinPaths(contents_path, select_results.child_path);
            tasks.push({
                "dir.copy": {
                    from: entry_input.path,
                    to: contents_path,
                },
            });
            break;
        case "archive":
            target_path = joinPaths(contents_path, select_results.child_path);
            tasks.push({
                "archive.extract": {
                    archive_path: entry_input.path,
                    destination_path: contents_path,
                    password: entry_input.password,
                },
            });
            break;
    }

    if (config_input.desktop_shortcut) {
        tasks.push({
            "shortcut.create": {
                shortcut_dir_path: "desktop",
                shortcut_name: config_input.name,
                shortcut_icon_path: null,
                target_path: target_path,
            },
        });
    }

    if (config_input.start_menu_shortcut) {
        tasks.push({
            "shortcut.create": {
                shortcut_dir_path: {
                    start_menu: {
                        scope: config_input.scope,
                        id: app_id,
                    },
                },
                shortcut_name: config_input.name,
                shortcut_icon_path: null,
                target_path: target_path,
            },
        });
    }

    if (config_input.register_uninstall) {
        const values: [string, string][] = [
            ["Comments", "Installed with AppPorter"],
            ["DisplayIcon", target_path],
            ["DisplayName", config_input.name],
            ["InstallLocation", contents_path],
            ["NoModify", "0"],
            ["NoRemove", "0"],
            ["NoRepair", "0"],
        ];

        const version = config_input.version;
        if (version) {
            values.push(["DisplayVersion", version]);
        }

        const publisher = config_input.publisher;
        if (publisher) {
            values.push(["Publisher", publisher]);
        }

        tasks.push({
            "registry.create": {
                key_path: {
                    uninstall: {
                        scope: config_input.scope,
                        name: `AppPorter ${app_id}`,
                    },
                },
                value: values,
            },
        });
    }

    return {
        new_app: {
            id: app_id,
            name: config_input.name,
            icon: null,
            publisher: config_input.publisher,
            version: config_input.version,
            entry_points: [
                {
                    name: config_input.name,
                    path: target_path,
                    executable_type: config_input.executable_type,
                },
            ],
        },
        tasks,
        library_path,
    };
}
