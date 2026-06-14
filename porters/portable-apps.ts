import { definePorter, defineInstall, derived } from "porter-sdk";
import type { Task } from "porter-types";

export default definePorter({
    identifier: "portable-apps",
    name: "Portable Apps",
    version: "0.1.0",
    author: "intoop",
    description: "Managing portable apps",

    install: defineInstall()({
        inputs: {
            file: {
                extensions: ["exe", "ps1", "bat", "cmd"],
            },
            dir: {},
            archive: {},
        },

        async config({ inputValue }) {
            const { archiveSelectPath, getFileMetadata, extractFile, selectPath, getPreferences } =
                await import("porter-helpers");

            const preferences = await getPreferences();
            const scope = preferences.installPreferences.scope;
            const installPath =
                preferences.installPreferences[scope].installPath ??
                preferences.installPreferences.currentUser.installPath ??
                preferences.installPreferences.allUsers.installPath ??
                "";

            let childPath: string;
            switch (inputValue.type) {
                case "file":
                    childPath = inputValue.path;
                    break;
                case "dir":
                    childPath = await selectPath(inputValue.path);
                    break;
                case "archive":
                    childPath = await archiveSelectPath(inputValue.path);
                    break;
            }

            let filePath: string;
            if (inputValue.type === "archive") {
                filePath = await extractFile(inputValue.path, childPath, inputValue.password);
            } else {
                filePath = inputValue.path;
            }
            const file_metadata = await getFileMetadata(filePath);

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
                                default: file_metadata.name,
                            },
                            {
                                name: "version",
                                label: "Version",
                                type: "string",
                                default: file_metadata.version,
                            },
                            {
                                name: "publisher",
                                label: "Publisher",
                                type: "string",
                                default: file_metadata.publisher,
                            },
                            {
                                name: "executableType",
                                label: "Executable Type",
                                type: "executableType",
                                default: file_metadata.executableType,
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
        },

        async plan({ inputValue, configResult, configState }) {
            const { joinPaths, generateAppId } = await import("porter-helpers");

            const tasks: Task[] = [];
            const appId = generateAppId();

            const appLibraryPath = joinPaths(configResult.installPath, appId);
            const contentsPath = joinPaths(appLibraryPath, "contents");

            let targetPath: string;
            switch (inputValue.type) {
                case "file":
                    targetPath = joinPaths(contentsPath, inputValue.name);
                    tasks.push({
                        "file.copy": {
                            from: inputValue.path,
                            to: contentsPath,
                        },
                    });
                    break;
                case "dir":
                    targetPath = joinPaths(contentsPath, configState.childPath);
                    tasks.push({
                        "dir.copy": {
                            from: inputValue.path,
                            to: contentsPath,
                        },
                    });
                    break;
                case "archive":
                    targetPath = joinPaths(contentsPath, configState.childPath);
                    tasks.push({
                        "archive.extract": {
                            archivePath: inputValue.path,
                            destinationPath: contentsPath,
                            password: inputValue.password,
                        },
                    });
                    break;
            }

            if (configResult.desktopShortcut) {
                tasks.push({
                    "shortcut.create": {
                        shortcutDirPath: "desktop",
                        shortcutName: configResult.name,
                        targetPath,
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
                        targetPath,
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

                if (configResult.version) {
                    values.push(["DisplayVersion", configResult.version]);
                }

                if (configResult.publisher) {
                    values.push(["Publisher", configResult.publisher]);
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
                    id: appId,
                    name: configResult.name,
                    publisher: configResult.publisher,
                    version: configResult.version,
                    entryPoints: [
                        {
                            name: configResult.name,
                            target: {
                                kind: "command",
                                command: targetPath,
                                arguments: [],
                                executableType: configResult.executableType,
                            },
                            isPrimary: true,
                        },
                    ],
                },
                tasks,
            };
        },
    }),

    uninstall: derived(),
    repair: derived(),
});
