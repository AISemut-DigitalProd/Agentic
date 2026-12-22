# Grades and Schedule Fetch (Ambil Nilai/Jadwal)

Goal: fetch grades, class schedules or exam schedules (ambil nilai/jadwal) from a portal where the user is already signed in.

## Flow
1. Use the existing tab and its session cookies. Never ask for or type passwords. If the portal asks for login or OTP, use `ask_user` so the user handles it.
2. Navigate to the grades ("nilai", "KHS", "transkrip") or schedule ("jadwal", "KRS") page.
3. Read the table with `read_page` or `eval_js`; select the requested semester with `select` only when needed.
4. Return a compact table: course, grade or time, room, lecturer.
5. Do not submit course registration, edits or any form. Any send, delete or submit action always goes through the approval gate.

## Verification
- The semester or week shown matches the request.
- Values match the page text exactly.
