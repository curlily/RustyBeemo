use serenity::all::Role;
use crate::Context;
use crate::Error;
/// Select a role that every new member gets assigned automatically
#[poise::command(slash_command, prefix_command)]
pub async fn default_role(
    ctx: Context<'_>,
    #[description = "Role"] 
    role: Role,
    
) -> Result<(), Error> {
    
    Ok(())
}