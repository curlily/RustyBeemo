#!/bin/sh
# Pull and build only. The bot exits afterwards and systemd starts the new version.
git pull --ff-only && cargo build
