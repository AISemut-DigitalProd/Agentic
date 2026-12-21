---
name: mochi-digital-pet
description: Integrate Mochi as an interactive virtual pet in browser applications with transparent Lottie animations, emotions, care, progression, and optional reminders.
---

# Mochi Digital Pet

## Goal

Implement an original digital companion shaped like a small chubby monster, cute, minimalist, with a semi-3D look. The pet exists as a floating widget that does not interfere with user activity. Use the provided Mochi assets, not random external images.

## Integration instructions

1. Inspect the project structure, framework, build system, and available dependencies before changing code.
2. Use UI components and storage that fit the application architecture. If the project is a Chrome/Chromium extension, use Manifest V3, a content script or extension panel as needed, and `chrome.storage.local`. For a regular web app use LocalStorage or IndexedDB.
3. Extract the `Mochi_Digital_Pet_Lottie.zip` package into the project assets directory. Find the JSON or dotLottie files by expression name below; do not assume the ZIP structure without inspecting it.
4. Use a compatible Lottie player. Prefer vector JSON via `lottie-web` or use a dotLottie player for `.lottie` files. Bundle dependencies locally for extensions; do not run remote CDN code.
5. Create one reusable pet component, one state manager, and one animation manager. Do not override existing application features.
6. Run the available build and tests; report actual results, file changes, and limitations.

## Widget design

- Initial position bottom right, with character size around 112–160 px and a transparent character background.
- The character can be dragged, minimized, hidden, and shown again.
- Clicking the character opens a small panel for status and actions; clicking outside closes the panel.
- Use Mochi as the default name, editable by the user.
- Do not capture keyboard focus without user interaction. Buttons must have accessible labels. Respect `prefers-reduced-motion`.
- For extensions, isolate CSS with Shadow DOM when possible. Do not interfere with host page inputs, buttons, or layout.

## Animation assets

| State | Asset base name | Behavior |
|---|---|---|
| idle | idle | Breathes and blinks softly |
| smile | smile | Smiles when fed |
| laugh | laugh | Laughs when playing |
| wink | wink | Blinks after light interaction |
| surprised | surprised | Surprised when receiving a gift |
| love | love | Happy when petted |
| angry | angry | Annoyed when needs are low |
| sad | sad | Sad when happiness is low |
| sleep | sleep | Sleeps and restores energy |
| tired | tired | Drowsy when energy is low |
| nervous | nervous | Nervous when needs start to drop |
| jump | jump | Jumps when leveling up |

Use a transparent background, 1:1 ratio, and source resolution 512 × 512 if available. Idle and sleep animations may loop; action expressions play once then return to the base mood. Do not reload the player on every small change. If assets are unavailable or fail to load, use a clear local fallback and do not claim the assets played.

## Data model

```json
{
  "version": 1,
  "name": "Mochi",
  "satiety": 65,
  "energy": 80,
  "happiness": 75,
  "bond": 40,
  "xp": 25,
  "level": 1,
  "coins": 0,
  "sleeping": false,
  "lastUpdatedAt": null,
  "lastDailyRewardDate": null,
  "position": null,
  "hidden": false,
  "settings": {"reminders": false, "sound": false, "reducedMotion": false}
}
```

`lastUpdatedAt` is filled with the actual timestamp at initialization. All need stats are clamped to 0–100. EXP per level is 100; store remaining EXP when leveling up. Coins are never negative. Save state after changes and restore it when the app is reopened. Validate stored data and perform version migration if needed.

## Active skills

| ID | Action | Satiety | Energy | Happiness | Bond | EXP | Animation |
|---|---|---:|---:|---:|---:|---:|---:|
| feed | Eat | +20 | +5 | +5 | +3 | +5 | smile |
| play | Play | -10 | -15 | +25 | +10 | +15 | laugh |
| sleep | Sleep | 0 | recovers over time | 0 | 0 | 0 | sleep |
| pet | Pet | 0 | 0 | +10 | +15 | +5 | love |
| train | Train | -10 | -10 | +5 | +5 | +30 | jump |
| wake | Wake up | 0 | 0 | 0 | 0 | 0 | idle |

