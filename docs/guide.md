# Using Look at the Hand

Launch the app before a presentation. Leave it paused while setting up. Click the yellow preview with either mouse button, or use one of the three play controls. These previews work without global shortcuts.

## Settings

Open **Settings** from the panel or tray. Changes are saved as you make them.

| Control | Behavior |
| --- | --- |
| Language | System follows the operating system on launch. English is the fallback. Choose English, Español, Français, Deutsch, Italiano or Português to override it. |
| Theme | Follow the system, or choose Light or Dark. The yellow preview keeps the same colors on both themes. |
| Shortcuts | Choose the action, select a modifier pair and a letter from A to Z, then save. **Reset shortcuts** restores the three defaults. Editing shortcuts pauses the pointer. |
| Effects | Toggle left click, right click and attention independently. The panel still lets you preview all three. If attention is off, the shortcut has no effect. |
| Reduce motion | Use stationary rings, brackets and a star instead of ripples, rotation and tapping. |
| Launch at login | Add or remove a login entry for the current user. This is off by default. |
| Start in the tray | Hide the panel on launch when the desktop and tray are available. Launch the app again or use **Show panel** to reopen it. |

**Enable hand** starts tracking. Choose red, green or blue, one of three sizes and either a precise point or a wider area. The default shortcut modifier is **Ctrl + Alt** on Linux and Windows and **Control + Option** on macOS. Add **H** to toggle, **J** for attention or **K** to hide. Press **J** while paused to point once. The hand disappears when the animation ends. Attention never generates mouse events.

## Updates

Microsoft Store installations receive updates through the Store. For a test MSIX, follow the [preview guide](windows-store.md) to switch builds. Both packaged editions omit the GitHub update controls.

**About → Check for updates** asks GitHub for the latest stable version. A signed-in installation of GitHub CLI can read restricted releases. If that check fails, the app tries the public GitHub API using curl. **Open Releases** opens GitHub in your browser. The app does not download or run an installer on its own.

## Tray

Look for the yellow glove in the system tray or Mac menu bar. On Windows check the overflow area. Use **Show panel** to reopen settings. The menu also allows toggling, pointing, hiding, viewing credits and quitting. When a host is present, closing the settings window leaves the shortcuts available.

On Linux, use a StatusNotifier or AppIndicator host. An XEmbed-only tray cannot show this icon. Start the app after the desktop panel is ready. Without a compatible host at startup, keep the panel minimized.

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Only the preview works | On Linux check `echo "$XDG_SESSION_TYPE"`. The overlay supports X11 and Plasma 6 Wayland. On other Wayland desktops use an X11 or Plasma session. |
| The hand follows but clicks have no effect | Enable tracking first. On KDE the compositor must support scripted effects and button notifications. If you launched immediately after signing in, wait for the desktop to finish loading and toggle tracking again. |
| Shortcut unavailable | Check conflicting global shortcuts and close other copies of the app. Use the panel or tray while resolving conflicts. KDE may retain key assignments in System Settings. |
| The hand is missing from a recording | Share the whole monitor. Exclusive full-screen apps, protected surfaces and window-only capture may omit overlays. |
| There is no tray icon | Check the host, overflow area and app indicator settings. The panel still works without a tray. |

## Local data

Versions through 0.2.0 used the name **Look the Hand**. The app keeps the same configuration directories, login identifiers and keyboard shortcut IDs so upgrades retain your settings.

The panel saves preferences and shortcut assignments in `settings.json`. A lock file and a temporary request file in the same folder coordinate launches. To reset the app, switch off **Launch at login**, quit, then delete `settings.json`.

Login entries live in `$XDG_CONFIG_HOME/autostart/io.lookthehand.desktop` (usually under `~/.config`), the Windows user Run registry key under `LookTheHand`, or `~/Library/LaunchAgents/io.lookthehand.app.plist`. Disable login launch before moving or uninstalling a portable copy.

| System | Preferences |
| --- | --- |
| Linux | `$XDG_CONFIG_HOME/look-the-hand/` or `~/.config/look-the-hand/` |
| Windows | `%APPDATA%\LookTheHand\look-the-hand\config\` |
| macOS | `~/Library/Application Support/io.LookTheHand.look-the-hand/` |

The app does not take screenshots, log keystrokes or keep a click history. On KDE it loads temporary KWin scripts for shortcuts and movement. When following the mouse it also creates three temporary, disabled-by-default effect packages under the user's `kwin/effects` data directory. One observes button transitions, the other two signal a left or right press. The app removes those packages when tracking stops or the app quits normally. A forced kill can leave temporary packages. After signing out of Plasma, inspect any leftover `lookthehand-*` directories there before removing them. The next launch unloads stale shortcut and motion scripts.

The app needs no account. Opening the link inside the Slint attribution widget uses your browser.
