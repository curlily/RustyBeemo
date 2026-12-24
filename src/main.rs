mod events;

mod util {
    pub mod config;
    pub mod globals;
    pub mod reply;
}

mod commands {
    pub mod age;
    pub mod clear;
    pub mod dm;
    pub mod info;
    pub mod move_here;
    pub mod ping;
    pub mod poll;
    pub mod reboot;
    pub mod register;
    pub mod say;
    pub mod self_update;
    pub mod server_setup;
    pub mod sleep;
    pub mod status;
    pub mod steal_profile_pic;
    pub mod vc_notifications;
    pub mod wake;
    pub mod warn;
}

use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use std::time::Instant;

use dotenv::dotenv;
use poise::serenity_prelude as serenity;

use util::config::ConfigStore;

/// User data, which is stored and accessible in all command invocations
pub struct Data {
    config: ConfigStore,
    sleeping: AtomicBool,
    wake_cooldowns: Mutex<HashMap<serenity::UserId, Instant>>,
    started: Instant,
}
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[tokio::main]
async fn main() {

    dotenv().unwrap_or_else(|e| panic!("Failed to load .env file: {}", e));
    let token = std::env::var("DISCORD_TOKEN").expect("missing DISCORD_TOKEN");
    let config = ConfigStore::load().unwrap_or_else(|e| panic!("Failed to load config.json: {}", e));
    let intents = serenity::GatewayIntents::all();

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![
                commands::register::register(),
                commands::age::age(),
                commands::say::say(),
                commands::move_here::move_here(),
                commands::steal_profile_pic::steal_profile_pic(),
                commands::ping::ping(),
                commands::warn::warn(),
                commands::self_update::self_update(),
                commands::reboot::reboot(),
                commands::clear::clear(),
                commands::dm::dm(),
                commands::dm::dm_setup(),
                commands::info::info(),
                commands::poll::create_poll(),
                commands::poll::end_poll(),
                commands::poll::active_polls(),
                commands::server_setup::server_setup(),
                commands::sleep::sleep(),
                commands::status::status(),
                commands::vc_notifications::vc_notifications(),
                commands::wake::wake(),
            ],
            command_check: Some(|ctx| Box::pin(commands::sleep::is_awake(ctx))),
            event_handler: |framework, event| Box::pin(events::handle(framework, event)),
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                if let Some(activity) = config.read(|c| c.activity.clone()) {
                    ctx.set_activity(commands::status::to_activity(&activity));
                }
                Ok(Data {
                    config,
                    sleeping: AtomicBool::new(false),
                    wake_cooldowns: Mutex::new(HashMap::new()),
                    started: Instant::now(),
                })
            })
        })
        .build();

    let client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await;
    client.unwrap().start().await.unwrap();
}
