use std::process;
use poise::CreateReply;
use crate::Context;
use crate::Error;
use crate::util::globals::{is_privileged_user, Mood, random_emote};

/// Restarts the bot
#[poise::command(slash_command, prefix_command)]
pub async fn reboot(
    ctx: Context<'_>
) -> Result<(), Error> {

    if !is_privileged_user(ctx.author().id) {

        let reply = CreateReply::default()
            .content(format!("You're not allowed to do that! {}", random_emote(Mood::Negative)))
            .ephemeral(true);
        ctx.send(reply).await?;

    } else {

        println!("[INFO] Reboot requested by {}", ctx.author().name);

        let reply = CreateReply::default()
            .content(format!(":arrows_counterclockwise: Rebooting... {}", random_emote(Mood::Positive)))
            .ephemeral(true);
        ctx.send(reply).await?;

        println!("[INFO] Exiting the process...");
        // Non-zero exit code, systemd starts the bot again
        process::exit(1);
    }

    Ok(())
}