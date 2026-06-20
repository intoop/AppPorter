import type {
    Inputs,
    ExecutableType,
    FieldType,
    InstallOperation,
    JsonValue,
    ModifyOperation,
    RepairOperation,
    Scope,
    TaskList,
    UninstallOperation,
    InputValue as BaseInputValue,
    UpdateOperation,
} from "porter-types";

type InputValue<TInputs extends Partial<Inputs>> = Extract<
    BaseInputValue,
    { type: keyof TInputs & BaseInputValue["type"] }
>;

type ConfigField = {
    readonly labelKey?: string;
    readonly type: FieldType;
    readonly default?: JsonValue;
};

type ConfigPage = Record<string, Record<string, ConfigField>>;

type ConfigFieldKeys<TConfig extends ConfigPage> = {
    [TSection in keyof TConfig]: keyof TConfig[TSection];
}[keyof TConfig];

type ConfigFieldByKey<TConfig extends ConfigPage, TKey extends ConfigFieldKeys<TConfig>> = {
    [TSection in keyof TConfig]: TKey extends keyof TConfig[TSection]
        ? TConfig[TSection][TKey]
        : never;
}[keyof TConfig];

type ConfigValue<TItem extends ConfigField> = TItem["type"] extends "bool"
    ? boolean
    : TItem["type"] extends "number"
      ? number
      : TItem["type"] extends "string" | "path"
        ? string
        : TItem["type"] extends "scope"
          ? Scope
          : TItem["type"] extends "executableType"
            ? ExecutableType
            : TItem["type"] extends { readonly select: { readonly type: infer TSelectType } }
              ? TSelectType extends "multiple"
                  ? string[]
                  : string
              : TItem["type"] extends { readonly subdirectory: unknown }
                ? string
                : TItem extends { readonly default: infer TDefault }
                  ? TDefault
                  : unknown;

type ConfigValueObject<TConfig extends ConfigPage> = {
    [TKey in ConfigFieldKeys<TConfig> & string]: ConfigValue<ConfigFieldByKey<TConfig, TKey>>;
};

declare const installDefinition: unique symbol;

type DefinedInstall = {
    readonly [installDefinition]: true;
};

type DerivedOperation = {
    readonly derived: true;
};

type CustomOperation<TOperation> = {
    readonly plan: (context: { appId: string }) => Promise<TOperation>;
};

type PorterDefinition = {
    readonly identifier: string;
    readonly name: string;
    readonly icon?: string;
    readonly version: string;
    readonly author: string;
    readonly description: string;

    readonly install?: DefinedInstall;
    readonly uninstall?: DerivedOperation | CustomOperation<UninstallOperation>;
    readonly repair?: DerivedOperation | CustomOperation<RepairOperation>;
    readonly modify?: DerivedOperation | CustomOperation<ModifyOperation>;
    readonly update?: DerivedOperation | CustomOperation<UpdateOperation>;
};

export declare function defineInstall(): <
    const TInputs extends Partial<Inputs>,
    const TConfigValue extends object,
>(definition: {
    readonly inputs: TInputs;
    config(context: { inputValue: InputValue<NoInfer<TInputs>> }): Promise<TConfigValue>;
    plan(context: {
        inputValue: InputValue<NoInfer<TInputs>>;
        configValue: TConfigValue;
        appId: string;
        tasks: TaskList;
    }): Promise<InstallOperation>;
}) => DefinedInstall;

export declare function defineConfigPage<const TConfig extends ConfigPage>(
    config: TConfig,
): Promise<ConfigValueObject<TConfig>>;

export declare function derived(): DerivedOperation;

export declare function definePorter<const TPorter extends PorterDefinition>(
    porter: TPorter,
): TPorter;
