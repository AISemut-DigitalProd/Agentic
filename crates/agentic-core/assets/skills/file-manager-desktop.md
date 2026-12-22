# File Manager Desktop (Nautilus and similar)

Goal: browse, open, rename and move files in the Linux file manager through numbered window marks.

## Read the window
1. `desktop_focus {app:"files"}` then request the window marks. Sidebar places, toolbar buttons and file entries each get a number such as `7 [list item] "Documents" (240,310)`.
2. Marks are valid only for the latest snapshot. Request them again after every navigation.
3. Click a mark with the mark click tool; use `double:true` to open a folder or file.

## Common tasks
- Go to a path: press `ctrl+l`, type the path with `desktop_type`, press `return`.
- Open a folder or file: double-click its mark.
- Rename: click the mark, press `f2`, type the new name, press `return`.
- New folder: press `ctrl+shift+n`, type the name, press `return`.
- Copy or move: click the mark, press `ctrl+c` or `ctrl+x`, navigate, press `ctrl+v`.
- Search: press `ctrl+f`, type the query, then request the marks again.

## Limits
- Deleting, emptying trash and overwriting need user confirmation through `ask_user`.
- Large folders show only visible entries; scroll with `desktop_scroll` and request marks again.
- Verify every change with a fresh snapshot.
