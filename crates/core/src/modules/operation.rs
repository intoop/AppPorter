pub use inner::{
    Draft, InstallDraft, InstallOperation, ModifyDraft, ModifyOperation, Operation, RepairDraft,
    RepairOperation, UninstallDraft, UninstallOperation, UpdateDraft, UpdateOperation,
};

mod inner {
    use anyhow::Context as _;
    use rquickjs::Object;
    use serde_json::Value as JsonValue;

    use crate::{
        app::{App, AppDatabase, NewApp},
        entry::EntryInput,
        porter::{ConfigResult, ConfigState, JsCtxExt as _, JsRuntime, Porter, load_porter_module},
        prelude::*,
        transaction::{
            PlannedTransaction,
            progress::{StageProgress, TaskProgress, TotalProgress},
            tasks::TaskList,
        },
    };

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Draft {
        Install(Box<InstallDraft>),
        Uninstall(Box<UninstallDraft>),
        Repair(Box<RepairDraft>),
        Modify(Box<ModifyDraft>),
        Update(Box<UpdateDraft>),
    }

    impl Draft {
        pub async fn config(&self) -> Result<ConfigState> {
            let runtime = JsRuntime::new().await?;

            runtime
                .with(|js_ctx| {
                    let (porter, class_name, input) = match self {
                        Draft::Install(install) => (
                            &install.porter,
                            "Install",
                            serde_json::to_string(&install.entry_input)
                                .context("Failed to serialize install entry input")?,
                        ),
                        Draft::Uninstall(uninstall) => (
                            &uninstall.porter,
                            "Uninstall",
                            serde_json::to_string(&uninstall.app_id)
                                .context("Failed to serialize uninstall app id")?,
                        ),
                        Draft::Repair(repair) => (
                            &repair.porter,
                            "Repair",
                            serde_json::to_string(&repair.app_id)
                                .context("Failed to serialize repair app id")?,
                        ),
                        Draft::Modify(modify) => (
                            &modify.porter,
                            "Modify",
                            serde_json::to_string(&modify.app_id)
                                .context("Failed to serialize modify app id")?,
                        ),
                        Draft::Update(update) => (
                            &update.porter,
                            "Update",
                            serde_json::to_string(&update.app_id)
                                .context("Failed to serialize update app id")?,
                        ),
                    };

                    let porter_module = load_porter_module(&js_ctx, &porter.script, true)?;
                    js_ctx.globals().set("__porterModule", porter_module.clone())?;

                    if !has_class(&porter_module, class_name)? {
                        return match class_name {
                            "Install" | "Uninstall" => Err(anyhow!(
                                "{class_name} class must be implemented in porter"
                            )),
                            _ => Ok(empty_config_state()),
                        };
                    }

                    if !has_method(&js_ctx, class_name, "config")? {
                        return Ok(empty_config_state());
                    }

                    js_ctx.globals().set("__configInput", input)?;
                    eval_json(
                        &js_ctx,
                        &format!(
                            "(async () => {{ const C = globalThis.__porterModule[{class_name:?}]; const i = new C(); const r = await i.config(JSON.parse(globalThis.__configInput)); return JSON.stringify(r); }})()"
                        ),
                    )
                })
                .await
        }

