# OpenCode + account security

## Connect OpenCode (safe path)

1. On the phone, open Fluox Studio → MCP → Turn On.
2. Plug the phone into your PC with USB and run:

   ```sh
   adb forward tcp:44755 tcp:44755
   ```

   (Use the port shown in the app if it differs.)
3. Copy the MCP token from Fluox Studio → MCP → Settings and set it in the
   environment where OpenCode runs — never commit it:

   ```sh
   export FLUOX_STUDIO_MCP_TOKEN="<token from the app>"
   ```

4. Put `opencode.jsonc.example` in your project as `opencode.jsonc`, or copy
   the snippet from the app's MCP → Connect tab.
5. In OpenCode, check the server with `/mcps` or `opencode mcp list`.

There is deliberately **no public tunnel and no relay** in this fork. If
OpenCode is not on the same device, USB/adb forwarding is the supported path.

## Permissions

Defaults are conservative: Read + Edit enabled, Play/Places/Live disabled,
and **every write asks for approval** in the editor. Places/Live are the
groups that can touch your Roblox account (open/save/publish, live Team
Create writes) — enable them only for the session that needs them, then turn
them back off.

## Your Roblox account

- Use **Sign in with your browser** only. This fork removed the
  paste-a-cookie field.
- Never paste `.ROBLOSECURITY` into OpenCode, a chat, a screenshot, or a
  config file. That cookie is a full session: whoever has it is you.
- MCP tools never receive the cookie. OpenCode only sees editor tools.
- Sign out in the app when you stop using the account on the device.
- Install only APKs you built yourself or whose SHA-256 you verified.
