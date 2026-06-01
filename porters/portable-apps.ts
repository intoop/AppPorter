import type {
    ConfigResult,
    ConfigState,
    EntryInput,
    Task,
    Metadata,
    Entries,
    InstallOperation,
} from "porter-types";

export const identifier = "portable-apps";
export const metadata: Metadata = {
    name: "Portable Apps",
    icon: null,
    version: "1.0.0",
    author: "intoop",
    description: "Managing portable apps",
} as const;

export const entries = {
    file: {
        supportedExtensions: ["exe", "msi", "bat", "cmd", "ps1", "vbs", "wsf", "com", "scr"],
    },
    dir: {},
    archive: {},
} as const satisfies Partial<Entries>;

export class Install {
    async config(entryInput: EntryInput<typeof entries>) {
        const { archiveSelectPath, getFileMetadata, extractFile, selectPath, getPreferences } =
            await import("porter-helpers");

        const preferences = await getPreferences();
        const scope = preferences.installPreferences.scope;
        const installPath =
            preferences.installPreferences[scope].installPath ??
            preferences.installPreferences.currentUser.installPath ??
            preferences.installPreferences.allUsers.installPath ??
            "";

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
                            default: scope,
                        },
                        {
                            name: "installPath",
                            label: "Install Path",
                            type: "path",
                            default: installPath,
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

    async plan(
        entryInput: EntryInput<typeof entries>,
        configResult: ConfigResult<typeof this.config>,
        configState: ConfigState<typeof this.config>,
    ): Promise<InstallOperation> {
        const { joinPaths, generateAppId } = await import("porter-helpers");

        const tasks: Task[] = [];
        const appId = generateAppId();

        const appLibraryPath = joinPaths(configResult.installPath, appId);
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

        if (configResult.desktopShortcut) {
            tasks.push({
                "shortcut.create": {
                    shortcutDirPath: "desktop",
                    shortcutName: configResult.name,
                    shortcutIconPath: null,
                    targetPath: targetPath,
                },
            });
        }

        if (configResult.startMenuShortcut) {
            tasks.push({
                "shortcut.create": {
                    shortcutDirPath: {
                        startMenu: {
                            scope: configResult.scope,
                            id: appId,
                        },
                    },
                    shortcutName: configResult.name,
                    shortcutIconPath: null,
                    targetPath: targetPath,
                },
            });
        }

        if (configResult.registerUninstall) {
            const values: [string, string][] = [
                ["Comments", "Installed with AppPorter"],
                ["DisplayIcon", targetPath],
                ["DisplayName", configResult.name],
                ["InstallLocation", contentsPath],
                ["NoModify", "0"],
                ["NoRemove", "0"],
                ["NoRepair", "0"],
            ];

            const version = configResult.version;
            if (version) {
                values.push(["DisplayVersion", version]);
            }

            const publisher = configResult.publisher;
            if (publisher) {
                values.push(["Publisher", publisher]);
            }

            tasks.push({
                "registry.create": {
                    keyPath: {
                        uninstall: {
                            scope: configResult.scope,
                            name: `AppPorter ${appId}`,
                        },
                    },
                    value: values,
                },
            });
        }

        return {
            newApp: {
                name: configResult.name,
                icon: null,
                publisher: configResult.publisher,
                version: configResult.version,
                entryPoints: [
                    {
                        name: configResult.name,
                        target: {
                            kind: "command",
                            command: targetPath,
                            arguments: [],
                            workingDirectory: null,
                            executableType: configResult.executableType,
                        },
                        isPrimary: true,
                    },
                ],
            },
            tasks,
        };
    }
}

export class Uninstall {
    derived = true;
}

export class Repair {
    derived = true;
}