        pub async fn plan_operation(self) -> Result<Operation> {
            let runtime = JsRuntime::new().await?;

            match self {
                Draft::Install(install) => {
                    let InstallDraft {
                        porter,
                        entry_input,
                        config_result,
                    } = *install;
                    let (new_app, tasks) = runtime
                        .with(|js_ctx| {
                            let porter_module = load_porter_module(&js_ctx, &porter.script, true)?;
                            js_ctx.globals().set("__porterModule", porter_module.clone())?;

                            if !has_class(&porter_module, "Install")? {
                                return Err(anyhow!("Install class must be implemented in porter"));
                            }
                            if !has_method(&js_ctx, "Install", "plan")? {
                                return Err(anyhow!("Install.plan() must be implemented in porter"));
                            }

                            js_ctx.globals().set(
                                "__planEntryInput",
                                serde_json::to_string(&entry_input)
                                    .context("Failed to serialize install entry input")?,
                            )?;
                            js_ctx.globals().set(
                                "__planConfigResult",
                                serde_json::to_string(&config_values(config_result.as_ref()))
                                    .context("Failed to serialize install config result")?,
                            )?;
                            js_ctx.globals().set(
                                "__planConfigState",
                                serde_json::to_string(
                                    &config_result
                                        .as_ref()
                                        .map_or(JsonValue::Null, |value| value.state.clone()),
                                )
                                .context("Failed to serialize install config state")?,
                            )?;

                            let result: InstallOperation = eval_json(
                                &js_ctx,
                                "(async () => { const C = globalThis.__porterModule.Install; const i = new C(); const r = await i.plan(JSON.parse(globalThis.__planEntryInput), JSON.parse(globalThis.__planConfigResult), JSON.parse(globalThis.__planConfigState)); return JSON.stringify(r); })()",
                            )?;

                            Ok((result.new_app, result.tasks))
                        })
                        .await?;

                    Ok(Operation::Install(Box::new(InstallOperation {
                        porter,
                        new_app,
                        tasks,
                    })))
                }
                Draft::Uninstall(uninstall) => {
                    let UninstallDraft {
                        porter,
                        app_id,
                        config_result,
                    } = *uninstall;
                    let app = AppDatabase::global()
                        .await?
                        .get_app(&app_id)
                        .await?
                        .ok_or_else(|| anyhow!("no matching app found"))?;
                    let base_tasks = app.inverse_tasks;

                    let operation = runtime
                        .with(|js_ctx| {
                            let porter_module = load_porter_module(&js_ctx, &porter.script, true)?;
                            js_ctx.globals().set("__porterModule", porter_module.clone())?;

                            if !has_class(&porter_module, "Uninstall")? {
                                return Err(anyhow!("Uninstall class must be implemented in porter"));
                            }

                            let derived = read_derived(&js_ctx, "Uninstall")?;
                            let has_plan = has_method(&js_ctx, "Uninstall", "plan")?;
                            if !has_plan && !derived {
                                return Err(anyhow!(
                                    "Uninstall.plan() must be implemented when derived is false"
                                ));
                            }
                            if !has_plan && derived {
                                return Ok(Operation::Uninstall(Box::new(UninstallOperation {
                                    porter,
                                    app_id: app_id.clone(),
                                    tasks: base_tasks.clone(),
                                })));
                            }

                            js_ctx.globals().set(
                                "__planAppId",
                                serde_json::to_string(&app_id)
                                    .context("Failed to serialize uninstall app id")?,
                            )?;
                            js_ctx.globals().set(
                                "__planConfigResult",
                                serde_json::to_string(&config_values(config_result.as_ref()))
                                    .context("Failed to serialize uninstall config result")?,
                            )?;
                            js_ctx.globals().set(
                                "__planTasks",
                                serde_json::to_string(&base_tasks)
                                    .context("Failed to serialize uninstall tasks")?,
                            )?;

                            let script = if derived {
                                "(async () => { const C = globalThis.__porterModule.Uninstall; const i = new C(); const r = await i.plan(JSON.parse(globalThis.__planAppId), JSON.parse(globalThis.__planConfigResult), JSON.parse(globalThis.__planTasks)); return JSON.stringify(r); })()"
                            } else {
                                "(async () => { const C = globalThis.__porterModule.Uninstall; const i = new C(); const r = await i.plan(JSON.parse(globalThis.__planAppId), JSON.parse(globalThis.__planConfigResult)); return JSON.stringify(r); })()"
                            };

                            let result: UninstallOperation = eval_json(&js_ctx, script)?;
                            Ok(Operation::Uninstall(Box::new(UninstallOperation {
                                porter,
                                app_id: result.app_id,
                                tasks: result.tasks,
                            })))
                        })
                        .await?;

                    Ok(operation)
                }
                Draft::Repair(repair) => {
                    let RepairDraft {
                        porter,
                        app_id,
                        config_result,
                    } = *repair;
                    let app = AppDatabase::global()
                        .await?
                        .get_app(&app_id)
                        .await?
                        .ok_or_else(|| anyhow!("no matching app found"))?;
                    let base_tasks = app.forward_tasks;

                    let operation = runtime
                        .with(|js_ctx| {
                            let porter_module = load_porter_module(&js_ctx, &porter.script, true)?;
                            js_ctx.globals().set("__porterModule", porter_module.clone())?;

                            if !has_class(&porter_module, "Repair")? {
                                return Err(anyhow!("Repair class is not implemented in porter"));
                            }

                            let derived = read_derived(&js_ctx, "Repair")?;
                            let has_plan = has_method(&js_ctx, "Repair", "plan")?;
                            if !has_plan && !derived {
                                return Err(anyhow!(
                                    "Repair.plan() must be implemented when derived is false"
                                ));
                            }
                            if !has_plan && derived {
                                return Ok(Operation::Repair(Box::new(RepairOperation {
                                    porter,
                                    app_id: app_id.clone(),
                                    tasks: base_tasks.clone(),
                                })));
                            }

                            js_ctx.globals().set(
                                "__planAppId",
                                serde_json::to_string(&app_id)
                                    .context("Failed to serialize repair app id")?,
                            )?;
                            js_ctx.globals().set(
                                "__planConfigResult",
                                serde_json::to_string(&config_values(config_result.as_ref()))
                                    .context("Failed to serialize repair config result")?,
                            )?;
                            js_ctx.globals().set(
                                "__planTasks",
                                serde_json::to_string(&base_tasks)
                                    .context("Failed to serialize repair tasks")?,
                            )?;

                            let script = if derived {
                                "(async () => { const C = globalThis.__porterModule.Repair; const i = new C(); const r = await i.plan(JSON.parse(globalThis.__planAppId), JSON.parse(globalThis.__planConfigResult), JSON.parse(globalThis.__planTasks)); return JSON.stringify(r); })()"
                            } else {
                                "(async () => { const C = globalThis.__porterModule.Repair; const i = new C(); const r = await i.plan(JSON.parse(globalThis.__planAppId), JSON.parse(globalThis.__planConfigResult)); return JSON.stringify(r); })()"
                            };

                            let result: RepairOperation = eval_json(&js_ctx, script)?;
                            Ok(Operation::Repair(Box::new(RepairOperation {
                                porter,
                                app_id: result.app_id,
                                tasks: result.tasks,
                            })))
                        })
                        .await?;

                    Ok(operation)
                }
                Draft::Modify(modify) => {
                    let ModifyDraft {
                        porter,
                        app_id,
                        config_result,
                    } = *modify;
                    let operation = runtime
                        .with(|js_ctx| {
                            let porter_module = load_porter_module(&js_ctx, &porter.script, true)?;
                            js_ctx.globals().set("__porterModule", porter_module.clone())?;
                            if !has_class(&porter_module, "Modify")? {
                                return Err(anyhow!("Modify class is not implemented in porter"));
                            }
                            if !has_method(&js_ctx, "Modify", "plan")? {
                                return Err(anyhow!("Modify.plan() must be implemented in porter"));
                            }

                            js_ctx.globals().set(
                                "__planAppId",
                                serde_json::to_string(&app_id)
                                    .context("Failed to serialize modify app id")?,
                            )?;
                            js_ctx.globals().set(
                                "__planConfigResult",
                                serde_json::to_string(&config_values(config_result.as_ref()))
                                    .context("Failed to serialize modify config result")?,
                            )?;

                            let result: ModifyOperation = eval_json(
                                &js_ctx,
                                "(async () => { const C = globalThis.__porterModule.Modify; const i = new C(); const r = await i.plan(JSON.parse(globalThis.__planAppId), JSON.parse(globalThis.__planConfigResult)); return JSON.stringify(r); })()",
                            )?;
                            Ok(Operation::Modify(Box::new(ModifyOperation {
                                porter,
                                app_id: result.app_id,
                                tasks: result.tasks,
                            })))
                        })
                        .await?;

                    Ok(operation)
                }
                Draft::Update(update) => {
                    let UpdateDraft {
                        porter,
                        app_id,
                        config_result,
                    } = *update;
                    let operation = runtime
                        .with(|js_ctx| {
                            let porter_module = load_porter_module(&js_ctx, &porter.script, true)?;
                            js_ctx.globals().set("__porterModule", porter_module.clone())?;
                            if !has_class(&porter_module, "Update")? {
                                return Err(anyhow!("Update class is not implemented in porter"));
                            }
                            if !has_method(&js_ctx, "Update", "plan")? {
                                return Err(anyhow!("Update.plan() must be implemented in porter"));
                            }

                            js_ctx.globals().set(
                                "__planAppId",
                                serde_json::to_string(&app_id)
                                    .context("Failed to serialize update app id")?,
                            )?;
                            js_ctx.globals().set(
                                "__planConfigResult",
                                serde_json::to_string(&config_values(config_result.as_ref()))
                                    .context("Failed to serialize update config result")?,
                            )?;

                            let result: UpdateOperation = eval_json(
                                &js_ctx,
                                "(async () => { const C = globalThis.__porterModule.Update; const i = new C(); const r = await i.plan(JSON.parse(globalThis.__planAppId), JSON.parse(globalThis.__planConfigResult)); return JSON.stringify(r); })()",
                            )?;
                            Ok(Operation::Update(Box::new(UpdateOperation {
                                porter,
                                app_id: result.app_id,
                                tasks: result.tasks,
                            })))
                        })
                        .await?;

                    Ok(operation)
                }
            }
        }
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallDraft {
        pub(crate) porter: Porter,
        pub(crate) entry_input: Option<EntryInput>,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UninstallDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct RepairDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ModifyDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateDraft {
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) config_result: Option<ConfigResult>,
    }

