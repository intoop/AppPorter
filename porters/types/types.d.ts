export * from "./generated-types";
export * from "./generated-functions";

import type { Entries, EntryInput as BaseEntryInput, JsonValue } from "./generated-types";

type BivariantFunction<TArgs extends unknown[], TResult> = {
    bivarianceHack(...args: TArgs): TResult;
}["bivarianceHack"];

type JsonRecord = Record<string, JsonValue>;

type OperationMethod = BivariantFunction<unknown[], Promise<unknown>>;

export type PorterOperationClass = new () => {
    readonly config?: OperationMethod;
    readonly plan: OperationMethod;
};

export type DerivedOperation = { readonly derived: true };

export type PorterOperations = {
    readonly install: PorterOperationClass;
    readonly uninstall: PorterOperationClass | DerivedOperation;
    readonly repair?: PorterOperationClass | DerivedOperation;
    readonly modify?: PorterOperationClass;
    readonly update?: PorterOperationClass;
};

type SelectFunction = BivariantFunction<[BaseEntryInput], Promise<unknown>>;

type Defined<T> = Exclude<T, undefined | void>;

type NormalizeEmpty<T> = [Defined<T>] extends [never] ? Record<string, never> : Defined<T>;

export type SelectResults<F extends SelectFunction> = NormalizeEmpty<Awaited<ReturnType<F>>>;

type ConfigItem = { readonly name: string; readonly default: JsonValue };

type ConfigFunction = BivariantFunction<
    [BaseEntryInput, JsonRecord?],
    Promise<{
        readonly state: unknown;
        readonly config: readonly { readonly config: readonly ConfigItem[] }[];
    }>
>;

type ConfigItems<F extends ConfigFunction> = Awaited<
    ReturnType<F>
>["config"][number]["config"][number];

export type ConfigResult<F extends ConfigFunction> = {
    [K in ConfigItems<F>["name"]]: Extract<ConfigItems<F>, { name: K }>["default"];
};

export type ConfigState<F extends ConfigFunction> = Awaited<ReturnType<F>>["state"];

export type EntryInput<E extends Partial<Entries>> = {
    [K in keyof E]-?: E[K] extends null | undefined
        ? never
        : Extract<BaseEntryInput, { type: K & BaseEntryInput["type"] }>;
}[keyof E];
