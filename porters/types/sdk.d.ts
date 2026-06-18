import type {
    Config,
    Inputs,
    ExecutableType,
    InstallOperation,
    ModifyOperation,
    RepairOperation,
    Scope,
    UninstallOperation,
    InputValue as BaseInputValue,
    Section,
    UpdateOperation,
} from "porter-types";

type InputValue<TInputs extends Partial<Inputs>> = Extract<
    BaseInputValue,
    { type: keyof TInputs & BaseInputValue["type"] }
>;

type ConfigItems<TConfig extends Config> = TConfig[number]["config"][number];

type ConfigValue<TItem extends Section["config"][number]> = TItem["type"] extends "bool"
    ? boolean
    : TItem["type"] extends "number"
      ? number
      : TItem["type"] extends "string" | "path"
        ? string
        : TItem["type"] extends "scope"
          ? Scope
          : TItem["type"] extends "executableType"
            ? ExecutableType
            : TItem["type"] extends { select: readonly [infer TSelectType, readonly string[]] }
              ? TSelectType extends "multiple"
                  ? string[]
                  : string
              : TItem["default"];

type ConfigValueObject<TConfig extends Config> = {
    [TItem in ConfigItems<TConfig> as TItem["name"]]: ConfigValue<TItem>;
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
    }): Promise<InstallOperation>;
}) => DefinedInstall;

export declare function defineConfigPage<const TConfig extends Config>(
    config: TConfig,
): Promise<ConfigValueObject<TConfig>>;

export declare function derived(): DerivedOperation;

export declare function definePorter<const TPorter extends PorterDefinition>(
    porter: TPorter,
): TPorter;