    #[derive(Debug, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub enum Operation {
        Install(Box<InstallOperation>),
        Uninstall(Box<UninstallOperation>),
        Repair(Box<RepairOperation>),
        Modify(Box<ModifyOperation>),
        Update(Box<UpdateOperation>),
    }

    impl Operation {
        pub async fn execute(
            self,
            tx_total_progress: OptionalSender<TotalProgress>,
            tx_stage_progress: OptionalSender<StageProgress>,
            tx_task_progress: OptionalSender<TaskProgress>,
        ) -> Result<()> {
            let tasks: Vec<TaskList> = match self {
                Operation::Install(operation) => {
                    let InstallOperation {
                        porter,
                        new_app,
                        tasks,
                    } = *operation;

                    let app = App::from(
                        new_app,
                        porter.identifier,
                        porter.metadata.version,
                        tasks.clone(),
                        Vec::new(), // todo
                    );
                    AppDatabase::global().await?.upsert_app(&app).await?;
                    tasks
                }
                Operation::Uninstall(operation) => {
                    let UninstallOperation {
                        porter: _,
                        app_id,
                        tasks,
                    } = *operation;
                    AppDatabase::global().await?.delete_app(&app_id).await?;
                    tasks
                }
                Operation::Repair(operation) => operation.tasks,
                Operation::Modify(operation) => operation.tasks,
                Operation::Update(operation) => operation.tasks,
            };

            let transaction = PlannedTransaction::new(
                tasks,
                tx_total_progress,
                tx_stage_progress,
                tx_task_progress,
            );
            transaction.prepare().await?.execute().await?;

            Ok(())
        }
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct InstallOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) new_app: NewApp,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UninstallOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct RepairOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct ModifyOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }

    #[derive(Debug, Default, Serialize, Deserialize, Type)]
    #[serde(rename_all = "camelCase")]
    pub struct UpdateOperation {
        #[serde(skip)]
        pub(crate) porter: Porter,
        pub(crate) app_id: String,
        pub(crate) tasks: Vec<TaskList>,
    }

    fn empty_config_state() -> ConfigState {
        ConfigState {
            state: JsonValue::Null,
            config: crate::porter::Config::default(),
        }
    }

    fn config_values(config_result: Option<&ConfigResult>) -> JsonValue {
        config_result
            .as_ref()
            .map_or(JsonValue::Null, |value| value.config.clone())
    }

    fn has_class(module: &Object<'_>, class_name: &str) -> rquickjs::Result<bool> {
        module.contains_key(class_name)
    }

    fn has_method(js_ctx: &rquickjs::Ctx<'_>, class_name: &str, method_name: &str) -> Result<bool> {
        let script = format!(
            "(() => {{ const C = globalThis.__porterModule[{class_name:?}]; if (!C) return false; return typeof C.prototype[{method_name:?}] === 'function'; }})()"
        );
        js_ctx.e(js_ctx.eval::<bool, _>(script))
    }

    fn read_derived(js_ctx: &rquickjs::Ctx<'_>, class_name: &str) -> Result<bool> {
        let script = format!(
            "(() => {{ const C = globalThis.__porterModule[{class_name:?}]; if (!C) return false; const i = new C(); return i.derived === true; }})()"
        );
        js_ctx.e(js_ctx.eval::<bool, _>(script))
    }

    fn eval_json<T: serde::de::DeserializeOwned>(
        js_ctx: &rquickjs::Ctx<'_>,
        script: &str,
    ) -> Result<T> {
        let function = js_ctx
            .e(js_ctx.eval::<rquickjs::Function<'_>, _>(format!("async () => await ({script})")))?;
        let promise = js_ctx.e(function.call::<_, rquickjs::Promise<'_>>(()))?;
        while js_ctx.execute_pending_job() {}
        let json = js_ctx.e(promise.finish::<String>())?;
        serde_json::from_str(&json).context("Failed to deserialize JS result")
    }
}
