use poise::serenity_prelude as serenity;
use poise::CreateReply;

use crate::{Context, Error};

/// Get info about the bot and its machine
#[poise::command(slash_command)]
pub async fn info(ctx: Context<'_>) -> Result<(), Error> {
    let uptime = ctx.data().started.elapsed().as_secs();
    let uptime = format!("{}d {}h {}min", uptime / 86400, uptime / 3600 % 24, uptime / 60 % 60);

    let embed = serenity::CreateEmbed::new()
        .title("Bot Info")
        .field("Gateway Ping", format!("{} ms", ctx.ping().await.as_millis()), false)
        .field("Memory", memory_usage().unwrap_or("unknown".into()), false)
        .field("Uptime", uptime, false)
        .field("Operating System", std::env::consts::OS, true)
        .field("Version", env!("CARGO_PKG_VERSION"), true)
        .colour(serenity::Colour::from_rgb(0, 255, 255))
        .timestamp(serenity::Timestamp::now());
    ctx.send(CreateReply::default().embed(embed).ephemeral(true)).await?;
    Ok(())
}

fn memory_usage() -> Option<String> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    let kib: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(format!("{:.1} MiB", kib / 1024.0))
}
