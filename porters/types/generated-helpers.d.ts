import type { Preferences, ExeDetails } from "./generated-types";

export function getPreferences(): Promise<Preferences>;

export function getFileMetadata(path: string): Promise<ExeDetails>;

export function extractFile(
    archive_path: string,
    selected_path: string,
    password?: string,
): Promise<string>;

export function joinPaths(path1: string, path2: string): string;

export function generateAppId(): string;

export function selectPath(path: string): Promise<string>;

export function archiveSelectPath(path: string): Promise<string>;
