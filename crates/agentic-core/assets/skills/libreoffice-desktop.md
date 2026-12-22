# LibreOffice Desktop (Calc and Writer)

Goal: operate LibreOffice through numbered window marks and the keyboard, without vision.

## Read the window
1. `desktop_focus {app:"libreoffice"}` then request the window marks. Each visible interactive element of the focused window gets a number, for example `14 [button] "Simpan" (812,640)`.
2. Marks come from the accessibility tree; if it is unavailable they are rebuilt from OCR and are less precise.
3. Marks are valid only for the latest snapshot. After any action, request the marks again before using a number.
4. Click a mark with the mark click tool; it clicks the center of the element box.

## Fill a cell in Calc
1. Focus the Name Box with `ctrl+shift+t`, or click the mark named "Name Box".
2. Type the cell address, for example `B7`, then press `return`.
3. Type the value with `desktop_type`, then press `return` to commit and move down, or `tab` to move right.
4. Request the marks or `screen_text` and confirm the value appears in the cell.

## Export to PDF
1. Open the File menu with `alt+f` or click the mark named "File".
2. Choose "Export as PDF" from the menu marks, or use File, Export, Export as PDF.
3. In the dialog request the marks, adjust the range if asked, then click the mark named "Export".
4. In the file dialog type the file name, press `return`, and confirm the file exists.

## Limits
- Overwrite and "Keep format" prompts need user confirmation through `ask_user`.
- Marks cover only the focused window; dialogs are a new window and need a new snapshot.
- Do not close a document with unsaved changes without asking.
