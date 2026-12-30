# Syncle

Transfer Windows apps and selected preferences between PCs over a private network or an encrypted file. Syncle uses Rust and Tauri 2. It runs on demand without a cloud account.

## First transfer

1. Run the Windows x64 executable on both PCs as a standard user. Check that WebView2 and WinGet are available. Run `winget list` to verify the package source.
2. In **Send**, search for apps and select the packages to install. **Select visible** applies to the current filter. Windows preferences are a separate selection. Right-click a row to inspect it. Unavailable locations and IDs are disabled.
3. Choose a route.
   - **Local Network** — On the destination choose **Receive → Generate code**. Paste the full IP/code on the sender within three minutes. Use a trusted private IPv4 network with TCP port 42176 available. A VPN can affect address selection. Delivery confirms receipt only.
   - **USB** — Save the encrypted file and keep its key separate. On the destination choose **Receive → USB → Open file** and enter the key. Legacy .ayna files are supported. Protect both file and key as they can be reused.
4. Close affected apps. Review all IDs and settings on the destination. Approval accepts WinGet source and package agreements for the entire list. Inspect terms first with `winget show --id VideoLAN.VLC --exact --source winget`, substituting each ID. Cancel to reject the list. Some installers require elevation.
5. Check individual results. Restart affected apps or sign back into Windows if needed.

## Scope and recovery

WinGet downloads compatible packages on the destination and does not request upgrades. Internet access is needed for downloads even with USB. Installers, credentials, documents, licenses, extensions and browser profiles are excluded. Registry, shortcut and AppX matches are best effort. Local-only entries cannot be installed. Icons fall back to initials.

Supported settings include selected Windows appearance and Explorer options, Windows Terminal and Preview preferences, and editor settings for VS Code, Insiders, VSCodium, Cursor and Windsurf. See [the allowlist](src/settings.rs). Only saved values are sent. Transfers use ChaCha20-Poly1305 with a limit of 500 entries and 2 MB. Anyone with the code can create a package.

Local backups in `%LOCALAPPDATA%\Syncle\Backups` are unencrypted and may contain sensitive settings. To restore an editor or terminal file, close the app and copy its backup over settings.json. Formatting and comments may be lost when merging. Windows backups contain previously present values only. Restore those manually using the HKCU paths in src/settings.rs. Partial failures do not roll back completed steps.

## Development

Use Windows x64, stable Rust MSVC, Visual Studio C++ build tools, Windows SDK, WebView2 and Node.js. Open ui/index.html to preview with sample data.

```powershell
node test.cjs
cargo test --locked
cargo build --release --locked
.\target\release\syncle.exe
```

Keep Cargo and Tauri versions aligned. Update CHANGELOG.md and RELEASE.md before tagging. The Windows workflow tests and builds the executable, then publishes on a version tag or a manual main run with publishing enabled. Use only one release method.
