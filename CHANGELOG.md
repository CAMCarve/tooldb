# Changelog

tooldb manages Carvepath tool database files. Each release's notes are its section here: the
release workflow refuses a tag `vX.Y.Z` without a `## X.Y.Z` section.

## Unreleased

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
