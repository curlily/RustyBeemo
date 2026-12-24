use std::time::{Duration, Instant};

use poise::serenity_prelude as serenity;

use crate::util::reply::reply_ephemeral;
use crate::{Context, Error};

/// Wakes deafened people by moving them to the AFK channel and back
#[poise::command(
    slash_command,
    guild_only,
    required_permissions = "MOVE_MEMBERS",
    default_member_permissions = "MOVE_MEMBERS",
    required_bot_permissions = "MOVE_MEMBERS"
)]
pub async fn wake(
    ctx: Context<'_>,
    #[description = "Who to wake up"] user: serenity::User,
    #[description = "How often to move"]
    #[min = 1]
    #[max = 10]
    amount: Option<u32>,
) -> Result<(), Error> {
    let amount = amount.unwrap_or(1);
    let guild_id = ctx.guild_id().ok_or("not in a guild")?;
    let afk_channel = ctx.guild().and_then(|g| g.afk_metadata.as_ref().map(|a| a.afk_channel_id));

    let Some(afk_channel) = afk_channel else {
        return reply_ephemeral(ctx, "This server has no AFK channel.").await;
    };
    let Some((channel, deafened)) = voice_state(ctx, user.id) else {
        return reply_ephemeral(ctx, format!("{} is not in a voice channel!", user.name)).await;
    };
    if !deafened {
        return reply_ephemeral(ctx, format!("{} doesn't seem to be deafened", user.name)).await;
    }
    if channel == afk_channel {
        return reply_ephemeral(ctx, format!("{} is already in the AFK channel.", user.name)).await;
    }

    let remaining = {
        let mut cooldowns = ctx.data().wake_cooldowns.lock().unwrap();
        let now = Instant::now();
        cooldowns.retain(|_, until| *until > now);
        let remaining = cooldowns.get(&user.id).map(|until| until.duration_since(now).as_secs() + 1);
        if remaining.is_none() {
            cooldowns.insert(user.id, now + Duration::from_secs(u64::from(amount) * 10));
        }
        remaining
    };
    if let Some(seconds) = remaining {
        return reply_ephemeral(ctx, format!("{} is on waky-cooldown for {seconds} seconds >:(", user.name)).await;
    }

    ctx.defer().await?;
    let mut moves = 0;
    for _ in 0..amount {
        // Stop as soon as the user undeafens, leaves or changes the channel
        if voice_state(ctx, user.id) != Some((channel, true)) {
            break;
        }
        guild_id.move_member(ctx, user.id, afk_channel).await?;
        tokio::time::sleep(Duration::from_secs(1)).await;
        guild_id.move_member(ctx, user.id, channel).await?;
        moves += 1;
        tokio::time::sleep(Duration::from_secs(1)).await;
    }

    let times = if moves == 1 { "time" } else { "times" };
    ctx.say(format!("Tried to wake up {} {moves} {times} ...", user.name)).await?;
    Ok(())
}

/// Current voice channel and whether the user is deafened
fn voice_state(ctx: Context<'_>, user: serenity::UserId) -> Option<(serenity::ChannelId, bool)> {
    let guild = ctx.guild()?;
    let state = guild.voice_states.get(&user)?;
    Some((state.channel_id?, state.self_deaf || state.deaf))
}
