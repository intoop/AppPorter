use std::sync::LazyLock;

use tokio::sync::broadcast;
use uuid::Uuid;

use crate::prelude::*;

type CliChannel = (
    broadcast::Sender<Vec<String>>,
    broadcast::Receiver<Vec<String>>,
);

pub(crate) static CHANNEL: LazyLock<CliChannel> = LazyLock::new(|| broadcast::channel(1));

#[command(async)]
#[specta]
pub(crate) async fn cli(app: AppHandle) -> Result<()> {
    let init_args: Vec<String> = std::env::args().collect();
    let args: Vec<String> = init_args
        .into_iter()
        .filter(|arg| arg != "--silent")
        .collect();
    if args.len() == 3 || args.len() == 4 {
        match_cases(&app, &args)?;
    }

    let mut receiver = CHANNEL.1.resubscribe();
    loop {
        if let Ok(new_args) = receiver.recv().await
            && (new_args.len() == 3 || new_args.len() == 4)
        {
            match_cases(&app, &new_args)?;
        }
    }
}

fn match_cases(app: &AppHandle, args: &[String]) -> Result<()> {
    match args[1].as_str() {
        "preview" => {
            let value = &args[2];
            app.emit("preview", (value, Uuid::new_v4().to_string()))?;
        }
        "uninstall_app" => {
            let id = &args[2];
            app.emit("uninstall_app", id)?;
        }
        _ => {}
    }
    Ok(())
}
