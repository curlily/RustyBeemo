use std::collections::BTreeSet;

use poise::serenity_prelude as serenity;
use poise::CreateReply;

use crate::util::config::{Poll, PollChoice};
use crate::util::globals::is_privileged_user;
use crate::util::reply::reply_ephemeral;
use crate::{Context, Data, Error};

const MAX_CHOICES: usize = 25;
const MAX_CHOICE_LENGTH: usize = 80;

/// Sends a poll message
#[poise::command(slash_command, guild_only)]
pub async fn create_poll(
    ctx: Context<'_>,
    #[description = "The question or topic the poll is about"] #[max_length = 200] title: String,
    #[description = "Choices (separate by comma)"] options: String,
) -> Result<(), Error> {
    let mut names: Vec<String> = Vec::new();
    for name in options.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        if !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
    }
    if names.is_empty() || names.len() > MAX_CHOICES {
        return reply_ephemeral(ctx, format!("A poll needs 1 to {MAX_CHOICES} choices.")).await;
    }
    if names.iter().any(|n| n.chars().count() > MAX_CHOICE_LENGTH) {
        return reply_ephemeral(ctx, format!("A choice can have at most {MAX_CHOICE_LENGTH} characters.")).await;
    }

    let guild_id = ctx.guild_id().ok_or("not in a guild")?.get();
    let id = ctx.id();
    let poll = Poll {
        id,
        guild_id,
        author_id: ctx.author().id.get(),
        title: title.clone(),
        choices: names.iter().map(|n| PollChoice { name: n.clone(), voters: BTreeSet::new() }).collect(),
    };

    let created = ctx.data().config.update(|c| {
        let exists = c.polls.iter().any(|p| p.guild_id == guild_id && p.title == title);
        if !exists {
            c.polls.push(poll);
        }
        !exists
    })?;
    if !created {
        return reply_ephemeral(ctx, "A poll with this title already exists. End it before you create another one with that name.").await;
    }

    let buttons: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            serenity::CreateButton::new(format!("poll:{id}:{i}"))
                .label(name)
                .style(serenity::ButtonStyle::Secondary)
        })
        .collect();
    let rows = buttons.chunks(5).map(|row| serenity::CreateActionRow::Buttons(row.to_vec())).collect();

    let reply = CreateReply::default()
        .content(title)
        .components(rows)
        .allowed_mentions(serenity::CreateAllowedMentions::new());
    if let Err(e) = ctx.send(reply).await {
        ctx.data().config.update(|c| c.polls.retain(|p| p.id != id))?;
        return Err(e.into());
    }
    Ok(())
}

/// Ends a poll and shows the results
#[poise::command(slash_command, guild_only)]
pub async fn end_poll(
    ctx: Context<'_>,
    #[description = "The question or topic of the poll you wanna end"] title: String,
) -> Result<(), Error> {
    let guild_id = ctx.guild_id().ok_or("not in a guild")?.get();
    let is_poll = |p: &Poll| p.guild_id == guild_id && p.title == title;

    let Some(author_id) = ctx.data().config.read(|c| c.polls.iter().find(|p| is_poll(p)).map(|p| p.author_id)) else {
        return reply_ephemeral(ctx, "No such poll found").await;
    };

    let is_moderator = ctx
        .author_member()
        .await
        .and_then(|m| m.permissions)
        .is_some_and(|p| p.manage_messages() || p.administrator());
    if author_id != ctx.author().id.get() && !is_moderator && !is_privileged_user(ctx.author().id) {
        return reply_ephemeral(ctx, "Only the creator of the poll or a moderator can end it.").await;
    }

    let poll = ctx.data().config.update(|c| {
        let index = c.polls.iter().position(is_poll)?;
        Some(c.polls.remove(index))
    })?;
    let Some(poll) = poll else {
        return reply_ephemeral(ctx, "No such poll found").await;
    };

    let fields = poll.choices.iter().map(|c| (c.name.clone(), c.voters.len().to_string(), false));
    let embed = serenity::CreateEmbed::new()
        .title(format!("Results of {}", poll.title))
        .fields(fields)
        .colour(serenity::Colour::from_rgb(0, 255, 255))
        .timestamp(serenity::Timestamp::now());
    ctx.send(CreateReply::default().embed(embed)).await?;
    Ok(())
}

/// Check the currently active polls
#[poise::command(slash_command, guild_only)]
pub async fn active_polls(ctx: Context<'_>) -> Result<(), Error> {
    let guild_id = ctx.guild_id().ok_or("not in a guild")?.get();
    let titles: Vec<String> = ctx.data().config.read(|c| {
        c.polls.iter().filter(|p| p.guild_id == guild_id).map(|p| format!("- {}", p.title)).collect()
    });

    if titles.is_empty() {
        return reply_ephemeral(ctx, "No polls active!").await;
    }
    let text = format!("**Active polls: {}**\n{}", titles.len(), titles.join("\n"));
    reply_ephemeral(ctx, text.chars().take(2000).collect::<String>()).await
}

/// Counts or removes the vote of the user who clicked
pub async fn handle_button(
    ctx: &serenity::Context,
    data: &Data,
    interaction: &serenity::ComponentInteraction,
) -> Result<(), Error> {
    let Some((id, choice)) = parse_button_id(&interaction.data.custom_id) else {
        return Ok(());
    };
    let user_id = interaction.user.id.get();

    let counted = data.config.update(|c| {
        let poll = c.polls.iter_mut().find(|p| p.id == id)?;
        let voters = &mut poll.choices.get_mut(choice)?.voters;
        let added = voters.insert(user_id);
        if !added {
            voters.remove(&user_id);
        }
        Some(added)
    })?;

    let text = match counted {
        Some(true) => "Counted your vote!",
        Some(false) => "Removed your vote!",
        None => "This poll has already ended... :(",
    };
    let message = serenity::CreateInteractionResponseMessage::new().content(text).ephemeral(true);
    interaction.create_response(ctx, serenity::CreateInteractionResponse::Message(message)).await?;
    Ok(())
}

fn parse_button_id(custom_id: &str) -> Option<(u64, usize)> {
    let (id, choice) = custom_id.strip_prefix("poll:")?.split_once(':')?;
    Some((id.parse().ok()?, choice.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::parse_button_id;

    #[test]
    fn button_ids() {
        assert_eq!(parse_button_id("poll:123:4"), Some((123, 4)));
        assert_eq!(parse_button_id("poll:123"), None);
        assert_eq!(parse_button_id("poll:x:1"), None);
        assert_eq!(parse_button_id("other:123:4"), None);
    }
}
