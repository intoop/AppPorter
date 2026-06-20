import { definePorter, defineInstall, defineConfigPage, derived } from "porter-sdk";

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
            const { getFileMetadata, extractFile, getPreferences } = await import("porter-helpers");

            const preferences = await getPreferences();
            const scope = preferences.installPreferences.scope;
            const installPath =
                preferences.installPreferences[scope].installPath ??
                preferences.installPreferences.currentUser.installPath ??
                preferences.installPreferences.allUsers.installPath ??
                "";

            let subdirectory: string;
            switch (inputValue.type) {
                case "file":
                    subdirectory = inputValue.path;
                    break;
                case "dir":
                case "archive":
                    ({ subdirectory } = (await defineConfigPage({
                        default: {
                            subdirectory: {
                                type: {
                                    subdirectory: {
                                        extensions: ["exe", "ps1", "bat", "cmd"],
                                    },
                                },
                            },
                        },
                    })) as { subdirectory: string });
                    break;
            }

            let filePath: string;
            if (inputValue.type === "archive") {
                filePath = await extractFile(inputValue.path, subdirectory, inputValue.password);
            } else {
                filePath = inputValue.path;
            }
            const fileMetadata = await getFileMetadata(filePath);

            const configValue = await defineConfigPage({
                details: {
                    name: { type: "string", default: fileMetadata.name },
                    version: { type: "string", default: fileMetadata.version },
                    publisher: { type: "string", default: fileMetadata.publisher },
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

            return { ...{ subdirectory }, ...configValue };
        },

        async plan({ inputValue, configValue, appId, tasks }) {
            const { joinPaths } = await import("porter-helpers");

            const appLibraryPath = joinPaths(configValue.installPath, appId);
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
                    targetPath = joinPaths(contentsPath, configValue.subdirectory);
                    tasks.push({
                        "dir.copy": {
                            from: inputValue.path,
                            to: contentsPath,
                        },
                    });
                    break;
                case "archive":
                    targetPath = joinPaths(contentsPath, configValue.subdirectory);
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
                                id: appId,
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

                if (configValue.publisher) {
                    values.push(["Publisher", configValue.publisher]);
                }

                tasks.push({
                    "registry.create": {
                        keyPath: {
                            uninstall: {
                                scope: configValue.scope,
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
                    name: configValue.name,
                    publisher: configValue.publisher,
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
    }),

    uninstall: derived(),
    repair: derived(),
});
