# Changelog

## Unreleased

## Syncle v0.1.0-alpha.4 — 2026-12-31

- Choose Windows preferences individually and compare current and incoming values. Review taskbar End task, appearance, Explorer, input settings and an optional desktop picture. Back up selected values before applying them.

- Animate the upper arrow toward Receive and the lower arrow toward Send.
- Find unmatched registered desktop apps in Manual setup. These entries stay local.

## Syncle v0.1.0-alpha.3 — 2026-12-31

- Choose **Send files** before connecting. Syncle can pair or reconnect with an empty app selection and remembers the last PC.
- Use **Add to queue** during installation. Review each new selection on the receiver and approve or decline it independently.
- Cancel an active file transfer from either PC and keep completed files. Transfer controls now synchronize every 8 MiB and at file completion.
- View recent throughput in Mbps and remaining time based on the same five-second sample.
- The active logo arrow briefly vibrates and stretches in the transfer direction.

**Compatibility** — Use alpha.3 on both PCs for LAN transfers. USB packages and legacy `.ayna` imports remain supported.

#### Pairing and transfers

- Discover the receiving PC on the local network and pair with a six-digit code. Syncle remembers multiple PCs, shows the connected PC's name and lets you reconnect or forget individual PCs.
- Send multiple plans over one encrypted connection. The receiver reviews each plan separately and decides when to accept another.
- Send up to 100 files over LAN. The receiver chooses a folder and reviews file names, space requirements and available capacity. Syncle checks file contents and refuses to overwrite conflicting files.
- Expand the queue on either PC to see current, pending and completed items, overall progress, speed and estimated time remaining. Pause and resume between file blocks or app steps.
- Reconnect during an approved transfer without closing Syncle. The receiver keeps exclusions and skips successful installation and settings steps. **Resume files** skips verified complete files and restarts the interrupted file from byte zero.

#### App selection and settings

- Clear each completed app on the sender when the receiver confirms success over LAN. Keep skipped and failed apps selected.

- Show transferable WinGet matches and Windows preferences. Hide local-only entries, Windows SDK build 28000 and PawnIO. Keep initials visible until an app icon loads.
- Save named selection profiles and reuse them on the sending PC.
- Review which apps need installation, are already installed or only need settings. Exclude individual entries and retry failed steps separately.
- Browse dated backups by app and restore selected supported settings.

#### Appearance

- Stretch the moving arrow from its bend as it accelerates and keep the center stroke intact.

- Use the Windows accent color for active tabs and primary buttons. Both themes now have more compact app rows, a top connection bar and a white Windows app icon.
- Animate the active tab and the Syncle arrow for the transfer direction. Add feedback for connection attempts, errors, button presses, selections, dialogs and theme changes. Respect reduced-motion preferences.

For outstanding two-PC and live installation checks, see the [roadmap](ROADMAP.md#verification-before-release).

## Syncle v0.1.0-alpha.2

Syncle transfers Windows app selections and supported preferences between PCs. This prerelease introduces an English interface, a black arrow logo, saved light and dark themes, and animated transfer controls.

- Find apps in a cleaner list with local icons, fewer system components and merged duplicates.
- Right-click to inspect details, copy a WinGet ID or open available installation and settings folders.
- Save encrypted .syncle files and continue opening legacy .ayna files. The LAN protocol is unchanged.

## v0.1.0-alpha.1

Initial Windows prototype with WinGet inventory, encrypted LAN and file transfers, destination approval, settings profiles and backups.
