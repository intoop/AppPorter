import type {
    Inputs,
    ExecutableType,
    InstallOperation,
    ModifyOperation,
    RepairOperation,
    Scope,
    UninstallOperation,
    ConfigState as BaseConfigState,
    InputValue as BaseInputValue,
    Input,
    Section,
    UpdateOperation,
} from "porter-types";

type InputValue<TInputs extends Partial<Inputs>> = Extract<
    BaseInputValue,
    { type: keyof TInputs & BaseInputValue["type"] }
>;

type ConfigInput = Readonly<Input>;

type ConfigSection = Readonly<Omit<Section, "config">> & {
    readonly config: readonly ConfigInput[];
};

type ConfigOutput = Readonly<Omit<BaseConfigState, "config">> & {
    readonly config: readonly ConfigSection[];
};

type ConfigItems<TConfigOutput extends ConfigOutput> =
    TConfigOutput["config"][number]["config"][number];

type ConfigValue<TItem extends ConfigItems<ConfigOutput>> = TItem["type"] extends "bool"
    ? boolean
    : TItem["type"] extends "string" | "path"
      ? string
      : TItem["type"] extends "scope"
        ? Scope
        : TItem["type"] extends "executableType"
          ? ExecutableType
          : TItem["default"];

type ConfigResult<TConfigOutput extends ConfigOutput> = {
    [TItem in ConfigItems<TConfigOutput> as TItem["name"]]: ConfigValue<TItem>;
};

type ConfigStateValue<TConfigOutput extends ConfigOutput> = TConfigOutput["state"];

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
    const TConfigOutput extends ConfigOutput,
>(definition: {
    readonly inputs: TInputs;
    config(context: { inputValue: InputValue<NoInfer<TInputs>> }): Promise<TConfigOutput>;
    plan(context: {
        inputValue: InputValue<NoInfer<TInputs>>;
        configResult: ConfigResult<TConfigOutput>;
        configState: ConfigStateValue<TConfigOutput>;
    }): Promise<InstallOperation>;
}) => DefinedInstall;

export declare function derived(): DerivedOperation;

export declare function definePorter<const TPorter extends PorterDefinition>(
    porter: TPorter,
): TPorter;
