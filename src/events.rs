use std::sync::atomic::Ordering;

use poise::serenity_prelude as serenity;
use serenity::{ChannelId, FullEvent, GuildChannel, GuildId, Mentionable, UserId};

use crate::commands::poll;
use crate::util::globals::DM_FORWARD_RECIPIENT;
use crate::{Data, Error};

pub async fn handle(framework: poise::FrameworkContext<'_, Data, Error>, event: &FullEvent) -> Result<(), Error> {
    let ctx = framework.serenity_context;
    let data = framework.user_data;
    let active = data.config.read(|c| c.events_enabled);

    let result = match event {
        FullEvent::InteractionCreate { interaction: serenity::Interaction::Component(component) } => {
            poll::handle_button(ctx, data, component).await
        }
        FullEvent::Message { new_message } if new_message.guild_id.is_none() => forward_dm(ctx, data, new_message).await,
        FullEvent::CacheReady { guilds } => {
            println!("[INFO] Connected to {} servers: {:?}", guilds.len(), guilds);
            if active {
                delete_abandoned_channels(ctx, data).await
            } else {
                Ok(())
            }
        }
        FullEvent::GuildMemberAddition { new_member } if active => add_join_role(ctx, data, new_member).await,
        FullEvent::VoiceStateUpdate { old, new } if active => voice_update(ctx, data, old.as_ref(), new).await,
        _ => Ok(()),
    };

    if let Err(e) = result {
        eprintln!("[ERROR] Event {}: {e}", event.snake_case_name());
    }
    Ok(())
}

/// Forwards DMs that users send to the bot
async fn forward_dm(ctx: &serenity::Context, data: &Data, message: &serenity::Message) -> Result<(), Error> {
    if message.author.bot || data.sleeping.load(Ordering::Relaxed) {
        return Ok(());
    }

    let mut text = message.content.clone();
    for attachment in &message.attachments {
        text.push_str(&format!("\n{}", attachment.url));
    }
    let author = serenity::CreateEmbedAuthor::new(&message.author.name).icon_url(message.author.face());
    let embed = serenity::CreateEmbed::new()
        .author(author)
        .title("Message redirect")
        .description(text.chars().take(4096).collect::<String>())
        .colour(serenity::Colour::from_rgb(255, 175, 175));
    DM_FORWARD_RECIPIENT.dm(ctx, serenity::CreateMessage::new().embed(embed)).await?;
    Ok(())
}

async fn add_join_role(ctx: &serenity::Context, data: &Data, member: &serenity::Member) -> Result<(), Error> {
    let role = data.config.read(|c| c.guilds.get(&member.guild_id.get()).and_then(|g| g.on_join_role));
    if let Some(role) = role {
        member.add_role(ctx, serenity::RoleId::new(role)).await?;
    }
    Ok(())
}

async fn voice_update(
    ctx: &serenity::Context,
    data: &Data,
    old: Option<&serenity::VoiceState>,
    new: &serenity::VoiceState,
) -> Result<(), Error> {
    let Some(guild_id) = new.guild_id else { return Ok(()) };
    let left = old.and_then(|s| s.channel_id);
    let joined = new.channel_id;
    // Muting, streaming and so on also trigger this event
    if left == joined {
        return Ok(());
    }

    if let Some(left) = left {
        if let Err(e) = delete_if_abandoned(ctx, data, guild_id, left).await {
            eprintln!("[ERROR] Could not delete temporary channel {left}: {e}");
        }
    }

    let Some(joined) = joined else { return Ok(()) };
    let entrance = data.config.read(|c| c.guilds.get(&guild_id.get()).and_then(|g| g.join_to_create_channel));
    let created = if entrance == Some(joined.get()) {
        create_temporary_channel(ctx, data, guild_id, joined, new.user_id).await?
    } else {
        None
    };

    // Only when someone enters voice, not for every move between channels
    if left.is_none() && !data.sleeping.load(Ordering::Relaxed) {
        let channel = created.or_else(|| {
            let guild = ctx.cache.guild(guild_id)?;
            guild.channels.get(&joined).cloned()
        });
        if let Some(channel) = channel {
            notify_subscribers(ctx, data, guild_id, &channel, new.user_id).await;
        }
    }
    Ok(())
}

fn is_empty(ctx: &serenity::Context, guild_id: GuildId, channel: ChannelId) -> bool {
    ctx.cache
        .guild(guild_id)
        .is_some_and(|g| !g.voice_states.values().any(|s| s.channel_id == Some(channel)))
}

async fn delete_if_abandoned(
    ctx: &serenity::Context,
    data: &Data,
    guild_id: GuildId,
    channel: ChannelId,
) -> Result<(), Error> {
    let is_temporary = data.config.read(|c| {
        c.guilds.get(&guild_id.get()).is_some_and(|g| g.temporary_channels.contains_key(&channel.get()))
    });
    if is_temporary && is_empty(ctx, guild_id, channel) {
        remove_temporary_channel(ctx, data, guild_id, channel).await?;
    }
    Ok(())
}

