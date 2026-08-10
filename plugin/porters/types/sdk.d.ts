import type {
    Inputs,
    ExecutableType,
    FieldType,
    InstallOperation,
    JsonValue,
    ModifyOperation,
    RepairOperation,
    Scope,
    Task,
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

type DerivedOperation = {
    readonly derived: true;
};

type CustomOperation<TOperation> = {
    readonly declare: (context: { instanceId: string }) => Promise<TOperation>;
};

type InstallDefinition<TInputs extends Partial<Inputs>> = {
    readonly inputs: TInputs;
    declare(context: {
        inputValue: InputValue<NoInfer<TInputs>>;
        instanceId: string;
        tasks: Task[];
    }): Promise<InstallOperation>;
};

type PorterDefinition<TInputs extends Partial<Inputs>> = {
    readonly name: string;
    readonly icon?: string;
    readonly version: string;
    readonly author: string;
    readonly description: string;

    readonly install: {
        readonly inputs: TInputs;
        declare(context: {
            inputValue: InputValue<NoInfer<TInputs>>;
            instanceId: string;
            tasks: Task[];
        }): Promise<InstallOperation>;
    };
    readonly uninstall: DerivedOperation | CustomOperation<UninstallOperation>;
    readonly repair?: DerivedOperation | CustomOperation<RepairOperation>;
    readonly modify?: DerivedOperation | CustomOperation<ModifyOperation>;
    readonly update?: DerivedOperation | CustomOperation<UpdateOperation>;
};

export declare function defineConfigPage<const TConfig extends ConfigPage>(
    config: TConfig,
): Promise<ConfigValueObject<TConfig>>;

export declare function derived(): DerivedOperation;

export declare function definePorter<
    const TInputs extends Partial<Inputs>,
    const TPorter extends PorterDefinition<TInputs>,
>(porter: PorterDefinition<TInputs> & TPorter): TPorter;
