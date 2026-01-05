use std::sync::LazyLock;

use tokio::sync::broadcast;
use uuid::Uuid;

use crate::prelude::*;

type CliChannel = (
    broadcast::Sender<Vec<String>>,
    broadcast::Receiver<Vec<String>>,
);

pub static CHANNEL: LazyLock<CliChannel> = LazyLock::new(|| broadcast::channel(1));

pub async fn cli(tx: &OptionalSender<(String, Vec<String>)>) -> Result<()> {
    let init_args: Vec<String> = std::env::args().collect();
    let args: Vec<String> = init_args
        .into_iter()
        .filter(|arg| arg != "--silent")
        .collect();
    if args.len() == 3 || args.len() == 4 {
        match_cases(tx, &args).await?;
    }

    let mut receiver = CHANNEL.1.resubscribe();
    loop {
        if let Ok(new_args) = receiver.recv().await
            && (new_args.len() == 3 || new_args.len() == 4)
        {
            match_cases(tx, &new_args).await?;
        }
    }
}

async fn match_cases(tx: &OptionalSender<(String, Vec<String>)>, args: &[String]) -> Result<()> {
    match args[1].as_str() {
        "preview" => {
            let value = args[2].clone();
            let uuid = Uuid::new_v4().to_string();
            tx.send(("preview".to_owned(), vec![value, uuid]))
                .await
                .map_err(|e| anyhow!("Failed to send CLI message: {e}"))?;
        }
        "uninstall_app" => {
            let id = args[2].clone();
            tx.send(("uninstall_app".to_owned(), vec![id]))
                .await
                .map_err(|e| anyhow!("Failed to send CLI message: {e}"))?;
        }
        _ => {}
    }
    Ok(())
}
