export type Archive = { "archive.extract": Extract };

export type ArchiveEntry = Record<string, never>;

export type ArchiveEntryInput = {
    path: string;
    parentPath: string;
    name: string;
    password: string | null;
};

export type Dir = { "dir.copy": DirCopy } | { "dir.move": DirMove } | { "dir.delete": DirDelete };

export type DirCopy = { from: string; to: string; toExistedBefore?: boolean | null };

export type DirDelete = { path: string; pathExistedBefore?: boolean | null };

export type DirEntry = Record<string, never>;

export type DirEntryInput = { path: string; parentPath: string; name: string };

export type DirMove = { from: string; to: string; toExistedBefore?: boolean | null };

export type Entries = {
    file: FileEntry | null;
    dir: DirEntry | null;
    archive: ArchiveEntry | null;
    url: UrlEntry | null;
    name: NameEntry | null;
    other: OtherEntry | null;
};

export type EntryInput =
    | ({ type: "file" } & FileEntryInput)
    | ({ type: "dir" } & DirEntryInput)
    | ({ type: "archive" } & ArchiveEntryInput)
    | ({ type: "url" } & UrlEntryInput)
    | ({ type: "name" } & NameEntryInput)
    | ({ type: "other" } & OtherEntryInput);

export type EntryPoint = { name: string; path: string; executableType: ExecutableType };

export type ExecutableType = "gui" | "cli";

export type Extract = {
    archivePath: string;
    destinationPath: string;
    password: string | null;
    rollbackExistedBefore?: boolean | null;
};

export type File = { "file.copy": FileCopy };

export type FileCopy = { from: string; to: string; toExistedBefore?: boolean | null };

export type FileEntry = { supportedExtensions: string[] };

export type FileEntryInput = { path: string; parentPath: string; name: string; extension: string };

export type InstallOperation = { newApp: NewApp; tasks: Task[] };

export type Metadata = {
    name: string;
    icon: string | null;
    version: string;
    author: string;
    description: string;
};

export type ModifyOperation = { appId: string; enabled: boolean; derived: boolean; tasks: Task[] };

export type NameEntry = { supportedNames: string[]; supportSearchFn: boolean };

export type NameEntryInput = { name: string; version: string | null };

export type NewApp = {
    id: string;
    name: string;
    icon: string | null;
    publisher: string | null;
    version: string | null;
    entryPoints: EntryPoint[];
};

export type NoopTask = null;

export type Operation =
    | { install: InstallOperation }
    | { uninstall: UninstallOperation }
    | { update: UpdateOperation }
    | { modify: ModifyOperation }
    | { repair: RepairOperation };

export type OtherEntry = Record<string, never>;

export type OtherEntryInput = { value: string };

export type PathShim = { "pathShim.add": PathShimAdd } | { "pathShim.delete": PathShimDelete };

export type PathShimAdd = {
    scope: Scope;
    mainLibraryPath: string;
    name: string;
    targetPath: string;
    isGui: boolean;
    existedBefore?: boolean | null;
};

export type PathShimDelete = {
    scope: Scope;
    mainLibraryPath: string;
    name: string;
    restoreInfo?: [string, boolean] | null;
};

export type Registry =
    | { "registry.create": RegistryCreate }
    | { "registry.remove": RegistryRemove };

export type RegistryCreate = { keyPath: RegistryKeyPath; value: [string, string][] };

export type RegistryKeyPath =
    | { uninstall: { scope: Scope; name: string } }
    | { custom: { scope: Scope; path: string } };

export type RegistryRemove = { keyPath: RegistryKeyPath };

export type RepairOperation = { appId: string; enabled: boolean; derived: boolean; tasks: Task[] };

export type Scope = "currentUser" | "allUsers";

export type Shortcut =
    | { "shortcut.create": ShortcutCreate }
    | { "shortcut.delete": ShortcutDelete };

export type ShortcutCreate = {
    shortcutDirPath: ShortcutPath;
    shortcutName: string;
    shortcutIconPath: string | null;
    targetPath: string;
    existedBefore?: boolean | null;
};

export type ShortcutDelete = {
    shortcutPath: ShortcutPath;
    shortcutName: string;
    restoreTargetPath?: string | null;
    restoreIconPath?: string | null;
};

export type ShortcutPath =
    | "desktop"
    | { startMenu: { scope: Scope; id: string } }
    | "library"
    | "startUp"
    | { custom: string };

export type Task = NoopTask | Archive | Dir | File | PathShim | Registry | Shortcut;

export type UninstallOperation = { appId: string; derived: boolean; tasks: Task[] };

export type UpdateOperation = { appId: string; enabled: boolean; derived: boolean; tasks: Task[] };

export type UrlEntry = Record<string, never>;

export type UrlEntryInput = { url: string };
