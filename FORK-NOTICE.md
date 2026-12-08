# Fluox Studio Android — secure fork notice

This is a modified fork of **GoyDevv/Rustudio-Android** (itself based on the
rustudio project). It is **not** a proprietary re-license and it is **not**
"100% owned" by the fork maintainer: the code remains under
**GPL-3.0-or-later** (see `LICENSE`), original copyright and credit notices
stay in place (see `CREDITS.md` and `LICENSE-MIT` for the upstream MIT
baseline), and distributed builds must come with the corresponding source.

Not affiliated with Roblox Corporation. "Roblox" and "Roblox Studio" are
trademarks of Roblox Corporation.

## What this fork changes

- App label: **Fluox Studio**.
- MCP is **local-only for OpenCode**: no Claude/ChatGPT setup, no public
  tunnel, no Vercel relay, no permanent connect code. The `mcp-relay/`
  implementation was removed.
- MCP bearer token is always required; OpenCode reads it from the
  `FLUOX_STUDIO_MCP_TOKEN` environment variable instead of a project file.
- Safer MCP defaults: Read + Edit on, Play/Places/Live off, every write asks
  for approval in the editor.
- Account sign-in is **browser sign-in only** in the UI. The paste-a-cookie
  field was removed. Never paste a `.ROBLOSECURITY` cookie into this app,
  OpenCode, or any chat.
- Dropped risky Android permissions: foreground-service keepalive,
  install-packages (in-app updater), and all-files access.

See `docs/OPENCODE-SECURITY.md` for the connection and account-safety rules.
