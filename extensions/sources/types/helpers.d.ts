import type {
    Preferences,
    ExeDetails,
    HttpFetchResult,
    HttpHeadResult,
    FileStat,
    DirEntryInfo,
    DiskSpaceInfo,
    PeInfo,
    MsiInfo,
    LnkInfo,
    JsonValue,
    RegistryList,
    InstalledProgram,
    OsInfo,
    EnvPathInfo,
    ProcessEntry,
    SemverInfo,
    ChecksumEntry,
    ExecResult,
} from "source-types";

export function getPreferences(): Promise<Preferences>;

export function getFileMetadata(path: string): Promise<ExeDetails>;

export function extractFile(
    archivePath: string,
    selectedPath: string,
    password?: string,
): Promise<string>;

export function joinPaths(path1: string, path2: string): string;

export function httpFetch(url: string): Promise<HttpFetchResult>;

export function httpHead(url: string): Promise<HttpHeadResult>;

export function fsExists(path: string): Promise<boolean>;

export function fsStat(path: string): Promise<FileStat>;

export function fsReadDir(path: string): Promise<DirEntryInfo[]>;

export function fsGlob(pattern: string): Promise<string[]>;

export function fsReadText(path: string, encoding?: string): Promise<string>;

export function fsReadBinary(path: string, maxSize: number): Promise<number[]>;

export function fsDiskSpace(path: string): DiskSpaceInfo;

export function fsHash(path: string, algo: string): Promise<string>;

export function fsFindExecutable(name: string): string | null;

export function pathJoin(parts: string[]): string;

export function pathNormalize(path: string): string;

export function pathBasename(path: string): string;

export function pathDirname(path: string): string;

export function pathExtname(path: string): string;

export function pathKnown(id: string): string;

export function archiveList(path: string): Promise<string[]>;

export function archiveReadEntry(path: string, entry: string, maxSize: number): Promise<number[]>;

export function binaryPeInfo(path: string): Promise<PeInfo>;

export function binaryExtractIcon(path: string): string;

export function binaryMsiInfo(path: string): Promise<MsiInfo>;

export function binaryInstallerDetect(path: string): Promise<string>;

export function binaryLnkInfo(path: string): LnkInfo;

export function registryGet(key: string, valueName?: string): JsonValue | null;

export function registryList(key: string): RegistryList;

export function registryExists(key: string, valueName?: string): boolean;

export function registryInstalledPrograms(): InstalledProgram[];

export function sysOs(): OsInfo;

export function sysArch(): string;

export function sysLocale(): string | null;

export function sysIsElevated(): boolean;

export function sysEnv(name: string): string | null;

export function sysEnvPath(): EnvPathInfo;

export function sysProcessList(filter?: string): ProcessEntry[];

export function sysIsFileLocked(path: string): boolean;

export function parseToml(text: string): JsonValue;

export function parseYaml(text: string): JsonValue;

export function parseIni(text: string): JsonValue;

export function parseXml(text: string): JsonValue;

export function parseVdf(text: string): JsonValue;

export function parseSemver(version: string): SemverInfo;

export function parseCompareVersions(a: string, b: string): number;

export function parseChecksumFile(text: string): ChecksumEntry[];

export function execRun(cmd: string, args: string[], timeoutMs?: number): Promise<ExecResult>;
