# Order Status Check (Cek Status Pesanan)

Goal: read the status of orders (cek status pesanan) from a site where the user is already signed in.

## Flow
1. Use the existing tab and its session cookies. Never ask for or type passwords. If login is required, use `ask_user` so the user signs in themselves.
2. Open the orders, "pesanan saya" or order history page and read it with `read_page`.
3. Find the order by number, date or item. Read status, courier, tracking number and estimated arrival.
4. Stay read-only. Do not press cancel, refund, reorder, buy, pay or send; those always need the user's approval through the approval gate.
5. Summarize each order in one line: item, status, last update, estimate.

## Verification
- Status text was read from the page, not guessed.
- No write action was taken on the site.
