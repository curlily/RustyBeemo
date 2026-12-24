use poise::serenity_prelude as serenity;

use crate::util::reply::reply_ephemeral;
use crate::{Context, Error};

/// Discord only deletes messages in bulk if they are younger than two weeks. One hour of margin.
const BULK_MAX_AGE_SECONDS: i64 = 14 * 24 * 60 * 60 - 60 * 60;

/// Delete previous messages
#[poise::command(
    slash_command,
    guild_only,
    required_permissions = "ADMINISTRATOR",
    default_member_permissions = "ADMINISTRATOR",
    required_bot_permissions = "MANAGE_MESSAGES | READ_MESSAGE_HISTORY"
)]
pub async fn clear(
    ctx: Context<'_>,
    #[description = "How many messages to clear?"]
    #[min = 1]
    #[max = 100]
    amount: u8,
) -> Result<(), Error> {
    ctx.defer_ephemeral().await?;

    let channel = ctx.channel_id();
    let messages = channel.messages(ctx, serenity::GetMessages::new().limit(amount)).await?;
    let oldest_bulk = serenity::Timestamp::now().unix_timestamp() - BULK_MAX_AGE_SECONDS;
    let (recent, old): (Vec<_>, Vec<_>) =
        messages.iter().map(|m| m.id).partition(|id| id.created_at().unix_timestamp() > oldest_bulk);

    if !recent.is_empty() {
        channel.delete_messages(ctx, &recent).await?;
    }
    for id in &old {
        channel.delete_message(ctx, *id).await?;
    }

    let count = messages.len();
    let noun = if count == 1 { "message" } else { "messages" };
    reply_ephemeral(ctx, format!("Cleared {count} {noun}! ^^")).await
}
