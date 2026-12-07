# Changelog

tooldb manages Carvepath tool database files. Each release's notes are its section here: the
release workflow refuses a tag `vX.Y.Z` without a `## X.Y.Z` section.

## Unreleased

- The starter set has its own speeds and feeds for each tool and material, following Carvepath:
  from the bit makers' charts (Amana, Freud, SpeTool) scaled to a hobby router with a 1.5 kW spindle,
  instead of 18,000 rpm for everything. Drills run at 8,000 rpm; acrylic and aluminium are cut
  slower and shallower. `tooldb init` makes a database with them; existing files keep theirs.

## 0.1.1

- The starter set's 1/16 in tapered ball nose steps over 0.12, following Carvepath: a tapered
  ball nose's stepover is now a fraction of its ball tip's diameter, not of the taper's wide end
  (Carvepath 0.2.5 and later). The README, the web UI's Stepover heading and the format notes
  say so.

## 0.1.0

The first release.

- `tooldb`, a command line for Carvepath tool databases: `init`, `list`, `show`, `add`, `edit`,
  `delete`, `copy`, `import`, `export` and `check`. Native, and as a WASI component.
- `tooldb-ui`, a local web app for a folder of databases: open, create, rename and delete
  databases; add, edit, duplicate and delete tools; manage groups.
- Files are interchangeable with Carvepath's: same format, same ids, the same starter set byte
  for byte. Every write runs Carvepath's own checks first, and is atomic.
- Stricter than Carvepath about what it makes: no impossible geometry, no stepover outside
  (0, 1], no two tools under one name or one number on a machine. `check` lists such problems
  in existing files as warnings.
- Fields a newer Carvepath adds are kept when tooldb saves.
- The web UI answers only its own page, and refuses a save from a page whose copy is out of date.