async fn remove_temporary_channel(
    ctx: &serenity::Context,
    data: &Data,
    guild_id: GuildId,
    channel: ChannelId,
) -> Result<(), Error> {
    match channel.delete(ctx).await {
        Ok(_) => {}
        // Already deleted by someone else
        Err(serenity::Error::Http(e)) if e.status_code() == Some(serenity::StatusCode::NOT_FOUND) => {}
        Err(e) => return Err(e.into()),
    }
    data.config.update(|c| {
        c.guilds.entry(guild_id.get()).or_default().temporary_channels.remove(&channel.get());
    })
}

/// Cleans up channels that became empty while the bot was offline
async fn delete_abandoned_channels(ctx: &serenity::Context, data: &Data) -> Result<(), Error> {
    let channels: Vec<(u64, u64)> = data.config.read(|c| {
        c.guilds.iter().flat_map(|(guild, g)| g.temporary_channels.keys().map(|channel| (*guild, *channel))).collect()
    });
    for (guild, channel) in channels {
        delete_if_abandoned(ctx, data, guild.into(), channel.into()).await?;
    }
    Ok(())
}

/// Moves the user to their own temporary channel. Returns the channel if it was newly created.
async fn create_temporary_channel(
    ctx: &serenity::Context,
    data: &Data,
    guild_id: GuildId,
    entrance: ChannelId,
    user_id: UserId,
) -> Result<Option<GuildChannel>, Error> {
    let existing = data.config.read(|c| {
        let channels = &c.guilds.get(&guild_id.get())?.temporary_channels;
        channels.iter().find(|(_, owner)| **owner == user_id.get()).map(|(channel, _)| ChannelId::new(*channel))
    });
    if let Some(existing) = existing {
        let still_exists = ctx.cache.guild(guild_id).is_some_and(|g| g.channels.contains_key(&existing));
        if still_exists {
            // Other people may still be in there, so never delete it here
            guild_id.move_member(ctx, user_id, existing).await?;
            return Ok(None);
        }
        data.config.update(|c| {
            c.guilds.entry(guild_id.get()).or_default().temporary_channels.remove(&existing.get());
        })?;
    }

    let member = guild_id.member(ctx, user_id).await?;
    let (category, mut permissions) = {
        let guild = ctx.cache.guild(guild_id).ok_or("guild not cached")?;
        let entrance = guild.channels.get(&entrance).ok_or("join-to-create channel not cached")?;
        let category = entrance.parent_id.and_then(|id| guild.channels.get(&id));
        // Without the overwrites of the category, a channel in a private category would be public
        (category.map(|c| c.id), category.unwrap_or(entrance).permission_overwrites.clone())
    };

    let kind = serenity::PermissionOverwriteType::Member(user_id);
    match permissions.iter_mut().find(|p| p.kind == kind) {
        Some(own) => {
            own.allow |= serenity::Permissions::MANAGE_CHANNELS;
            own.deny -= serenity::Permissions::MANAGE_CHANNELS;
        }
        None => permissions.push(serenity::PermissionOverwrite {
            allow: serenity::Permissions::MANAGE_CHANNELS,
            deny: serenity::Permissions::empty(),
            kind,
        }),
    }

    let name: String = format!("{}'s Channel", member.display_name()).chars().take(100).collect();
    let mut builder = serenity::CreateChannel::new(name).kind(serenity::ChannelType::Voice).permissions(permissions);
    if let Some(category) = category {
        builder = builder.category(category);
    }
    let channel = guild_id.create_channel(ctx, builder).await?;

    let saved = data.config.update(|c| {
        let guild = c.guilds.entry(guild_id.get()).or_default();
        guild.temporary_channels.insert(channel.id.get(), user_id.get());
    });
    if let Err(e) = saved {
        channel.id.delete(ctx).await?;
        return Err(e);
    }

    // Fails if the user has already left again
    if let Err(e) = guild_id.move_member(ctx, user_id, channel.id).await {
        remove_temporary_channel(ctx, data, guild_id, channel.id).await?;
        return Err(e.into());
    }
    Ok(Some(channel))
}

async fn notify_subscribers(
    ctx: &serenity::Context,
    data: &Data,
    guild_id: GuildId,
    channel: &GuildChannel,
    joined: UserId,
) {
    let subscribers: Vec<UserId> = data.config.read(|c| {
        c.guilds
            .get(&guild_id.get())
            .map(|g| g.voice_subscribers.iter().map(|id| UserId::new(*id)).collect())
            .unwrap_or_default()
    });

    for subscriber in subscribers {
        if subscriber == joined {
            continue;
        }
        // Fails for users who left the server. They must not learn anything about it.
        let Ok(member) = guild_id.member(ctx, subscriber).await else { continue };

        let wanted = ctx.cache.guild(guild_id).is_some_and(|guild| {
            let is_afk = guild.afk_metadata.as_ref().is_some_and(|a| a.afk_channel_id == channel.id);
            let is_there = guild.voice_states.get(&subscriber).is_some_and(|s| s.channel_id == Some(channel.id));
            !is_afk && !is_there && guild.user_permissions_in(channel, &member).view_channel()
        });
        if !wanted {
            continue;
        }

        let text = format!("{} joined {}! :D", joined.mention(), channel.id.mention());
        if let Err(e) = subscriber.dm(ctx, serenity::CreateMessage::new().content(text)).await {
            eprintln!("[ERROR] Could not notify {subscriber}: {e}");
        }
    }
}
