# Security Policy

## Supported versions

Only the latest commit on `master` receives security fixes. There are no versioned releases.

## Reporting a vulnerability

Please do not report vulnerabilities in public issues or pull requests.

Use GitHub's private reporting instead: [Report a vulnerability](https://github.com/curlily/RustyBeemo/security/advisories/new).

Please include:

- the affected command or file
- steps to reproduce the problem
- the possible impact

Never include real bot tokens in a report. This is a hobby project, so there is no guaranteed response time.

Vulnerabilities in dependencies such as serenity or poise should be reported to those projects. Let us know as well if RustyBeemo needs to update.

## If you run your own instance

- Keep `.env` out of version control and readable only by the bot's user.
- If a token leaks, reset it in the Discord Developer Portal right away.
- Run the bot as its own unprivileged user, not as root.
- Set your own IDs in `PRIVILEGED_USERS`. These users can update and restart the bot.
