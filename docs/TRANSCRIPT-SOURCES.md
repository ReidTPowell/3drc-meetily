# Transcript sources and conversation folders

Open **Settings > General > Transcript sources and conversation folders**.
Enable **Zoom transcripts**, choose the local Zoom recordings folder, then choose
**Save and sync now**. Use **Custom transcripts** for an alternative folder. Both
paths are editable and have a Browse button. Paths are saved per user, outside
the application source.

Zoom sources recognize saved closed-caption TXT, transcript TXT, VTT, and SRT
files. Zoom chat and unrelated TXT files are excluded. Custom sources accept all
TXT, VTT, and SRT files, so select a directory containing transcripts. Subfolders
are included; hidden directories, symlinks, and files still being updated are
skipped. A source is limited to 20,000 directory entries and 12 levels; individual
transcripts must be UTF-8 or UTF-16LE and no larger than 10 MiB.

Import preserves speech, speakers, cue times, and source references. Saved Zoom
wall-clock timestamps are converted to relative meeting times, including
midnight rollover. When a Zoom folder supplies a recording date, that date is
used; otherwise the source file's modified date is used. Plain text without
timestamps remains untimed. No acoustic transcription is performed for text
imports, and importing does not automatically send text to a summary provider.

The library remembers imported paths and content hashes, including identical
copies in another source. Source edits are reported as changed files; existing
imported transcripts and summaries are preserved. Deleting an imported meeting
does not delete its source file or automatically reimport it on the next sync.
Original files are never moved, renamed, or deleted.

**Automatic transcript sync** checks for new files on startup and every five
minutes while Meetily is open. Sync pauses while recording. It does not run when
the app is closed. **Save and sync now** also offers a manual check. An unavailable
folder is reported without preventing other sources from importing.

Enable **Group related conversations into topic folders** to organize the
sidebar. Topic matching uses local TF-IDF vectors and cosine similarity on the
meeting title and the first portion of its transcript. Broader groups tolerate
more variation; Close matches requires more overlap. Every member must match
the other members, avoiding chains that join unrelated projects. This is
vocabulary-based grouping, so review folders with ambiguous project terminology.

Folders contain at least two conversations and use the first member's title as
a label. Unmatched conversations remain directly under Meeting Notes. Search
still finds meetings inside folders. **Regroup existing meetings** recalculates
folders without importing files. Disabling grouping restores the flat sidebar.
Folders are logical organization within Meetily; recording files stay in place.

Storage under the app data directory:

- `transcript-sources.json`: source paths and user preferences.
- `meeting_minutes.sqlite`: imported meetings, `source_imports` for duplicate
  prevention, and `conversation_groups` for sidebar membership.
- `imported-transcripts/<meeting ID>/source.json`: original source reference.

Source parsing and grouping run locally. If a user later generates a summary,
the configured summary provider receives the imported transcript as usual.
