# Video Editing in Browser

Goal: edit video via a web editor (CapCut/Canva/Clipchamp).

## Flow
1. Open the editor, wait for the timeline to be ready; use `inspect_visual` for layout.
2. Import media: if a native file dialog appears, ask the user to choose files
   (the agent does not guess paths). Local files can also be accessed via filesystem MCP.
3. Timeline operations: cut (`Cmd+B`/split), trim clip edges, delete, reorder,
   add transitions/text/audio. Verify each change via inspect_visual.
4. Preview 5-10 seconds; check audio sync and that text is not clipped.
5. Export (MP4 1080p), wait for progress, verify the file exists in Downloads.

## Limits
- Do not download copyrighted material without permission.
- For long videos, work in stages and save the project before exporting.
