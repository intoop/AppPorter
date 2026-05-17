import type { Entries, EntryInput as BaseEntryInput, JsonValue } from "porter-sdk/types";

type SelectFunction = {
    bivarianceHack(entry: BaseEntryInput): Promise<unknown>;
}["bivarianceHack"];

type NormalizeSelectResult<T> = [Exclude<T, undefined | void>] extends [never]
    ? Record<string, never>
    : Exclude<T, undefined | void>;

export type SelectResults<F extends SelectFunction> = NormalizeSelectResult<Awaited<ReturnType<F>>>;

type ConfigGroup = {
    readonly config: readonly {
        readonly name: string;
        readonly default: JsonValue;
    }[];
};

type Config = readonly ConfigGroup[];

type ConfigResult = {
    readonly state: unknown;
    readonly config: Config;
};

type InferConfigMap<TConfig extends Config> = {
    [K in TConfig[number]["config"][number]["name"]]: Extract<
        TConfig[number]["config"][number],
        { name: K }
    >["default"];
};

type ConfigFunction = {
    bivarianceHack(
        entry: BaseEntryInput,
        selectResults?: Record<string, JsonValue>,
    ): Promise<ConfigResult>;
}["bivarianceHack"];

export type ConfigMapFromFunction<F extends ConfigFunction> = InferConfigMap<
    Awaited<ReturnType<F>>["config"]
>;

export type ConfigInput<F extends ConfigFunction> = InferConfigMap<
    Awaited<ReturnType<F>>["config"]
>;

export type ConfigState<F extends ConfigFunction> = Awaited<ReturnType<F>>["state"];

type InferEntryInput<TEntries extends Partial<Entries>> = {
    [K in keyof TEntries]-?: TEntries[K] extends null | undefined
        ? never
        : Extract<BaseEntryInput, { type: K & BaseEntryInput["type"] }>;
}[keyof TEntries];

export type EntryInput<E extends Partial<Entries>> = InferEntryInput<E>;
