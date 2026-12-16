# Privacy in Look at the Hand

Look at the Hand runs on your desktop. You can use the pointer, shortcuts and settings offline, without an account. There are no ads, trackers, analytics or remote crash reports.

## What the app uses

- The app reads the pointer position and mouse button events to draw the glove and effects. It registers your selected keyboard shortcuts. It keeps no mouse history, keystroke log, screen recording or clipboard contents.
- The current presentation stays in your presentation software. The overlay contains the glove and highlights. If you share your whole display, other participants may see what is on it, including the overlay.
- Preferences are saved in a local `settings.json` file. A lock file and a short local request allow a second launch to reopen the panel. Enabling launch at login creates or enables a local startup entry. Windows manages the startup task for MSIX installations.
- On Linux the overlay communicates locally with X11 or KDE Plasma. On Plasma it can use KWin scripts for pointer and click events.

## Connections

**Microsoft Store and test MSIX builds** have no in-app update check. Microsoft handles Store installation and updates under the [Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement).

**Direct downloads** contact GitHub only when you choose **Check for updates** or **Open Releases**. The first uses the installed GitHub CLI if available, then the GitHub API if needed. The CLI may use its own signed-in account. The second opens your browser. GitHub receives ordinary connection information such as your IP address and the requested repository. The app does not send your settings or pointer activity. See [GitHub's privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

## Control and removal

Disable launch at login and quit from the tray before uninstalling. To reset preferences remove the application’s `settings.json` while it is closed. Direct installs use the following locations.

| Platform | Default settings path |
| --- | --- |
| Windows | `%APPDATA%\LookTheHand\look-the-hand\config\settings.json` |
| macOS | `~/Library/Application Support/io.LookTheHand.look-the-hand/settings.json` |
| Linux | `$XDG_CONFIG_HOME/look-the-hand/settings.json` or `~/.config/look-the-hand/settings.json` |

For MSIX, Windows can redirect settings into per-package app data. Use Windows Settings to reset or remove the installed package. Previous direct installs can have separate settings.

For a private question, contact the maintainer through the distribution channel that supplied your copy. See [security reporting](SECURITY.md) for private vulnerability reports. Please leave personal screen contents and credentials out of support requests.
