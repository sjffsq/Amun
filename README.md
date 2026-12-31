# Aume

[Chinese README](README.zh-CN.md)

Aume is a lightweight Windows utility that automatically hides the taskbar while a visible maximized or full-screen window is present. It restores the previous taskbar auto-hide setting when no such window remains. The taskbar stays visible while the pointer is over it and hides after the pointer leaves, following Windows behavior.

Right-click the Aume tray icon and check “Start with Windows” to launch Aume when the current user signs in. This setting is off by default and requires no administrator privileges. Uncheck it to disable startup. Keep the executable in the same location after enabling startup, or enable it again from its new location after moving it.

## v1.0.2

- Defers enabling auto-hide while the pointer is over the taskbar.
- Verifies that the taskbar retracts after the pointer leaves, with bounded recovery attempts if Explorer leaves it expanded.
- Keeps the English interface and the optional “Start with Windows” setting.

Download [Aume-v1.0.2.exe](https://github.com/sjffsq/Amun/releases/download/v1.0.2/Aume-v1.0.2.exe). Previous releases remain available.

## v1.0.1

- All menus and application messages are in English.
- Adds the optional “Start with Windows” tray setting.
- Includes the taskbar auto-hide fixes.

Download [Aume-v1.0.1.exe](https://github.com/sjffsq/Amun/releases/download/v1.0.1/Aume-v1.0.1.exe). The [v1.0.0 release](https://github.com/sjffsq/Amun/releases/tag/v1.0.0) remains available.
