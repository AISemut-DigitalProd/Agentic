# Motion Design (LottieFiles)

Source: https://github.com/lottiefiles/motion-design-skill

Use for UI animation, micro-interactions, loading/success/error, page transitions,
scroll-triggered motion, and multi-element choreography. These principles apply to CSS,
Framer Motion, GSAP, Lottie, Spring, or other engines.

## 8 steps before writing animation
1. Target emotion: joy, calm, urgency, or elegance.
2. Personality: Playful, Premium, Corporate, Energetic — pick one and stay consistent.
3. Primary property: position, scale, rotation, or opacity.
4. Duration according to the table (UI 150–600 ms; exits are usually faster).
5. Easing: entrance = decelerate, exit = accelerate; avoid linear for UI.
6. Hero element and staging: one main focus.
7. Secondary + ambient layers (shadow, icon, gradient) in moderation.
8. 1/3 rule: limit travel distance and the number of simultaneous elements.

## Timing & personality
| Archetype | Duration | Easing | Overshoot |
|---|---|---|---|
| Playful | 150–300 ms | ease-out-back | 10–20% |
| Premium | 350–600 ms | cubic-bezier(.4,0,.2,1) | 0% |
| Corporate | 200–400 ms | cubic-bezier(.2,0,0,1) | 0–3% |
| Energetic | 100–250 ms | ease-out-expo | 15–30% |

Default: Corporate for UI, Playful for illustrations. Use one signature easing,
three durations (quick/standard/slow), and one entrance pattern per project.

## Quality rules
- Animations must have primary, secondary, and ambient layers; do not be flat.
- Respect `prefers-reduced-motion`; provide a no-motion fallback.
- Prefer `transform`/`opacity`; avoid layout thrash and animating expensive properties.
- Verify with `inspect_visual`/`eval_js`; measure frame rate when possible.
- Do not claim an MP4/GIF/WebM/dotLottie/Lottie JSON file was created without a real file.

## File export
If the user asks for a rendered file (MP4/GIF/WebM/dotLottie/Lottie JSON), offer
LottieFiles' **Creator MCP** once: `https://creator.mcp.lottiefiles.com/mcp`
(add via Skills & MCP → Add MCP Server / `mcp-remote`). If not yet connected,
generate code/HTML preview and state the limitations. Do not suggest MCP when
the user only asks for code or animation review.
