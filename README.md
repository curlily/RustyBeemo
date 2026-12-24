# RustyBeemo

A small Discord bot written in Rust, built with [poise](https://github.com/serenity-rs/poise) and [serenity](https://github.com/serenity-rs/serenity).

## Commands

| Command | Description |
|---|---|
| `/active_polls` | Lists the running polls |
| `/age [user]` | Shows when an account was created |
| `/clear <amount>` | Deletes up to 100 messages (administrators only) |
| `/create_poll <title> <options>` | Creates a poll with buttons, options are separated by commas |
| `/dm <user> <message>` | Sends an anonymous DM (only with the role chosen in `/dm_setup`) |
| `/dm_setup <role>` | Chooses the server and role for `/dm` (owners only) |
| `/end_poll <title>` | Ends a poll and shows the results (creator or moderators) |
| `/info` | Shows ping, memory usage and uptime |
| `/move_here <voice_channel>` | Moves everyone from your current voice channel to another one |
| `/ping` | Shows the bot's latency |
| `/say <message>` | Makes the bot say something |
| `/server_setup [...]` | Sets up join-to-create and the role for new members (administrators only) |
| `/sleep` | Turns all other commands off or on (owners only) |
| `/status <kind> <content>` | Changes the bot's status |
| `/steal_profile_pic [user]` | Posts a user's profile picture |
| `/vc_notifications <enabled>` | Sends you a DM when someone joins a voice channel |
| `/wake <user> [amount]` | Wakes deafened users by moving them (needs *Move Members*) |
| `/warn <user> <reason>` | Posts a warning that mentions a user |
| `/register` | Manages the registration of the slash commands (owners only) |
| `/self_update` | Pulls the latest version, builds it and exits (owners only) |
| `/reboot` | Restarts the bot (owners only) |

Owners are the user IDs listed in `PRIVILEGED_USERS` in `src/util/globals.rs`. Commands without a note in the table have no permission check of their own. Restrict them in Discord under *Server Settings > Integrations* if needed.

## Setup

You need a current stable [Rust toolchain](https://rustup.rs) and a C compiler.

1. Create an application with a bot in the [Discord Developer Portal](https://discord.com/developers/applications) and enable all three privileged gateway intents.
2. Invite the bot with the scopes `bot` and `applications.commands`. `/move_here` and `/wake` also need the *Move Members* permission, `/clear` needs *Manage Messages*, join-to-create needs *Manage Channels* and *Move Members*, and the role for new members needs *Manage Roles*.
3. Clone the repository and replace the IDs in `PRIVILEGED_USERS` with your own.
4. Create a `.env` file in the project folder:

   ```env
   DISCORD_TOKEN=your-bot-token
   ```

5. Start the bot from the project folder:

   ```sh
   cargo run
   ```

On startup, the bot registers its slash commands globally and replaces any existing global commands of the same application.

`/self_update` runs `update.sh` and exits with code 1 after a successful build. `/reboot` exits with code 1 right away. Both rely on a service manager such as systemd to start the bot again.

## Configuration

Settings made with commands are stored in `config.json` in the project folder. Voice notifications, join-to-create and the role for new members only run if `events_enabled` is `true` in that file. Stop the bot before you edit it.

DMs that users send to the bot are forwarded to the user ID in `DM_FORWARD_RECIPIENT` in `src/util/globals.rs`.

## Security

See [SECURITY.md](SECURITY.md) for how to report a vulnerability.

## License

Copyright (C) 2024-2026 curlily, someKumo and contributors

Licensed under the GNU General Public License, version 3 or (at your option) any later version. See [LICENSE](LICENSE).
