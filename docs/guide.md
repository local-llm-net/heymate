# HeyMate user and developer guide

[Quick start](../README.md) · [Commands](#windows-desktop-controls) · [Windows builds](#building-the-windows-preview) · [Clipboard app](#cross-platform-clipboard-app)

## Native Windows preview

Run `HeyMateSetup.exe` on x64 Windows 10/11 with .NET Framework 4.8.
This unsigned preview installs for the current user. Setup checks offline
Whisper, Windows voices and OCR, offers to add missing English (US) language components
via Windows Update, and verifies a local chat before adding a Start menu shortcut.
Enable microphone access for desktop apps to use Talk.

Setup includes [Mullama](https://github.com/local-llm-net/mullama) 0.5.1 and
downloads [Qwen2.5 0.5B Instruct Q4_K_M](https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF)
(491 MB) if absent. Setup tests Vulkan acceleration when available and
retries on CPU if the check fails. The installed app starts its own authenticated loopback
server and shuts it down on exit. No background service is registered.
Quit HeyMate before running an upgrade. MSI-based builds appear in **Settings >
Apps > Installed apps**. Uninstalling leaves downloaded models and runtime caches
under `%LOCALAPPDATA%\HeyMate\Models`; delete that directory to remove them.
If you enabled memory, turn it off before uninstalling or delete
`%LOCALAPPDATA%\HeyMate\history.bin` afterward.
For earlier portable builds, remove the Start menu shortcut and
`%LOCALAPPDATA%\Programs\HeyMate` manually.

HeyMate opens above the taskbar at the bottom right of the primary work area.
**Ctrl + Alt + Space** switches between the full panel and compact button.
**X** hides the app in the notification area. Click the green waveform icon
or use the shortcut to reopen it. Right-click the icon or use the panel's
**⋮** menu for Talk, Stop, voice settings, a new chat or **Quit HeyMate**.
Collapsing or hiding the panel stops the current interaction.

**Talk** uses the bundled English Whisper Tiny Q5 model (32 MB) via
whisper.cpp. Choose **Higher accuracy (Whisper Base)** in the menu for the
larger 60 MB model. The microphone listens for one utterance, ending after a 400 ms pause
or 30 seconds. Press **Finish** to end it earlier or **Stop** to discard it.
Audio travels through memory to the local decoder. Use the menu to switch
to Windows dictation for the session if a desktop recognizer is installed.

### When a shortcut is unavailable

Windows gives a global shortcut to one program at a time. If another program already
uses one of HeyMate's shortcuts, HeyMate still starts, but that shortcut does nothing in it.

| Shortcut | What HeyMate shows | What to use instead |
| --- | --- | --- |
| **Ctrl + Alt + Space** (show or collapse) | The welcome screen, which you see before the first message, reads "Ctrl + Alt + Space unavailable". | Click the green tray icon, or right-click it and choose **Open HeyMate**, **Compact mode** or **Hide in tray**. |
| **Ctrl + Alt + .** (stop) | Nothing at startup. When you review a desktop command, the status reads "Use Stop to interrupt." instead of naming the shortcut. | Click **Stop** in the panel, press **Escape** while the panel has focus, or right-click the tray icon and choose **Stop**. |

If the tray icon is not visible, open the hidden icons with the arrow in the taskbar.

HeyMate asks for the shortcuts only when it starts. To get one back:

1. Close the other program, or change its shortcut.
2. Right-click the tray icon and choose **Quit HeyMate**. **X** only hides the app.
3. Start HeyMate again.

### Windows desktop controls

Send a supported command, check the target and steps, then choose **Run actions**.
This confirmation is required even in hands-free mode. **Stop** and the
global **Ctrl + Alt + .** shortcut cancel pending steps. Dispatched operations
cannot be undone. If the shortcut is unavailable, the panel shows a reminder
to use Stop. The tray menu includes a **Desktop commands** reference.

| Example | What happens |
| --- | --- |
| `Help me check Details then select Daily in this window` | Review inspection of the selected window, then approve each suggestion. HeyMate refreshes available controls between steps and stops after five actions at most. |
| `Run task check Details then select Daily in this window` | Approve inspection, then review up to five unique visible controls together. Only state changes (check, uncheck, expand, collapse, select) can run automatically. Each step checks the target, available action and resulting state. If anything fails, completed steps remain in effect. |
| `Switch to Example then check Details then select Daily` | Run a reviewed sequence of up to six supported control commands. A click pauses for review before continuing. |
| `Watch this window` | Refresh one visible text block about every three seconds for up to a minute. Stop ends capture. Losing focus, a title change or missing text ends the session. |
| `Watch this window and summarize changes` | Locally summarize newly visible lines between samples. Sampling pauses while the model answers. |
| `Create folder Notes in Documents` | Create one folder inside Desktop, Documents, Downloads or Pictures. |
| `Copy Documents\notes.txt to Desktop` | Copy or move a top-level `.txt` file up to 10 MB without replacing a destination. File contents are checked before and after. |
| `Rename Desktop\notes.txt to ideas.txt` | Rename a text file in place. |
| `List apps` → `Launch app Calculator` | Shows the Windows application catalog. Send a second command with an exact, unique name. Windows handles the launch. |
| `List windows` → `Maximize project notes` | Find a unique title fragment. Also supports `Minimize` and `Restore`. |
| `Open sound settings` | Opens a Windows Settings page. Other pages: display, Bluetooth, Wi-Fi, privacy, storage, notifications, accessibility and Windows Update. |
| `Switch to project notes then list controls` | Shows up to 60 visible, enabled control names exposed by the app. |
| `Check Show details` | Sets and checks the state. Also try `Uncheck`, `Select`, `Expand` or `Collapse` with an exact name. |
| `Open Calculator` | Launches Windows Calculator. Also supports Notepad, File Explorer and Paint when installed in the standard location. |
| `Switch to project notes` | Focuses a unique window whose title includes those words. |
| `Switch to project notes then scroll down` | Focuses and scrolls one accessible region. |
| `Click Next` | Invokes a single matching visible, enabled button, menu item or link. Check the result when the app gives no observable confirmation. |
| `Type hello` | Writes to an empty accessible field and checks the value. Password fields are excluded. |
| `Open Notepad and type hello` | Requests Notepad and writes only if an empty editor is identified. |
| `List Downloads` | Lists the first 50 entries. Documents, Pictures and Desktop are also supported. |
| `Open Documents\notes.txt` | Opens a text file in Notepad. Folder paths open in Explorer. |
| `Read my screen` | Takes one snapshot of the visible area of the reviewed window and extracts text with Windows OCR. Overlapping windows can appear in the capture. |
| `Summarize my screen` | Sends up to 4,000 characters of OCR text to the local model for a summary. |
| `Open Notepad, summarize what I'm looking at, and save it to my desktop` | Reads the reviewed window first, summarizes, creates a new timestamped text file, verifies its contents and opens it in Notepad. |

Commands are matched locally. Guided mode first tries visible labels. For unclear
matches it asks the local model to choose a number from the available controls.
The small model can be wrong. Check the operation, name and window before each
approval. Missing controls are looked up again up to three times before dispatch.
Dispatched operations are never automatically repeated. Unsupported requests go to chat. This preview has no general shell
execution or arbitrary mouse-coordinate control. Keep sensitive content off
screen during capture. Desktop may sync to a cloud drive according to Windows settings.

### Building the Windows preview

Requires Windows SDK, .NET Framework 4.8 and Rust with MSVC build tools.

```powershell
# Build the self-contained installer (model downloaded at install time).
.\apps\windows\build.ps1 -Release
.\target\release\HeyMateSetup.exe

# Alternatively, for development, start Mullama in a separate terminal:
mullama serve --model qwen2.5:0.5b
.\apps\windows\build.ps1
.\target\debug\HeyMate.exe
```

`HeyMateSetup.exe --verify` extracts the packaged application and performs a
live chat check with an already downloaded model without installing the app.
`--yes` allows unattended installation and model download; Windows language
changes still require an interactive run. Distribute the setup executable,
which performs the prerequisite checks, and its SHA-256 file together.

For a signed build pass `-Release -SigningThumbprint <certificate-thumbprint>`
to `build.ps1` on a Windows signing machine. The script signs and verifies the
app, Rust worker, MSI and bootstrapper. CI produces unsigned test artifacts.

### Preparing a preview

Update `apps/windows/VERSION` and the corresponding `docs/releases/<version>.md`.
After the release build and `--verify`, run `.\apps\windows\stage-release.ps1`.
It checks the MSI version and checksum, then stages the installer, SHA-256 file and
release notes under `target/releases/`. Run the **HeyMate desktop checks** workflow
on `main` with **Create a draft Windows prerelease** selected to prepare a GitHub
draft after tests. Pushing a matching `v<version>` tag also triggers draft
creation. Review signing and local-data exclusions before publishing.

Back up `.crail` before updating old source checkouts. The local configuration
and clipboard database are no longer tracked. Removing them from the release
tree does not remove earlier versions from Git history.

### Conversation and images

Click **Image** to extract text from a file using Windows OCR or **Clipboard**
to read a screenshot taken with Win + Shift + S. Only the editable draft
is populated; images are never sent to the model. Click **Talk** for one
utterance, review the transcript and press Enter. Enable **Hands-free** before clicking
**Talk** to send speech automatically above a confidence threshold and listen again after
each spoken reply. Uncertain results pause the conversation for review. When
Windows produces alternatives, select a different transcript above the draft.
Say “stop listening” during
your turn to end the session. Replies are spoken
sentence by sentence when the server supports streaming. **Stop** or Escape interrupts listening, waiting or playback.
**New chat** clears the transcript and history. The app sends up to six prior
turns to the local server. Optional **Remember last 6 chat turns on this PC**
saves these turns in `%LOCALAPPDATA%\HeyMate\history.bin` using Windows DPAPI.
Enabling it also saves existing chat context. Images and desktop results are
excluded unless you send their text as chat. New chat clears saved turns.
Turning memory off deletes the file; clear the session separately. The server may
have its own retention settings. The native preview has no cloud inference fallback.

Set `HEYMATE_MULLAMA_MODEL` and `HEYMATE_MULLAMA_PORT` before launching to
use an external local server instead of the managed one. Development defaults
are `qwen2.5-0.5b-instruct` and `8080`. The shared Rust client only connects to
`127.0.0.1`, bypasses proxies and refuses redirects. Keep `heymate-core.exe`
beside `HeyMate.exe`. The worker reads one JSON request from stdin
(`{"text":"Hello","history":[{"user":"Hi","assistant":"Hello"}]}`)
and writes a plain text reply, or an error with nonzero exit status.
With `--stream` it writes newline-delimited JSON messages containing `delta`,
then `reply` or `error`.

Run `cargo test --workspace` for the shared core and `.\apps\windows\smoke.ps1`
after a debug build to test two conversation turns, compact positioning,
single-instance activation and cancellation with a mock server. On an English
Windows machine run `.\apps\windows\test-native.ps1` in Windows PowerShell
5.1 to exercise speech and OCR without reading the microphone or clipboard.
For end-to-end review of a synthesized utterance, run
`.\apps\windows\smoke.ps1 -WithSpeech` after a debug build. This test checks
that the correct wording can be selected before anything reaches the server.
`test-native.ps1` uses the debug build for two Whisper transcriptions and
checks Windows OCR. Add `-WindowsDictation` to evaluate Windows dictation
instead; its top result must be correct for that test to pass.
The `test-package.ps1` install, repair and remove test requires a clean profile.
`test-controls.ps1` creates a temporary window and files on an interactive
desktop to verify focus, input, scrolling, OCR, button invocation and safety checks.
Run `test-guided.ps1` afterward to exercise the approval UI against the same
fixture and read its live text. Leave both windows unobstructed during the test.
### Native macOS and Linux clients

With Rust and a local Mullama server available, run `sh apps/build-native.sh`
at the repository root on the target OS. Start `mullama serve --model qwen2.5:0.5b`
in a terminal. These experimental clients share the Rust worker and require
the external server. They keep six turns in memory and support cancellation.

- macOS: install Xcode command line tools, then run `open target/HeyMate.app`.
  The AppKit client uses system speech synthesis. The bundle is unsigned.
- Linux: install Python 3, PyGObject, GTK4 and optionally `espeak-ng`
  (`python3-gi gir1.2-gtk-4.0 espeak-ng` on Ubuntu). Run
  `/usr/bin/python3 target/HeyMate-linux/heymate.py`.

Microphone transcription, the Windows tray, OCR and reviewed actions remain
specific to the Windows client. Prefer installed OS models per
capability, including Apple Foundation Models and Windows AI where available.
Windows AI language generation requires packaged identity and `systemAIModels`;
this unpackaged preview uses Mullama for generation. Reserve ONNX Runtime for
tasks without a suitable native implementation or when a custom model is needed.

## Cross-platform clipboard app

The Tauri app retains the existing `com.crail.app` identity, `.crail` data
directory and Crail account endpoints for compatibility. Its cloud settings
are separate from the Windows conversation preview.

> [!NOTE]
> **Early prototype (version 0.1.0).** The local provider supports Mullama text chat only.

## Features

- **Context copy (Alt+C).** Copies the selection and captures a screenshot and app context alongside it.
- **Smart paste (Alt+V).** A short press pastes an AI-suggested, context-aware result; a long press opens the AI toolbar.
- **Prompt templates.** Apply built-in prompt templates to clipboard content.
- **Multimodal AI providers.** OpenAI and Anthropic behind one interface, switchable at runtime, with your own API keys.
- **Local history and search.** SQLite storage of copy contexts and action logs, with FTS5 full-text search and vector embeddings for semantic matching.
- **Background processing.** A queue manager generates embeddings and runs context analysis off the UI thread.
- **Tray app.** Lives in the system tray with global shortcuts on macOS, Linux and Windows.

## Install

Build the clipboard app from source. The Windows companion installer is separate.

## Build from source

### Prerequisites

For all platforms:

1. **Node.js** 18 or later (required by Vite 6) - [nodejs.org](https://nodejs.org/)
2. **Rust** (latest stable) - [rustup.rs](https://rustup.rs/)

The Tauri CLI is installed by `npm install` (it is a dev dependency).

Platform-specific dependencies:

#### Linux (Ubuntu/Debian)
```bash
# System dependencies for GTK, WebKit, and other libraries
sudo apt update
sudo apt install -y \
    libgtk-3-dev \
    libwebkit2gtk-4.0-dev \
    libwebkit2gtk-4.1-dev \
    librsvg2-dev \
    libglib2.0-dev \
    libgdk-pixbuf2.0-dev \
    libcairo2-dev \
    libpango1.0-dev \
    libatk1.0-dev \
    libdbus-1-dev \
    libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev \
    pkg-config \
    build-essential \
    curl \
    wget \
    file \
    libssl-dev \
    libayatana-appindicator3-dev
```

For other Linux distributions:
- **Fedora/RHEL**: `sudo dnf install gtk3-devel webkit2gtk4.0-devel librsvg2-devel openssl-devel dbus-devel pkg-config`
- **Arch Linux**: `sudo pacman -S gtk3 webkit2gtk librsvg openssl dbus pkg-config`

#### macOS
```bash
# Install Xcode Command Line Tools
xcode-select --install

# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# The following frameworks should be available by default on macOS:
# - CoreGraphics
# - Foundation
# - AppKit
```

#### Windows
```powershell
# Install Visual Studio Build Tools or Visual Studio Community
# Download from: https://visualstudio.microsoft.com/downloads/

# Install WebView2 (usually pre-installed on Windows 11)
# Download from: https://developer.microsoft.com/en-us/microsoft-edge/webview2/

# Install Rust (if not already installed)
# Download from: https://rustup.rs/
```

### Build

```bash
# Install frontend dependencies (including the Tauri CLI)
npm install

# Run in development mode
npm run tauri dev

# Build the application bundle
npm run tauri build
```

On macOS, grant Screen Recording permission when prompted so context capture can take screenshots.

### Tests and checks

```bash
cd src-tauri
cargo test --lib     # database, queue manager, AI service, config and provider tests
cargo clippy
cd .. && npx tsc --noEmit
```

### Troubleshooting

#### Offline dictation

The native Windows preview uses the Windows default microphone and the bundled
English Whisper models unless you switch to Windows dictation from the **⋮**
menu. There is no separate device picker in HeyMate; choose the input in
**Settings > System > Sound > Input** and check **Settings > Privacy & security
> Microphone** has **Microphone access** and **Let desktop apps access your
microphone** turned on.

A quick synthetic check is to press **Talk** and say:

> "The quick brown fox jumps over the lazy dog."

Then compare the result with the message shown in the panel:

| What the panel shows | Likely cause | What to check |
| --- | --- | --- |
| `Microphone unavailable: <details>` | Windows could not open the microphone. | Confirm the device is enabled in Sound settings and allowed under Microphone privacy; close apps that hold the microphone exclusively; try again. |
| `Voice: No speech detected. Check the default microphone. Windows dictation is available in the menu.` | Too little sound reached the microphone, or it is muted/wrong. | Check the hardware mute switch and the input level meter in Sound settings; move closer and start speaking as soon as **Listening with Whisper…** appears. |
| `No speech detected.` | The recording ended silently or the utterance was outside the captured speech. | Speak immediately after pressing **Talk**, end with a short pause, or press **Finish** as soon as you finish the phrase. An utterance ends after a 400 ms pause or 30 seconds. |
| `Voice: Transcription timed out. Windows dictation is available in the menu.` | Local transcription took longer than 90 seconds. | Close heavy background apps and try the shorter **Fast Whisper** model first. |
| `Voice: Whisper failed. Run Setup to repair voice files. Windows dictation is available in the menu.` | The `Voice` folder or model is missing or damaged. | Rerun `HeyMateSetup.exe` without `--verify` to repair the voice files, and check antivirus quarantine. Setup bundles both English Whisper models, Tiny Q5 (32 MB) and **Higher accuracy (Whisper Base)** (60 MB), and checks both in a temporary copy. `--verify` checks the bundled files and exits before installation, so it can't repair missing voice files. |

The **⋮** menu switches between **Fast Whisper** (Tiny Q5, smaller and faster)
and **Higher accuracy (Whisper Base)** (larger and slower, better for names,
accents and noisy rooms). Its status line confirms the choice with `Whisper
Base selected` or `Fast Whisper selected`; **Use Windows dictation instead of
Whisper** switches to the Windows speech recognizer for the session and shows
`Windows dictation selected` or `Offline Whisper (English) selected`.

To report a problem, open the [test report
form](https://github.com/local-llm-net/heymate/issues/new?template=test_report.yml).
Use the synthetic phrase above and disposable windows, and leave out real
clipboard contents, chat history, API keys and personal screenshots. The steps
and table above carry no screenshots so screen readers can follow them as text.

**Linux: `glib-2.0` or similar system library not found**
```bash
# Make sure all GTK development packages are installed
sudo apt install libgtk-3-dev libglib2.0-dev libgobject-2.0-dev libgio-2.0-dev

# Set PKG_CONFIG_PATH if needed
export PKG_CONFIG_PATH=/usr/lib/x86_64-linux-gnu/pkgconfig:$PKG_CONFIG_PATH
```

**Linux: `dbus-1.pc` not found**
```bash
sudo apt install libdbus-1-dev pkg-config
```

**Linux: `libsoup-3.0` or `javascriptcoregtk-4.1` not found**
```bash
# Install additional WebKit dependencies
sudo apt install libsoup-3.0-dev libjavascriptcoregtk-4.1-dev libwebkit2gtk-4.1-dev
```

**macOS: Missing CoreGraphics or other system frameworks**
```bash
# Ensure Xcode Command Line Tools are installed
xcode-select --install

# If issues persist, install full Xcode from App Store
```

**Windows: Build tools not found**
- Install Visual Studio Community 2022 with "Desktop development with C++" workload
- Or install Visual Studio Build Tools 2022
- Ensure Windows SDK is installed

**General: Rust toolchain issues**
```bash
# Update Rust to latest stable
rustup update stable

# Ensure correct target is installed
rustup target add x86_64-unknown-linux-gnu  # Linux
rustup target add x86_64-apple-darwin       # macOS Intel
rustup target add aarch64-apple-darwin      # macOS Apple Silicon
rustup target add x86_64-pc-windows-msvc    # Windows
```

### Recommended IDE setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## Architecture

The backend uses a modular provider system (`src-tauri/src/providers/`) with a registry that selects implementations at runtime:

- **AI services**: OpenAI, Anthropic, and local Mullama text chat
- **Screenshot capture**: cross-platform capture via XCap (plus a mock for tests)
- **Text processing**: content analysis and entity extraction
- **Embeddings**: vector embeddings for semantic search
- **Queue management**: background task processing

| Path | Contents |
| --- | --- |
| `src/` | TypeScript/HTML frontend (main window and AI toolbar) |
| `src-tauri/src/lib.rs` | Tauri commands, global shortcuts, tray |
| `src-tauri/src/providers/` | Provider traits, implementations and registry |
| `src-tauri/src/ai_service.rs` | Multi-provider AI abstraction |
| `src-tauri/src/database.rs`, `migrations_simple.rs` | SQLite storage, FTS5, schema migrations |
| `src-tauri/src/queue_manager.rs` | Background processing pipeline |
| `src-tauri/src/config.rs`, `prompt_templates.rs` | Configuration and prompt templates |
| `src-tauri/src/api_client.rs` | Client for the Crail account API (bootstrap, login, update checks) |

See [CLAUDE.md](../CLAUDE.md) for a deeper architecture walkthrough.

## Contributing

Run `cargo test --workspace`, `cargo clippy` and `npx tsc --noEmit` before opening a PR.
