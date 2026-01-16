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
    let tasks = [];
}
