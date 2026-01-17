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
    TEntryType extends "archive" | "dir" | "executable",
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
      : TEntryType extends "executable"
        ? {
              [K in TConfig["executable"][number]["config"][number]["name"]]: Extract<
                  TConfig["executable"][number]["config"][number],
                  { name: K }
              >["default"];
          }
        : never);

export type ConfigMapFromFunction<
    F extends (entry: EntryInput) => Promise<ConfigLike>,
> = InferConfigMap<Awaited<ReturnType<F>>>;

export type ConfigInput<
    F extends (entry: EntryInput) => Promise<ConfigLike>,
    E extends EntryInput,
> = InferConfigInput<Awaited<ReturnType<F>>, E["type"]>;
