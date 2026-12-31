# Syncle

Move your app selection and supported settings to another Windows PC. Review the changes on the receiving PC before installation. You can also send files directly over your local network.

[Download the Windows x64 prerelease](https://github.com/canx3/Syncle/releases/tag/v0.1.0-alpha.4) · [Release notes](RELEASE.md) · [Changelog](CHANGELOG.md)

## How Syncle works

1. **Select apps on the source PC.** Syncle matches installed apps to WinGet package IDs. Choose which IDs to send and whether to include supported settings. Icons, inventory details and installation paths stay on the source PC.
2. **Deliver the selection.** Pair the PCs with a six-digit code on a trusted LAN, or save an encrypted USB package and share its key separately. Syncle runs on demand without a Syncle account.
3. **Review on the destination PC.** Check each package ID and preference. Skip anything you want to keep as it is. The receiver must approve each selection before it runs.
4. **Install and apply.** WinGet downloads missing apps from the internet on the destination PC. Syncle backs up affected preferences locally before applying changes. You can follow the queue on both PCs during LAN installation.

For example, choosing Firefox sends its package ID. The destination downloads Firefox through WinGet. Your browsing history, passwords and signed-in sessions stay on the original PC.

| What you want to move | What travels between PCs | What the destination needs |
| --- | --- | --- |
| Apps over LAN | Package IDs and selected preferences over an encrypted connection | Internet access for downloads |
| Apps by USB | An encrypted plan and a separate key | The key and internet access for downloads |
| Files over LAN | The files you select, sent directly between PCs | A destination folder and enough free space |

Choose **Send files** for documents, ZIP archives and other files. The receiver reviews the names and selects a folder. Syncle verifies each file with SHA-256 before saving it.

The alpha.4 executable is unsigned. Compare its SHA-256 hash with the release checksum. Use the same build on both PCs and protect pairing codes, USB keys and local backups.

## First transfer

1. Run the Windows x64 executable on both PCs as a standard user. Check that WebView2 and WinGet are available. Run `winget list` to verify the package source.
2. In **Send**, cycle **All → Selected → Manual setup** to find registered desktop apps without a matching package. These entries are for local reference and require separate installation. Search for apps and select the packages to install. **Select visible** applies to the current filter. Windows preferences are a separate selection. Right-click a row to inspect it. Unavailable locations and IDs are disabled.
3. Choose a route.
   - **Local Network** — Use the same development build on both PCs. On the destination choose **Receive → Generate code**. On the sender choose **Pair PC** and enter the six digits within three minutes, then select **Send**. A failed pairing attempt requires a fresh code. Delivery confirms receipt only.
   - **USB** — Save the encrypted file and keep its key separate. On the destination choose **Receive → USB → Open file** and enter the key. Legacy .ayna files are supported. Protect both file and key as they can be reused.
4. Close affected apps. Review the planned installation, settings-only changes and already installed packages on the destination. Uncheck anything to skip. Approval accepts WinGet source and package agreements for the selected items. Inspect terms first with `winget show --id VideoLAN.VLC --exact --source winget`, substituting each ID. Cancel to reject the list. Some installers require elevation.
5. Check individual results. Use **Retry failed** to repeat just the failed items before starting another transfer. Restart affected apps or sign back into Windows if needed.

## App availability

WinGet downloads compatible packages on the destination and does not request upgrades. Internet access is needed for downloads even with USB. App plans exclude installers, credentials, documents, licenses, extensions and browser profiles. Registry, shortcut and AppX matches are best effort. Unmatched local entries are hidden. Icons fall back to initials.

## Transfer queue

Use the same queue-enabled build on both PCs. Expand the progress summary to see queued, current, skipped and completed items. File speed is measured in Mbps. Remaining time uses bytes left and recent throughput over up to five active seconds. App speed and remaining time are estimates based on completed items. A large installation can take longer than the estimate.

During installation, select additional apps or Windows preferences and choose **Add to queue**. Items already in this queue are excluded from the new submission. The receiver reviews each addition, unchecks unwanted items and chooses **Approve** or **Decline**. Approved additions start automatically after the current work. The queue supports 500 items in total and up to 16 additions.

Select **Pause** on either PC and **Resume** on the same PC. File controls take effect at the next 8 MiB boundary or before the file is saved. Choose **Cancel transfer** to discard the incomplete file and keep the session connected. If the recipient is still choosing a folder or reviewing the offer, close or finish that dialog first. Syncle lets a running installer or settings operation finish before pausing. For a USB import, the queue runs on the destination only.

If the connection drops during an approved app transfer, leave both windows open. Choose **Reconnect** in the destination queue first, then **Reconnect** on the sender. The destination keeps its approval and exclusions, checks the result of the active step and retries unfinished work. **End queue** abandons pending work. Closing Syncle clears the queue.

## Repeat transfers

After approval and installation, select **New transfer** on the destination. Canceling a review also makes a connected receiver ready again. Each transfer requires separate approval. **Disconnect** closes the connection and clears the pending review. To resume after disconnecting or restarting, choose **Receive → Reconnect** on the destination, then **Reconnect** on the sender. Click the connection status while disconnected to select or forget a saved PC. Syncle remembers the last selection. If multiple PCs have the same name, select the matching five-character pairing suffix on both sides. Both PCs must use alpha.4. Forgetting a PC removes its local entry. The other PC keeps its own copy until removed.

## Profiles and appearance

Select apps and choose whether to include app settings. Choose **Profiles → Save current selection** and give it a name. Saving the same name updates the profile. Loading one skips unavailable apps. Profiles store package IDs and the settings switch locally. Syncle reads the current settings when sending.

The light and dark themes use the Windows accent color for primary buttons and selected tabs. Syncle checks for color changes every two seconds.

## Send files over LAN

Choose **Send files** without selecting any apps. On the destination start **Receive → Reconnect** for a saved PC or **Receive → Generate code** for first pairing. After connecting, select up to 100 individual files with distinct names. The recipient chooses a folder and checks the file list and free space before accepting. Files are saved without opening them. Only accept files you expect. USB packages carry app plans.

If a file transfer stops, reconnect on the destination first, then on the sender. Choose **Resume files** on the sender. Syncle reuses the folder approval for the same paired PC and unchanged batch while both apps remain open. After restarting, select the same files and folder again. Syncle verifies and skips matching completed files and restarts an incomplete file from byte zero. A conflicting name requires another folder or a renamed file. Temporary files are unencrypted and normally removed on interruption. After a crash, delete leftover `.syncle-*.part` files when Syncle is closed.

Use a trusted private IPv4 network that allows UDP broadcast discovery and TCP connections on port 42176. Start only one receiver at a time. VPNs and guest network isolation can prevent discovery. Older IP/code LAN builds are incompatible. USB files remain compatible.

## Scope and recovery

### Windows preferences

Select **Windows preferences** and press **Send**, **Add to queue** or **Save file**. Choose individual preferences, then **Use selection**. Profiles remember the Windows entry and ask for a fresh selection each time. On the receiving PC, compare current and incoming values. Uncheck changes to skip them. Unsupported values are disabled. Review the selection before approval. Some Explorer, accent and taskbar changes require signing out and back in.

Available options depend on the Windows build and saved values. They include taskbar **End task**, alignment and auto-hide, desktop icons, light and dark themes, accent and transparency, client animations, Explorer options, pointer speed, wheel scrolling, precision touchpad scrolling and keyboard repeat. Use matching updated builds on both PCs.

Desktop pictures require explicit selection on both PCs. Syncle sends one static JPEG from a local fixed drive with a maximum long edge of 2560 pixels and a maximum size of 1.1 MB. The receiver needs a readable current picture for backup. Photos are re-encoded and may lose detail. Slideshow schedules and per-monitor assignments are outside this transfer. The 2 MB package limit includes the picture. Backups can contain a copy of the previous picture. Use **Backups** to restore individual preferences.

Supported settings include selected Windows appearance and Explorer options, Windows Terminal and Preview preferences, and editor settings for VS Code, Insiders, VSCodium, Cursor and Windsurf. See [the allowlist](src/settings.rs). Only saved values are sent. Transfers use ChaCha20-Poly1305 with a limit of 500 entries and 2 MB. Keep pairing codes and file keys private. Anyone with a valid pairing code can attempt to pair.

Local backups in `%LOCALAPPDATA%\Syncle\Backups` are unencrypted and may contain sensitive settings. Choose **Backups**, review a dated entry and select the supported settings to restore. Close the affected app before clicking **Restore selected**. Syncle backs up existing settings before applying the selection. To restore an entire editor or terminal file manually, close the app and copy its backup over settings.json. Formatting and comments may be lost when merging. Windows backups contain previously present values only. Partial failures do not roll back completed steps.

## Development

Use Windows x64, stable Rust MSVC, Visual Studio C++ build tools, Windows SDK, WebView2 and Node.js. Open ui/index.html to preview with sample data.

```powershell
node test.cjs
cargo test --locked
cargo build --release --locked
.\target\release\syncle.exe
```

Keep Cargo and Tauri versions aligned. Update CHANGELOG.md and RELEASE.md before tagging. The Windows workflow tests and builds the executable, then publishes on a version tag or a manual main run with publishing enabled. Use only one release method.