- Playing requires at least 15 energy and at least 10 satiety. Training requires at least 10 energy and at least 10 satiety.
- Sleep is a continuous mode until woken up or energy is full. While sleeping, disable actions other than wake up.
- Use default cooldowns of 10 seconds for eating, 30 seconds for playing, 5 seconds for petting, and 60 seconds for training. Store cooldown timestamps so a refresh does not reset them.
- Give friendly feedback when an action is unavailable. Avoid aggressive punishment or pet death from user inactivity.

## Passive skills and time

- Smart Companion: show idle calmly, without reading page content, history, or personal data.
- Auto Sleep: optional after 15 minutes without interaction with the widget; do not monitor global keyboard activity.
- Focus Mode: quiet mode with a local timer the user starts themselves (default 25 minutes).
- Break Reminder: optional reminder after a focus session ends, only if enabled.
- Daily Reward: 10 coins and 10 EXP once per local date, manual claim.
- Achievement: first interaction, level 10, and level 25 achievements; no network needed.
- Evolution: Baby level 1–9, Rookie level 10–24, Champion level 25+. Use stage labels until evolution assets are actually available; do not invent asset files.

### Need simulation

Calculate elapsed time from `lastUpdatedAt`, not just the number of timer ticks. Cap offline decay at 8 hours per recovery session. Every 10 active minutes: satiety -2, energy -1, happiness -1. While sleeping, energy +5 per 10 minutes, satiety -1, happiness unchanged. Wake automatically when energy is 100. Bond does not decrease offline. Preserve remaining interval time so repeated refreshes do not erase progress. Use a single source of state to avoid double decay across multiple tabs; in extensions use a centralized state manager and extension storage.

## Mood priority

If an action is valid, show the action expression temporarily (about one animation cycle). While sleeping, use sleep. After an action finishes, determine the base mood in this order:

1. Energy <= 20: tired.
2. Satiety <= 15: angry.
3. Happiness <= 25: sad.
4. Satiety <= 35 or energy <= 35: nervous.
5. Happiness >= 85 and bond >= 70: love occasionally.
6. Happiness >= 75: smile occasionally.
7. Otherwise: idle.

When leveling up, show jump then return to the base mood. Avoid unbounded animation queues; handle cancellation and timer cleanup when the widget is removed.

## Privacy and security

- All pet data is local by default. Do not send browsing data or statistics to a server without explicit consent.
- Do not request permission to read all websites if the pet is only used inside your own app.
- If an extension needs to appear on websites, use minimum host permissions and a clear activation option.
- Do not collect credentials, form inputs, clipboard, or browser history.
- Notifications and sound are off by default. The user can disable the widget at any time.

## Acceptance criteria

- The widget can be shown, moved, hidden, and reopened.
- Local animation assets play with transparency; expressions change according to action and mood.
- Stats, cooldowns, rewards, name, and position persist after reload.
- 100 EXP produces a level increase and correct remaining EXP.
- Offline time recovery does not produce out-of-range values or double changes across tabs.
- No console errors from the player or timers, and the widget does not disrupt the page.
- Test asset failure, corrupted storage, reload while sleeping, reduced motion, and small-screen display.

## Results the implementing agent must provide

Code integrated with the actual project, a list of created/modified files, instructions to run the build or install the extension, and test results. If the project is not yet available, provide an integration plan or a separate scaffold without claiming it is already installed.

## Installation note

This file is a skill specification for coding/host agents that support `SKILL.md`, not a ready-to-install browser extension. Place it according to the skill conventions on the agent platform being used. For standard browsers, the agent must first produce a working app or extension (e.g. `manifest.json`, JavaScript, CSS and local assets), then install it according to the browser's procedures. Do not claim that a browser can directly install a Markdown file.
