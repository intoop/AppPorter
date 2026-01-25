import { ConfigInput } from "porter-sdk/config-input";
import {
    EntryInput,
    getFileMetadata,
    extract,
    Task,
    getLibrary,
    joinPaths,
    Metadata,
    Entries,
} from "porter-sdk/types";

export const metadata: Metadata = {
    identifier: "portable-apps",
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable apps",
} as const;

export const entries: Entries = {
    archive: {
        enable_select: true,
        folder_only: false,
        filter_extensions: [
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
        select_extensions: ["*"],
    },
    dir: {
        enable_select: true,
        folder_only: false,
        filter_extensions: [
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
        select_extensions: ["*"],
    },
    executable: {},
} as const;

export async function config(entry_input: EntryInput) {
    let file_path: string;
    if (entry_input.type === "archive") {
        file_path = await extract(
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
    app_id: string,
): Promise<Task[]> {
    console.log("Install called with:");
    console.log("  entry_input:", JSON.stringify(entry_input));
    console.log("  config_input:", JSON.stringify(config_input));
    console.log("  app_id:", app_id);

    if (!config_input || typeof config_input !== "object") {
        throw new Error("config_input is required and must be an object");
    }
    if (!config_input.name || typeof config_input.name !== "string") {
        throw new Error("config_input.name is required and must be a string");
    }

    const tasks: Task[] = [];

    const library_path = await getLibrary(null);
    console.log("  library_path:", library_path);

    const temp_path = joinPaths(library_path, "temp_path");
    const contents_path = joinPaths(library_path, "contents");
    console.log("  temp_path:", temp_path);
    console.log("  contents_path:", contents_path);

    if (entry_input.type === "executable") {
        const path = entry_input.path;
        const renamed_file = `${config_input.name}.exe`;
        const target_file = joinPaths(temp_path, renamed_file);
        tasks.push({
            "dir.copy_file": {
                from: path,
                to: target_file,
            },
        });
    } else if (entry_input.type === "archive") {
        tasks.push({
            "archive.extract": {
                archive_path: entry_input.archive_path,
                destination_path: temp_path,
                password: entry_input.password,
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

    const exe_path = `${config_input.name}.exe`;
    const target_path = joinPaths(contents_path, exe_path);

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

    return tasks;
}
