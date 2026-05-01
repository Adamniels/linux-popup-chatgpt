#!/usr/bin/env bash
# Copy to ~/.config/hypr/scripts/toggle-ai-popup.sh and chmod +x.
# Set CLASS to the value from: hyprctl clients -j | jq '.[] | select(.title=="AI Popup")'

CLASS='com.ai.popup'

if hyprctl clients -j | jq -e --arg c "$CLASS" '.[] | select(.class == $c)' >/dev/null 2>&1; then
  hyprctl dispatch closewindow "class:$CLASS"
else
  ai-popup
fi
