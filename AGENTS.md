# Syncle working agreements

- Speak Turkish with Can. Write the application UI, project documentation, commit messages and release notes in English.
- Keep [canx3/Syncle](https://github.com/canx3/Syncle) private. Work in this Syncle folder. The former Ayna project is a backup.
- When Can is brainstorming, discuss options only. A roadmap entry alone does not authorize implementation or publication.
- Start with [PROJECT.md](PROJECT.md) for architecture and [ROADMAP.md](ROADMAP.md) for pending decisions. Read only relevant source sections. Keep logs short and avoid scanning build outputs.
- Preserve LAN and USB transfers, legacy file import, destination review, settings validation and backups. Keep local paths, icons and inventory metadata out of transfer payloads.
- Run checks relevant to the change. For a release, run the UI and Rust tests, build the locked release binary and verify its checksum. Report untested scenarios separately.
- Before syncing, check the working tree and compare local and remote history. See the Git note in PROJECT.md. Preserve both histories and avoid force pushes.

## Maintain this memory

- Track agreed plans and completion in ROADMAP.md. Keep proposals separate. Update PROJECT.md when architecture or verified state changes.
- Record each completed product change under **Unreleased** in CHANGELOG.md by local date (YYYY-MM-DD), newest first. Update README.md for user instructions. At release, move shipped entries under the version and update RELEASE.md.
- After relevant checks, make a local English Git commit for each meaningful change group, including its documentation. Review the staged diff and leave unrelated work untouched. Report commit IDs. Push or publish only when Can asks.
