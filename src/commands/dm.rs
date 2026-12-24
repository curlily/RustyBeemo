use poise::serenity_prelude as serenity;

use crate::util::config::DmAccess;
use crate::util::globals::is_privileged_user;
use crate::util::reply::reply_ephemeral;
use crate::{Context, Error};

/// Send a DM anonymously
#[poise::command(slash_command, ephemeral)]
pub async fn dm(
    ctx: Context<'_>,
    #[description = "Recipient"] user: serenity::User,
    #[description = "Message"] #[max_length = 2000] message: String,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;

    let Some(access) = ctx.data().config.read(|c| c.dm_access) else {
        return reply_ephemeral(ctx, "This command has not been set up yet.").await;
    };

    if !has_access(ctx, access).await {
        return reply_ephemeral(ctx, "You don't have the role you need for this command.").await;
    }

    if user.bot {
        return reply_ephemeral(ctx, "I can't send DMs to bots.").await;
    }

    match user.dm(ctx, serenity::CreateMessage::new().content(message)).await {
        Ok(_) => reply_ephemeral(ctx, "Your secret message is on tha wae! :dove:").await,
        Err(_) => reply_ephemeral(ctx, "I couldn't deliver your message. The user may have disabled DMs.").await,
    }
}

/// Asks Discord directly instead of the cache. Any error means no access.
async fn has_access(ctx: Context<'_>, access: DmAccess) -> bool {
    ctx.http()
        .get_member(access.guild_id.into(), ctx.author().id)
        .await
        .is_ok_and(|member| member.roles.contains(&serenity::RoleId::new(access.role_id)))
}

/// Choose the role on this server that is allowed to use /dm
#[poise::command(slash_command, guild_only, ephemeral)]
pub async fn dm_setup(
    ctx: Context<'_>,
    #[description = "Members of this server with this role can use /dm"] role: serenity::Role,
) -> Result<(), Error> {
    if !is_privileged_user(ctx.author().id) {
        return reply_ephemeral(ctx, "You're not allowed to do that!").await;
    }

    let guild_id = ctx.guild_id().ok_or("not in a guild")?;
    if role.id.get() == guild_id.get() {
        return reply_ephemeral(ctx, "Please choose a real role instead of @everyone.").await;
    }

    ctx.data().config.update(|c| {
        c.dm_access = Some(DmAccess { guild_id: guild_id.get(), role_id: role.id.get() })
    })?;
    reply_ephemeral(ctx, format!("Only members of this server with the role **{}** can use /dm now.", role.name)).await
}
