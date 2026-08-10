import { definePorter, defineConfigPage, derived } from "porter-sdk";

export default definePorter({
    name: "Portable Apps",
    version: "0.1.0",
    author: "intoop",
    description: "Managing portable apps",

    install: {
        inputs: {
            file: {
                extensions: ["exe", "ps1", "bat", "cmd"],
            },
            dir: {},
            archive: {},
        },

        async declare({ inputValue, instanceId, tasks }) {
            const { getFileMetadata, extractFile, getPreferences, joinPaths } =
                await import("porter-helpers");

            const preferences = await getPreferences();
            const scope = preferences.installPreferences.scope;
            const installPath =
                preferences.installPreferences[scope].installPath ??
                preferences.installPreferences.currentUser.installPath ??
                preferences.installPreferences.allUsers.installPath ??
                "";

            let exePath: string;
            switch (inputValue.type) {
                case "file":
                    exePath = inputValue.path;
                    break;
                case "dir":
                case "archive":
                    ({ exePath } = await defineConfigPage({
                        default: {
                            exePath: {
                                type: {
                                    subdirectory: {
                                        extensions: ["exe", "ps1", "bat", "cmd"],
                                        expendedByDefault: true,
                                    },
                                },
                            },
                        },
                    }));
                    break;
            }

            let filePath: string;
            if (inputValue.type === "archive") {
                filePath = await extractFile(inputValue.path, exePath, inputValue.password);
            } else {
                filePath = inputValue.path;
            }
            const fileMetadata = await getFileMetadata(filePath);

            const configValue = await defineConfigPage({
                details: {
                    name: { type: "string", default: fileMetadata.name },
                    version: { type: "string", default: fileMetadata.version },
                    author: { type: "string", default: fileMetadata.publisher },
                    executableType: {
                        type: "executableType",
                        default: fileMetadata.executableType,
                    },
                },
                config: {
                    scope: { type: "scope", default: scope },
                    installPath: { type: "path", default: installPath },
                    desktopShortcut: { type: "bool", default: false },
                    startMenuShortcut: { type: "bool", default: true },
                    registerUninstall: { type: "bool", default: true },
                },
            });

            const appLibraryPath = joinPaths(configValue.installPath, instanceId);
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
                    targetPath = joinPaths(contentsPath, exePath);
                    tasks.push({
                        "dir.copy": {
                            from: inputValue.path,
                            to: contentsPath,
                        },
                    });
                    break;
                case "archive":
                    targetPath = joinPaths(contentsPath, exePath);
                    tasks.push({
                        "archive.extract": {
                            archivePath: inputValue.path,
                            destinationPath: contentsPath,
                            password: inputValue.password,
                        },
                    });
                    break;
            }

            if (configValue.desktopShortcut) {
                tasks.push({
                    "shortcut.create": {
                        shortcutDirPath: "desktop",
                        shortcutName: configValue.name,
                        targetPath,
                    },
                });
            }

            if (configValue.startMenuShortcut) {
                tasks.push({
                    "shortcut.create": {
                        shortcutDirPath: {
                            startMenu: {
                                scope: configValue.scope,
                                id: instanceId,
                            },
                        },
                        shortcutName: configValue.name,
                        targetPath,
                    },
                });
            }

            if (configValue.registerUninstall) {
                const values: [string, string][] = [
                    ["Comments", "Installed with AppPorter"],
                    ["DisplayIcon", targetPath],
                    ["DisplayName", configValue.name],
                    ["InstallLocation", contentsPath],
                    ["NoModify", "0"],
                    ["NoRemove", "0"],
                    ["NoRepair", "0"],
                ];

                if (configValue.version) {
                    values.push(["DisplayVersion", configValue.version]);
                }

                if (configValue.author) {
                    values.push(["Publisher", configValue.author]);
                }

                tasks.push({
                    "registry.create": {
                        keyPath: {
                            uninstall: {
                                scope: configValue.scope,
                                name: `AppPorter ${instanceId}`,
                            },
                        },
                        value: values,
                    },
                });
            }

            return {
                instance: {
                    id: instanceId,
                    name: configValue.name,
                    author: configValue.author,
                    version: configValue.version,
                    entryPoints: [
                        {
                            name: configValue.name,
                            target: {
                                kind: "command",
                                command: targetPath,
                                arguments: [],
                                executableType: configValue.executableType,
                            },
                            isPrimary: true,
                        },
                    ],
                },
                tasks,
            };
        },
    },

    uninstall: derived(),
    repair: derived(),
});
