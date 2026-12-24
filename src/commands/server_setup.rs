use poise::serenity_prelude as serenity;

use crate::util::reply::reply_ephemeral;
use crate::{Context, Error};

/// Set up join-to-create and the role for new members. Without options, shows the current settings
#[poise::command(slash_command, guild_only, required_permissions = "ADMINISTRATOR", default_member_permissions = "ADMINISTRATOR")]
pub async fn server_setup(
    ctx: Context<'_>,
    #[description = "Voice channel that creates a temporary channel for everyone who joins it"]
    #[channel_types("Voice")]
    join_to_create: Option<serenity::GuildChannel>,
    #[description = "Role that every new member gets"] on_join_role: Option<serenity::Role>,
    #[description = "Turn join-to-create off"] disable_join_to_create: Option<bool>,
    #[description = "Turn the role for new members off"] disable_on_join_role: Option<bool>,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;
    let guild_id = ctx.guild_id().ok_or("not in a guild")?;

    if let Some(role) = &on_join_role {
        if let Some(problem) = role_problem(ctx, guild_id, role).await? {
            return reply_ephemeral(ctx, problem).await;
        }
    }

    let (settings, active) = ctx.data().config.update(|c| {
        let guild = c.guilds.entry(guild_id.get()).or_default();
        if disable_join_to_create == Some(true) {
            guild.join_to_create_channel = None;
        } else if let Some(channel) = &join_to_create {
            guild.join_to_create_channel = Some(channel.id.get());
        }
        if disable_on_join_role == Some(true) {
            guild.on_join_role = None;
        } else if let Some(role) = &on_join_role {
            guild.on_join_role = Some(role.id.get());
        }
        (guild.clone(), c.events_enabled)
    })?;

    let channel = settings.join_to_create_channel.map_or("off".into(), |id| format!("<#{id}>"));
    let role = settings.on_join_role.map_or("off".into(), |id| format!("<@&{id}>"));
    let mut text = format!("Join-to-create: {channel}\nRole for new members: {role}");
    if !active {
        text.push_str("\n\nThese features are saved, but not switched on for this bot yet.");
    }
    reply_ephemeral(ctx, text).await
}

/// Explains why the bot could not assign this role
async fn role_problem(
    ctx: Context<'_>,
    guild_id: serenity::GuildId,
    role: &serenity::Role,
) -> Result<Option<&'static str>, Error> {
    if role.id.get() == guild_id.get() || role.managed {
        return Ok(Some("This role can't be assigned to members."));
    }

    let bot_id = ctx.cache().current_user().id;
    let bot = guild_id.member(ctx, bot_id).await?;
    let guild = ctx.guild().ok_or("guild not cached")?;

    if !guild.member_permissions(&bot).manage_roles() {
        return Ok(Some("I need the permission *Manage Roles* for that."));
    }
    let highest = guild.member_highest_role(&bot).map_or(0, |r| r.position);
    if role.position >= highest {
        return Ok(Some("This role is not below my own highest role. Move my role above it in the server settings."));
    }
    Ok(None)
}
