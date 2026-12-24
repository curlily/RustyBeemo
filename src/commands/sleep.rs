use std::sync::atomic::Ordering;

use crate::util::globals::is_privileged_user;
use crate::util::reply::reply_ephemeral;
use crate::{Context, Error};

/// Disable or enable all commands
#[poise::command(slash_command)]
pub async fn sleep(ctx: Context<'_>) -> Result<(), Error> {
    if !is_privileged_user(ctx.author().id) {
        return reply_ephemeral(ctx, "You're not allowed to do that!").await;
    }

    let was_sleeping = ctx.data().sleeping.fetch_xor(true, Ordering::Relaxed);
    reply_ephemeral(ctx, if was_sleeping { "Woken up! :D" } else { "*Yawn* falling asleep..." }).await
}

/// Runs before every command. Commands for maintenance also work while the bot is asleep.
pub async fn is_awake(ctx: Context<'_>) -> Result<bool, Error> {
    let always_available = ["sleep", "reboot", "self_update"].contains(&ctx.command().name.as_ref());
    if always_available || !ctx.data().sleeping.load(Ordering::Relaxed) {
        return Ok(true);
    }
    reply_ephemeral(ctx, "I'm asleep right now... zzz").await?;
    Ok(false)
}
