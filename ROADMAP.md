# Syncle roadmap

See the [changelog](CHANGELOG.md) for completed changes by date. Checked items below are implemented locally unless marked as published.

## Alpha.4 changes and remaining checks

- [x] Animate the upper arrow toward Receive and the lower arrow toward Send.
- [ ] Verify consent, actual taskbar behavior, wallpaper position and backup restore on two Windows accounts.
- [x] Select Windows preferences individually, compare destination values, skip unsupported preferences and back up changes.
- [x] Show unmatched registered desktop apps in a separate Manual setup view.

## Alpha.3 LAN changes

- [x] Allow pairing and reconnecting with no apps selected. Show **Send files** before connection and connect before opening the picker.
- [x] Remember the last peer, distinguish saved reconnects from code pairing during discovery and allow more time to find a receiver.
- [ ] Reproduce the reported reconnect failure on two PCs. Check saved peers across restarts, including duplicate display names, without deleting the pairing.
- [x] Support **Cancel transfer** on either PC. Discard the current temporary file, keep completed files and reuse the connection.
- [x] Compare encrypted loopback throughput with 512 KiB and 8 MiB control intervals. Use the larger interval for file transfers.
- [x] Display file speed in Mbps and estimate remaining time from remaining bytes and the last five seconds of active transfer.
- [ ] Repeat the 30 GB ZIP transfer on the original LAN. Compare the displayed speed, remaining time and actual completion time against the earlier 9–10 MiB/s result.
- [x] Give the active arrow a brief vibration before stretching it in the direction of transfer. Return it to rest on pause.

- [x] While a transfer is running, change **Send** to **Add to queue**. Let the sender queue another selection, including Windows preferences alone, without waiting for **New transfer**.
- [x] Show queued transfers and their approval status on both PCs. Let the recipient review each selection separately and exclude individual items while the current transfer continues.
- [x] When the current transfer finishes, start the next approved selection automatically. Keep unapproved selections pending for review.

## Transfer queue implemented locally

- [x] Clear completed apps from the sender's selection as the receiver confirms each success.

- [x] Show both PCs the current item, queued and completed items, overall progress, transfer speed and estimated time remaining. Support manual pause and resume.
- [x] Pause the queue on connection loss. After reconnecting, resume at the interrupted app. Check which installation and settings steps succeeded, retry the unfinished step from the beginning and skip completed work. Preserve the recipient's approval and exclusions.
- [x] Restart an interrupted file from byte zero and skip completed files.
- [x] Test disconnects during file transfer, installation and settings application. Verify that completed items stay complete and each remaining item runs once. Covered by loopback and simulated app steps. Physical tests are pending.

## Implemented locally for a future release

- [x] Preview each app on the destination before approval. Show whether it will be installed, is already installed, or will only receive settings. Let the recipient remove individual entries.
- [x] Save named profiles of selected apps and settings for reuse.
- [x] Show the connected PC's name, remember multiple paired PCs and let users forget each PC individually.
- [x] Retry failed items without repeating successful installations or settings changes.
- [x] List settings backups by date and app and let users restore selected settings.
- [x] Build support for transferring user-selected files between PCs. Let the recipient choose a destination folder and check required and available space before transfer. Skip verified complete files and restart interrupted files from zero.

## Theme implemented locally

Primary buttons and active tabs follow the Windows accent color. Label contrast adapts in both themes.

- [x] Use off-white and charcoal backgrounds with less blur and fewer gradients.
- [x] Show the connection status and paired PC name in the top bar. Open connection controls from the PC name.
- [x] Make app rows more compact, align icons and names, and mark apps that include settings instead of repeating the **App only** label.
- [x] Use the arrows from the Syncle logo in the transfer progress indicator.

## Animations implemented locally

- [x] Stretch the active arrow from its bend during acceleration.

Keep the current visual style. Prioritize the two navigation controls.

- [x] Slide the Windows accent highlight between **Send** and **Receive** and between **Local Network** and **USB**. Let it stretch slightly, then settle with a gentle spring over about 300 ms. Blend the label and icon colors during the transition.
- [x] Place the Syncle logo between **Send** and **Receive**. Keep both arrows still when idle. During app and file transfers, animate the upper arrow to the right when sending and the lower arrow to the left when receiving. Keep the other arrow still.
- [x] Give the moving arrow a slight pullback before it accelerates, with a short trail in the Windows accent color. Repeat while transferring, ease back into place on completion and briefly shake the logo on error.
- [x] Let buttons shrink slightly on press and spring back on release. Fade app row backgrounds as selection changes.
- [x] Pulse the status dot while connecting. Gently scale and fade dialogs into view. Blend colors when switching between light and dark themes.

## v0.1.0-alpha.3 local build

Checked items are implemented locally. The published baseline is [v0.1.0-alpha.2](CHANGELOG.md).

### Agreed changes

- [x] Hide all **Local only** entries. Remove the corresponding filter and counts. Keep native metadata available for matching transferable apps. If WinGet fails, explain why the list is empty.
- [x] Make the Windows app icon white while retaining the current arrow shape.

#### LAN pairing and connection

- [x] Let users pair two PCs with a six-digit code such as `482731` instead of entering an IP address and a long key.
- [x] Remember paired PCs across app restarts so subsequent transfers require no new code.
- [x] Show **Connected** or **Disconnected** in the app and let users disconnect and reconnect manually.
- [x] Preserve the security of encrypted LAN transfers when using the short pairing code and reconnecting paired PCs.

### Reported issues to investigate

- [x] Check why unwanted entries such as 28000, PawnIO, Calculator and Clipchamp appear. Determine which remain after hiding unmatched records. Verify package IDs before adding exclusions.
  - WinGet exported 37 IDs here, including `Microsoft.WindowsSDK.10.0.28000` and `namazso.PawnIO`. Both are now excluded by exact ID. Calculator and Clipchamp were absent from the export.
- [x] Keep initials visible until a valid icon loads.
- [ ] Reproduce the original broken icons in WebView2. All 54 sampled icons decoded on this machine.

### Open design questions

- Should Outlook, Visual Studio Community and other optional apps remain visible when WinGet can install them?
- Would categories improve the shorter list? No category scheme has been approved.
- The local white icon retains transparency. Should it use a contrasting background? Check visibility on both light and dark Windows surfaces.

### Verification before release

- [ ] Test multiple saved PCs and forgetting a peer across restarts. Interrupt a batch on two PCs, reconnect and verify that only the interrupted file restarts from zero. Check insufficient space and conflicting names.
- [ ] Confirm profile reuse, receiver exclusions, settings-only retries and selective backup restore with live apps. Check Windows accent changes while Syncle is open.

Local tests cover incorrect codes, DPAPI round trips, TCP disconnect, three consecutive loopback transfers before and after reconnect, and separate UI reviews with demo data. Physical two-PC checks remain pending.

- [ ] Check actual WinGet matches, duplicate handling, search, selection and the separate Windows preferences entry.
- [ ] Check both themes, saved preference, context menu and icon visibility.
- [ ] Test LAN and USB with two test PCs. Verify cancellation, approval, legacy file import, installation and settings backups.
- [ ] Send several LAN transfers in a row between the same paired PCs. Verify that each transfer gets its own destination review and no new pairing code is required. Repeat after a manual disconnect and reconnect and after restarting the app. Check the displayed connection status at each step.
- [x] Run the checks in [PROJECT.md](PROJECT.md). UI, inventory, thirteen Rust tests including the timing comparison and locked build passed locally. Physical and live checks above remain pending.
