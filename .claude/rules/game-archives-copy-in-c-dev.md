# Copy of the game archives in C:\dev

When the game archives must be copied to extract tables from them, the copy goes into a folder of its own under `C:\dev` (`/mnt/c/dev/<name>` from WSL), never at the root of a drive (user request, 2026-12-28: "si tu dois recommencer fais-le dans c:/dev").

**Why:** the first copy was made in `E:\d2r-extract-copy`. A safety check of Claude Code refuses to delete a folder at the root of a drive, so the user had to delete 29 GB by hand.

**How to apply:**
- use `tools/game-data/extract.sh` (`doc/procedures/game-data-extraction.md`), which asks for the folder of the copy and the folder of the result, and deletes the copy at the end (user request, 2026-12-28);
- the game folder is only read, and the extractor reads the copy;
- the copy stays outside the repository;
- check the free space first (about 29 GB), and delete the copy as soon as the tables are extracted.
