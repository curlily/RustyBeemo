use rand::RngExt;
use serenity::all::UserId;

static POSITIVE_EMOTES: [&str; 7] = [":)", ";)", ":D", ":3", ":>", ":P", "(^-^)"];
static NEGATIVE_EMOTES: [&str; 6] = [":(", ";(", ":<", "D:", "T-T", "( ' ^ ' )"];
static NEUTRAL_EMOTES: [&str; 2] = ["(>-<)", "( ' - ' )"];
pub enum Mood {
    Positive,
    #[allow(dead_code)]
    Neutral,
    Negative
}

static PRIVILEGED_USERS: [u64; 2] = [309307881205923840, 197424794063470592];
//                                   ^Annika             ^Daniel
/// Receives the DMs that users send to the bot (Annika)
pub const DM_FORWARD_RECIPIENT: UserId = UserId::new(309307881205923840);

pub fn is_privileged_user(user_id: UserId) -> bool {
    PRIVILEGED_USERS.contains(&u64::from(user_id))
}

pub fn random_emote(mood: Mood) -> &'static str {
    match mood  {
        Mood::Positive => POSITIVE_EMOTES[rand::rng().random_range(0..POSITIVE_EMOTES.len())],
        Mood::Neutral => NEUTRAL_EMOTES[rand::rng().random_range(0..NEUTRAL_EMOTES.len())],
        Mood::Negative => NEGATIVE_EMOTES[rand::rng().random_range(0..NEGATIVE_EMOTES.len())]
    }
}