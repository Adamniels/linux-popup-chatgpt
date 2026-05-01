# ai-popup

Small **Tauri + React + TypeScript** floating chat window for **Fedora + Hyprland**, similar in spirit to a quick-chat popup. Messages are sent to **OpenAI** from the Rust backend (your API key never touches the webview).

## Fedora dependencies

Install Rust (if needed):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Install Tauri Linux packages. On **Fedora 43**, WebKit is **`webkit2gtk4.1-devel`** (not `webkit2gtk4.0-devel`, which may be missing). You also need **GLib/GTK -devel** packages so `pkg-config` can find `glib-2.0.pc` and friends:

```bash
sudo dnf install \
  pkgconf-pkg-config \
  glib2-devel \
  gtk3-devel \
  webkit2gtk4.1-devel \
  libappindicator-gtk3-devel \
  librsvg2-devel \
  openssl-devel \
  gcc gcc-c++ cmake make
```

If the build still says a `.pc` file is missing, the fix is almost always “install the matching `-devel` RPM”, not setting `PKG_CONFIG_PATH` for a default `/usr` install.

See also: [Tauri prerequisites (Linux)](https://tauri.app/start/prerequisites/).

## API key

On startup the app loads **`~/ai-popup/.env`** (i.e. `$HOME/ai-popup/.env`) if that file exists. Put secrets there so Hyprland can run `ai-popup` without exporting keys in the compositor config:

```bash
mkdir -p ~/ai-popup
printf '%s\n' 'OPENAI_API_KEY=sk-...' 'OPENAI_MODEL=gpt-4o-mini' > ~/ai-popup/.env
chmod 600 ~/ai-popup/.env
```

Values in that file **override** the same variables already set in the process environment, so the file is the source of truth when both exist.

Optional: **`OPENAI_MODEL`** (default: `gpt-4o-mini`). The app header shows the resolved model name (same value used for API calls).

You can still use plain exports instead of (or before) the file if you prefer:

```bash
export OPENAI_API_KEY="sk-..."
export OPENAI_MODEL="gpt-4o-mini"
```

## Run (development)

From the project root:

```bash
npm install
npm run tauri dev
```

With a one-off key in the same terminal:

```bash
OPENAI_API_KEY="sk-..." npm run tauri dev
```

## Build (release binary)

```bash
npm run tauri build
```

The binary is under `src-tauri/target/release/ai-popup`. Copy it somewhere on your **`PATH`** (for example `~/.local/bin/ai-popup`) so Hyprland and scripts can run `ai-popup`.

## Hyprland: window class vs `ai-popup`

Tauri’s `windowClassname` option is **Windows-only**. On Linux, Hyprland’s `class` / `initialClass` usually comes from the **GTK application ID** (when enabled) or other toolkit defaults—not from `productName`.

This project sets:

- `identifier`: `com.ai.popup`
- `app.enableGTKAppId`: `true` (uses that identifier as the GTK app ID on GTK-based builds)

**You should confirm the value on your machine:**

```bash
npm run tauri dev
# In another terminal:
hyprctl clients -j | jq '.[] | select(.title == "AI Popup") | {class, initialClass, title}'
```

Use whatever `class` (or `initialClass`) you see in your **`windowrulev2`** matchers and in the toggle script below. It may look like `com.ai.popup` rather than literally `ai-popup`.

If you need a stable fallback, you can also match on **`title:^(AI Popup)$`** (see [Hyprland window rules](https://wiki.hypr.land/Configuring/Window-Rules/)).

## Hyprland config (example)

Replace `CLASS` with the `class` string from `hyprctl` (e.g. `com.ai.popup` or your actual value).

```ini
windowrulev2 = float, class:^(CLASS)$
windowrulev2 = center, class:^(CLASS)$
windowrulev2 = size 850 650, class:^(CLASS)$
windowrulev2 = pin, class:^(CLASS)$
```

## Hyprland keybind + toggle script

Example bind (runs a script that toggles focus/visibility):

```ini
bind = ALT, SPACE, exec, ~/.config/hypr/scripts/toggle-ai-popup.sh
```

Create `~/.config/hypr/scripts/toggle-ai-popup.sh` (and `chmod +x` it). **Replace `CLASS`** with your real class from `hyprctl`:

```bash
#!/usr/bin/env bash
CLASS='CLASS'

if hyprctl clients -j | jq -e --arg c "$CLASS" '.[] | select(.class == $c)' >/dev/null 2>&1; then
  hyprctl dispatch closewindow "class:$CLASS"
else
  ai-popup
fi
```

Ensure `ai-popup` is on your **`PATH`**, or use the full path to the release binary.

## Usage

- **Enter**: send  
- **Shift+Enter**: newline in the input  
- **Esc**: hide the window (Tauri `hide`; process keeps running until closed from outside)  
- **Clear**: reset the conversation in the UI  

## Project layout

- `src/` — React UI  
- `src-tauri/` — Tauri config and Rust (`send_chat` command, OpenAI HTTP call)  

## Limitations / follow-ups

- No streaming replies yet (single response when the request finishes).  
- No Claude / local models yet (easy to add another command or provider next to `send_chat`).  
- No “insert selection” or long-term memory yet.  
- Window identification on Linux is compositor-specific; always verify with `hyprctl clients`.
