use crate::util::reply::reply_ephemeral;
use crate::{Context, Error};

/// Get a DM when someone joins a voice channel on this server
#[poise::command(slash_command, guild_only)]
pub async fn vc_notifications(
    ctx: Context<'_>,
    #[description = "Toggle notifications"] enabled: bool,
) -> Result<(), Error> {
    let guild_id = ctx.guild_id().ok_or("not in a guild")?.get();
    let user_id = ctx.author().id.get();

    ctx.data().config.update(|c| {
        let subscribers = &mut c.guilds.entry(guild_id).or_default().voice_subscribers;
        if enabled {
            subscribers.insert(user_id);
        } else {
            subscribers.remove(&user_id);
        }
    })?;

    let text = if enabled {
        "You'll get notified whenever someone joins a voice channel you can see on this server. Make sure you allow DMs ;)"
    } else {
        "You won't get notified anymore!"
    };
    reply_ephemeral(ctx, text).await
}
