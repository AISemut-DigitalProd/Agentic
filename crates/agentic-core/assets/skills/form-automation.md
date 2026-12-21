# Form Automation

Goal: fill multi-step forms safely and verifiably.

## Flow
1. Read element context (ref, label, type). Map data to fields by label.
2. Fill one field per `type` action with `clear:true`; use `select` for
   dropdowns, `check` for checkboxes/radios.
3. For long forms use `batch` (max 10 steps) then `wait_for`.
4. Re-read values via `eval_js`/context to confirm they are correct.
5. DO NOT click submit/booking/pay buttons before the user explicitly asks.
6. If there is a CAPTCHA/login, use `ask_user`.

## Verification
- All required fields are filled; no validation errors visible.
- Show a summary of values before submitting.
