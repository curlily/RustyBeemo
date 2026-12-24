use poise::serenity_prelude::ActivityData;

use crate::util::config::SavedActivity;
use crate::util::reply::reply_ephemeral;
use crate::{Context, Error};

#[derive(poise::ChoiceParameter)]
pub enum ActivityKind {
    #[name = "Watching ..."]
    Watching,
    #[name = "Playing ..."]
    Playing,
    #[name = "Listening to ..."]
    Listening,
    #[name = "Competing in ..."]
    Competing,
}

/// Changes my status
#[poise::command(slash_command, guild_only)]
pub async fn status(
    ctx: Context<'_>,
    #[description = "The type of activity"] kind: ActivityKind,
    #[description = "What the status should say"] #[max_length = 128] content: String,
) -> Result<(), Error> {
    let kind = match kind {
        ActivityKind::Watching => "watching",
        ActivityKind::Playing => "playing",
        ActivityKind::Listening => "listening",
        ActivityKind::Competing => "competing",
    };
    let activity = SavedActivity { kind: kind.into(), text: content };

    ctx.serenity_context().set_activity(to_activity(&activity));
    ctx.data().config.update(|c| c.activity = Some(activity))?;
    reply_ephemeral(ctx, "Got it :3").await
}

pub fn to_activity(saved: &SavedActivity) -> Option<ActivityData> {
    match saved.kind.as_str() {
        "watching" => Some(ActivityData::watching(&saved.text)),
        "playing" => Some(ActivityData::playing(&saved.text)),
        "listening" => Some(ActivityData::listening(&saved.text)),
        "competing" => Some(ActivityData::competing(&saved.text)),
        _ => None,
    }
}
