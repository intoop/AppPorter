import { fileMetadata } from "porter-sdk";

export const metadata = {
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable apps",
} as const;

export const entries = {
    archive: {
        settings: {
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
            selectExtensions: "*",
        },
    },
    dir: {
        settings: {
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
            selectExtensions: "*",
        },
    },
    executable: {},
} as const;

export async function inputs(inputs: unknown): Promise<unknown> {
    const metadata = await fileMetadata(inputs.executable_path);

    return {
        all: [
            {
                section_name: "Details",
                config: [
                    {
                        name: "name",
                        label: "Name",
                        type: "string",
                        autofill: metadata.name,
                        default: "",
                    },
                    {
                        name: "version",
                        label: "Version",
                        type: "string",
                        autofill: metadata.version,
                        default: "",
                    },
                    {
                        name: "publisher",
                        label: "Publisher",
                        type: "string",
                        autofill: metadata.publisher,
                        default: "",
                    },
                ],
            },
            {
                section_name: "Config",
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
            },
        ],
    } as const;
}

export async function install(inputs: unknown) {
    let tasks = [];
}
