export const metadata = {
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable applications",
} as const;

export const inputs = {
    all: [
        {
            section_name: "Details",
            config: [
                {
                    name: "name",
                    label: "Name",
                    type: "string",
                    autofill: "",
                    default: "",
                },
                {
                    name: "version",
                    label: "Version",
                    type: "string",
                    autofill: "",
                    default: "",
                },
                {
                    name: "publisher",
                    label: "Publisher",
                    type: "string",
                    autofill: "",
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
    archive: {},
    executable: {},
    dir: {},
} as const;

export async function install(inputs: unknown) {
    let tasks = [];
}
