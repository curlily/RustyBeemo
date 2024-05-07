use poise::CreateReply;
use songbird::input::YoutubeDl;

use crate::Error;
use crate::util::globals::{Mood, random_emote};
#[poise::command(slash_command, prefix_command)]
pub async fn play(
    ctx: crate::Context<'_>,
    #[description = "URL or song name"] search: Option<String>,
) -> Result<(), Error> {

    let url = search.unwrap();
    let author = ctx.author();
    let do_search = !url.starts_with("http");
    let guild = ctx.guild().unwrap().clone();
    let guild_id = ctx.guild_id().unwrap();
    let http_client = reqwest::Client::new();

    let manager = songbird::get(ctx.as_ref())
        .await
        .expect("Songbird Voice client placed in at initialisation.")
        .clone();

    if let Some(handler_lock) = manager.get(guild_id) {
        let mut handler = handler_lock.lock().await;

        let src = if do_search {
            YoutubeDl::new_search(http_client, url)
        } else {
            YoutubeDl::new(http_client, url)
        };
        
        handler.play_input(src.clone().into());

        let reply = CreateReply::default()
            .content(format!("Playing... :notes: {}", random_emote(Mood::Positive)))
            .ephemeral(true);
        ctx.send(reply).await?;
        
    } else {
        
        let author_voice_state = match guild.voice_states.get(&author.id) {
            Some(vs) => vs,
            None => {

                let reply = CreateReply::default()
                    .content(format!("You need to be in a voice channel! {}", random_emote(Mood::Negative)))
                    .ephemeral(true);
                ctx.send(reply).await?;

                return Ok(());
            }
        };
        
        let channel_id = &author_voice_state.channel_id.unwrap();
        
        manager.join(guild_id, *channel_id).await.expect("Panicked trying to join a voice channel :(");

        if let Some(handler_lock) = manager.get(guild_id) {
            let mut handler = handler_lock.lock().await;

            let src = if do_search {
                YoutubeDl::new_search(http_client, url)
            } else {
                YoutubeDl::new(http_client, url)
            };
            
            handler.play_input(src.clone().into());

            let reply = CreateReply::default()
                .content(format!("Playing... :notes: {}", random_emote(Mood::Positive)))
                .ephemeral(true);
            ctx.send(reply).await?;
            
        } else {

            let reply = CreateReply::default()
                .content(format!("none handler_lock {}", random_emote(Mood::Positive)))
                .ephemeral(true);
            ctx.send(reply).await?;
        }
    }

    Ok(())
}
