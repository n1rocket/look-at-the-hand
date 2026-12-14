# Using Look the Hand

Launch the app before a presentation. Leave it paused while setting up. Click the yellow preview with either mouse button, or use one of the three play controls. These previews work without global shortcuts.

| Spanish control | What it does |
| --- | --- |
| Activar mano / Desactivar | Start or stop following the pointer. |
| Clic izquierdo / Clic derecho | Preview the rings or the violet brackets. |
| Atención | Give one spot six quick taps. The play control previews this in the panel. The shortcut marks the current desktop position. |
| Color de la varita | Choose red, green or blue. |
| Tamaño | Choose normal, large or extra large. |
| Área del efecto | Use **Punto** for a detail or **Zona amplia** for a wider area. |
| Ocultar | Cancel any animation and turn tracking off. |
| Acerca de | Show the version and credits. |
| Salir | Quit the app, remove the tray icon and release shortcuts. |

The shortcut modifier is **Ctrl + Alt** on Linux and Windows, **Control + Option** on macOS. Add **H** to toggle, **J** for attention or **K** to hide. Press **J** while paused to point once. The hand disappears when the animation ends. Attention never generates mouse events.

## Tray

Look for the yellow glove in the system tray or Mac menu bar. On Windows check the overflow area. Use **Mostrar panel** to reopen settings. The menu also allows toggling, pointing, hiding, viewing credits and quitting. When a host is present, closing the settings window leaves the shortcuts available.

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

Only color, size and effect area are saved in `settings.json`. Delete this file after quitting to restore the defaults.

| System | Preferences |
| --- | --- |
| Linux | `$XDG_CONFIG_HOME/look-the-hand/` or `~/.config/look-the-hand/` |
| Windows | `%APPDATA%\LookTheHand\look-the-hand\config\` |
| macOS | `~/Library/Application Support/io.LookTheHand.look-the-hand/` |

The app does not take screenshots, log keystrokes or keep a click history. On KDE it loads temporary KWin scripts for shortcuts and movement. When following the mouse it also creates three temporary, disabled-by-default effect packages under the user's `kwin/effects` data directory. One observes button transitions, the other two signal a left or right press. The app removes those packages when tracking stops or the app quits normally. A forced kill can leave temporary packages. After signing out of Plasma, inspect any leftover `lookthehand-*` directories there before removing them. The next launch unloads stale shortcut and motion scripts.

The app needs no account. Opening the link inside the Slint attribution widget uses your browser.
