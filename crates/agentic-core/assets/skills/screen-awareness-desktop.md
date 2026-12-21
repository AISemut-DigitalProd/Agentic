# Screen Awareness & Desktop Mouse

Goal: understand the whole screen without vision and control the OS mouse.

## Reading the screen
1. Call `screen_text` whenever you need to know the screen contents. It returns: screen size,
   foreground app, cursor position, screenshot path, and tesseract OCR text.
2. Use OCR text + coordinates to find buttons/menus. If OCR is empty,
   ask the user to allow screen sharing (GNOME portal) for AISemut_Agentic.
3. For web pages, prioritize DOM/ref context and `inspect_visual`; screen OCR
   is a fallback for native apps/OS dialogs.

## OS mouse
- `desktop_move {x,y}` moves the cursor to global coordinates (points, top-left origin).
- `desktop_click {x,y,double}` left-clicks; `double:true` for double-click.
- `desktop_scroll {dy}` scrolls the window under the cursor (positive is up).
- Always `screen_text` before clicking; verify the result with `screen_text` again.
- Do not click delete/pay/install without user confirmation (`ask_user`).

## OS keyboard
- `desktop_focus {app}` focuses a native app (name or bundle id) before typing.
- `desktop_type {text}` types any Unicode into the foreground app (clipboard path; `restore_clipboard:false` if the text needs to stay on the clipboard).
- `desktop_key {key,mods}` one key + modifiers, e.g. `{key:"t",mods:["cmd"]}`, `{key:"return"}`, `{key:"tab",mods:["shift"]}`.
- Safe order: `desktop_focus` → `screen_text` → click/type → `screen_text` to verify.

## Limits
- Desktop coordinates differ from web viewport coordinates (`click_xy`).
- Multi-monitor: screen_text covers the primary display; confirm window positions.
