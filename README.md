# claw_with_crond

claw_with_crond is a lightweight, cross-platform background automation and reminder tool built using **Rust** and **Tauri**. It consumes minimal system resources and stays hidden in the system tray, scanning for scheduled tasks and executing them with precise timing.

## ✨ Features

- **System Tray Integration**: Instead of taking up space on your taskbar, claw_with_crond runs quietly in the system tray background. Right-click the icon to control whether to show the "Console" or the "Reminder View".
- **Two-Tier Async Scheduling**:
    - *Macro Scheduler*: Wakes up twice a minute to scan tasks, keeping CPU usage effectively at zero.
    - *Micro Scheduler*: When a task approaches, precision timers spawn dynamically, dispatching down to the exact second.
- **Embedded Management Console**: Add, remove, and manage your scheduled tasks directly from the sleek UI. Real-time lists and one-click testing built right in.
- **Native OS Command Execution**: Support for executing underlying native commands! If your reminder text starts with `#cmd `, instead of showing you a popup, the application silently executes it as a background Windows command.
- **Aggressive Top-Level GUI Resurgence**: Overcomes native window focus stealing. When a reminder fires, the window applies an enforced OS top-level elevation magic trick to guarantee you don't miss it.
- **YAML Configuration**: All schedules are dynamically managed in an elegant `events.yaml` configuration file.

## 🚀 Usage Guide

### Defining Tasks

Tasks are managed in the `events.yaml` file located in the root of the project. You can edit this file manually, or use the **built-in visual Console** to manage them!

Example `events.yaml`:
```yaml
tasks:
  - time: 14:30:00
    message: 该去开周会了，别忘了带笔记本。
  - time: 23:10:00
    message: 下班时间到，活动一下颈椎！
  - time: 23:19:03
    message: '#cmd "echo helloworld"'
```

### The Magic of `#cmd`
If you want to run a script, start an external program, or shut down your PC, just prepend your task message with `#cmd `:
- Example: `#cmd msg * Hello from claw_with_crond`
- Example: `#cmd py automation.py`

### User Interface Tips
- Right-click the **System Tray Icon** to toggle between features.
- In the **Console View**, test your `#cmd` triggers natively without waiting for the timeout!
- Hit the **"明白"** button in the reminder popup to clear out the text immediately upon noticing it. (The text also automatically reverts after 60 seconds).

## 🛠️ Development Setup

Ensure you have Rust, Node.js, and the Tauri prerequisites installed on your system.

```bash
# Start the application in development mode
cargo tauri dev
```

To build standard executables for distribution:
```bash
cargo tauri build
```

## 🏗️ Architecture

- **Frontend**: Standard Web UI (HTML, CSS custom theming with native OS vibes, Vanilla JS)
- **Backend / Daemon**: Rust asynchronous Tokio loops managing threaded sleepers
- **IPC**: Tauri IPC bridges the Rust functionality directly to the local JS frontend 

Enjoy lightweight, uncompromising scheduling and automation on your desktop!
