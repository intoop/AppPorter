import { ConfigInput, ConfigState, EntryInput } from "porter-sdk/config-input";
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

export const identifier = "portable-apps";
export const metadata: Metadata = {
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable apps",
} as const;

export class Install {
    entries = {
        file: {
            supportedExtensions: ["exe", "msi", "bat", "cmd", "ps1", "vbs", "wsf", "com", "scr"],
        },
        dir: {},
        archive: {},
    } as const satisfies Partial<Entries>;

    async config(entryInput: EntryInput<typeof this.entries>) {
        let childPath;
        switch (entryInput.type) {
            case "file":
                childPath = entryInput.path;
                break;
            case "dir":
                childPath = await selectPath(entryInput.path);
                break;
            case "archive":
                childPath = await archiveSelectPath(entryInput.path);
                break;
        }

        let filePath: string;
        if (entryInput.type === "archive") {
            filePath = await extractFile(entryInput.path, childPath, entryInput.password);
        } else {
            filePath = entryInput.path;
        }
        const metadata = await getFileMetadata(filePath);

        return {
            state: { childPath },
            config: [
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
                            name: "executableType",
                            label: "Executable Type",
                            type: "executableType",
                            default: metadata.executableType,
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
                            default: "currentUser",
                        },
                        {
                            name: "desktopShortcut",
                            label: "Create Desktop Shortcut",
                            type: "bool",
                            default: false,
                        },
                        {
                            name: "startMenuShortcut",
                            label: "Create Start Menu Shortcut",
                            type: "bool",
                            default: true,
                        },
                        {
                            name: "registerUninstall",
                            label: "Create Register Entry",
                            type: "bool",
                            default: true,
                        },
                    ],
                },
            ],
        } as const;
    }

    async planInstall<T extends EntryInput<typeof this.entries>>(
        entryInput: T,
        configInput: ConfigInput<typeof this.config>,
        configState: ConfigState<typeof this.config>,
    ): Promise<InstallOperation> {
        const tasks: Task[] = [];
        const appId = generateAppId();

        const libraryPath = await getLibrary(null);
        const appLibraryPath = joinPaths(libraryPath, appId);
        const contentsPath = joinPaths(appLibraryPath, "contents");

        let targetPath: string;
        switch (entryInput.type) {
            case "file":
                targetPath = joinPaths(contentsPath, entryInput.name);
                tasks.push({
                    "file.copy": {
                        from: entryInput.path,
                        to: contentsPath,
                    },
                });
                break;
            case "dir":
                targetPath = joinPaths(contentsPath, configState.childPath);
                tasks.push({
                    "dir.copy": {
                        from: entryInput.path,
                        to: contentsPath,
                    },
                });
                break;
            case "archive":
                targetPath = joinPaths(contentsPath, configState.childPath);
                tasks.push({
                    "archive.extract": {
                        archivePath: entryInput.path,
                        destinationPath: contentsPath,
                        password: entryInput.password,
                    },
                });
                break;
        }

        if (configInput.desktopShortcut) {
            tasks.push({
                "shortcut.create": {
                    shortcutDirPath: "desktop",
                    shortcutName: configInput.name,
                    shortcutIconPath: null,
                    targetPath: targetPath,
                },
            });
        }

        if (configInput.startMenuShortcut) {
            tasks.push({
                "shortcut.create": {
                    shortcutDirPath: {
                        startMenu: {
                            scope: configInput.scope,
                            id: appId,
                        },
                    },
                    shortcutName: configInput.name,
                    shortcutIconPath: null,
                    targetPath: targetPath,
                },
            });
        }

        if (configInput.registerUninstall) {
            const values: [string, string][] = [
                ["Comments", "Installed with AppPorter"],
                ["DisplayIcon", targetPath],
                ["DisplayName", configInput.name],
                ["InstallLocation", contentsPath],
                ["NoModify", "0"],
                ["NoRemove", "0"],
                ["NoRepair", "0"],
            ];

            const version = configInput.version;
            if (version) {
                values.push(["DisplayVersion", version]);
            }

            const publisher = configInput.publisher;
            if (publisher) {
                values.push(["Publisher", publisher]);
            }

            tasks.push({
                "registry.create": {
                    keyPath: {
                        uninstall: {
                            scope: configInput.scope,
                            name: `AppPorter ${appId}`,
                        },
                    },
                    value: values,
                },
            });
        }

        return {
            newApp: {
                id: appId,
                name: configInput.name,
                icon: null,
                publisher: configInput.publisher,
                version: configInput.version,
                entryPoints: [
                    {
                        name: configInput.name,
                        path: targetPath,
                        executableType: configInput.executableType,
                    },
                ],
            },
            tasks,
            libraryPath,
        };
    }
}
