use poise::serenity_prelude::{ApplicationCommandOptionType, Command};

#[command(
name = "main_command", // Replace with your main command name
description = "Description of your main command",
subcommands = ["subcommand_name", "other_subcommand"] // Replace with your subcommand names
)]
pub async fn main_command(ctx: Context<'_>) -> Result<(), FrameworkError> {
    // Handle the main command logic here (optional)
    // ...

    // Access subcommands using ctx.subcommand()
    match ctx.subcommand() {
        "subcommand_name" => subcommand(ctx).await,
        "other_subcommand" => other_subcommand(ctx).await,
        _ => Err(FrameworkError::SubcommandNotFound),
    }
}