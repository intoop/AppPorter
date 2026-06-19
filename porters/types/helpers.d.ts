import type { Preferences, ExeDetails } from "porter-types";

export function getPreferences(): Promise<Preferences>;

export function getFileMetadata(path: string): Promise<ExeDetails>;

export function extractFile(
    archivePath: string,
    selectedPath: string,
    password?: string,
): Promise<string>;

export function joinPaths(path1: string, path2: string): string;

export function generateAppId(): string;
