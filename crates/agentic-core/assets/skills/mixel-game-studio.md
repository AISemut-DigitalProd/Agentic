# Mixel Studio / Mixel Desktop (external skill pack)

Source: https://github.com/mixel-games/mixel-desktop
Skill/install: https://mixel.games/SKILL.md

Use when the user builds a 2D/3D web game, a 3D avatar, a loopback multiplayer room,
or wants to use Mixel Studio from AISemut_Agentic IDE. Mixel provides
87 game-craft skills, 3D toy templates, `tuning.json`, and HTML/ZIP/itch.io export.

## Flow in AISemut_Agentic IDE
1. Read `https://mixel.games/SKILL.md` and check the license/repo before installing.
2. Install the skill pack with `npx @mixel/cli setup` in the IDE terminal if the user
   approves; do not run installers without permission.
3. To connect a project folder to Studio: `npx @mixel/cli bridge --dir .`
   (outbound HTTPS; does not open inbound ports).
4. Work on the project in the IDE workspace; use the terminal/`run_code` to build,
   then verify the HTML/JS files and local preview.
5. Export as needed (HTML/ZIP/itch.io); do not claim publishing succeeded
   without file/URL evidence.

## Limits
- Do not download or run third-party packages without permission; verify
  the source, version, and license.
- Do not send credentials/private assets to Mixel services without consent.
- If `npx`/Node is unavailable, report it and provide installation steps; do not
  make up build results.
