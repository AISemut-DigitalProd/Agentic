# Download Bills (Unduh Tagihan)

Goal: download invoices, bills or statements (unduh tagihan) from a site where the user is already signed in.

## Flow
1. Use the existing tab and its session cookies. Never ask for or type passwords. If the page shows a login form, use `ask_user` so the user signs in themselves, then continue.
2. Confirm the site is on the user's account sites list. Reads are always allowed; any write on an unlisted site needs permission.
3. Open the billing, invoice or "tagihan" section and read the list with `read_page`.
4. Pick the requested period or bill. Use `click` on the download or PDF link only; never press pay, bayar or checkout.
5. Report the file name, period and amount. Ask before downloading more than one file.
6. Any pay, buy, send or delete action always goes through the approval gate; wait for the user's explicit approval.

## Verification
- The downloaded file name and period match the request.
- No payment or form submission happened.
