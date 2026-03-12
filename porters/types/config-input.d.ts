import type {
    Entries,
    EntryInput as BaseEntryInput,
    JsonValue,
} from "porter-sdk/types";

type SelectFunction = {
    bivarianceHack(entry: BaseEntryInput): Promise<unknown>;
}["bivarianceHack"];

type NormalizeSelectResult<T> = [Exclude<T, undefined | void>] extends [never]
    ? Record<string, never>
    : Exclude<T, undefined | void>;

export type SelectResults<F extends SelectFunction> = NormalizeSelectResult<
    Awaited<ReturnType<F>>
>;

type ConfigLike = {
    readonly all: readonly {
        readonly config: readonly {
            readonly name: string;
            readonly default: JsonValue;
        }[];
    }[];
    readonly archive: readonly {
        readonly config: readonly {
            readonly name: string;
            readonly default: JsonValue;
        }[];
    }[];
    readonly dir: readonly {
        readonly config: readonly {
            readonly name: string;
            readonly default: JsonValue;
        }[];
    }[];
    readonly executable: readonly {
        readonly config: readonly {
            readonly name: string;
            readonly default: JsonValue;
        }[];
    }[];
};

type InferConfigMap<T extends ConfigLike> = {
    [K in T["all"][number]["config"][number]["name"]]: Extract<
        T["all"][number]["config"][number],
        { name: K }
    >["default"];
} & {
    [K in T["archive"][number]["config"][number]["name"]]: Extract<
        T["archive"][number]["config"][number],
        { name: K }
    >["default"];
} & {
    [K in T["dir"][number]["config"][number]["name"]]: Extract<
        T["dir"][number]["config"][number],
        { name: K }
    >["default"];
} & {
    [K in T["executable"][number]["config"][number]["name"]]: Extract<
        T["executable"][number]["config"][number],
        { name: K }
    >["default"];
};

type InferConfigInput<
    TConfig extends ConfigLike,
    TEntryType extends "archive" | "dir" | "file" | "executable",
> = {
    [K in TConfig["all"][number]["config"][number]["name"]]: Extract<
        TConfig["all"][number]["config"][number],
        { name: K }
    >["default"];
} & (TEntryType extends "archive"
    ? {
          [K in TConfig["archive"][number]["config"][number]["name"]]: Extract<
              TConfig["archive"][number]["config"][number],
              { name: K }
          >["default"];
      }
    : TEntryType extends "dir"
      ? {
            [K in TConfig["dir"][number]["config"][number]["name"]]: Extract<
                TConfig["dir"][number]["config"][number],
                { name: K }
            >["default"];
        }
      : TEntryType extends "file" | "executable"
        ? {
              [K in TConfig["executable"][number]["config"][number]["name"]]: Extract<
                  TConfig["executable"][number]["config"][number],
                  { name: K }
              >["default"];
          }
        : never);

type ConfigFunction = {
    bivarianceHack(
        entry: BaseEntryInput,
        selectResults?: Record<string, JsonValue>,
    ): Promise<ConfigLike>;
}["bivarianceHack"];

export type ConfigMapFromFunction<F extends ConfigFunction> = InferConfigMap<
    Awaited<ReturnType<F>>
>;

export type ConfigInput<
    F extends ConfigFunction,
    E extends BaseEntryInput,
> = InferConfigInput<Awaited<ReturnType<F>>, E["type"]>;

type InferEntryInput<TEntries extends Partial<Entries>> = {
    [K in keyof TEntries]-?: TEntries[K] extends null | undefined
        ? never
        : Extract<BaseEntryInput, { type: K & BaseEntryInput["type"] }>;
}[keyof TEntries];

export type EntryInput<E extends Partial<Entries>> = InferEntryInput<E>;
