#!/bin/bash

# Run periodic-file-cleaner in a screen session

SESSION_NAME="assetcleanerinstall"

# Check if screen session already exists
if screen -list | grep -q "$SESSION_NAME"; then
    echo "Screen session '$SESSION_NAME' already exists."
    echo "To attach: screen -r $SESSION_NAME"
    echo "To kill: screen -X -S $SESSION_NAME quit"
    exit 1
fi

echo "Starting periodic-file-cleaner in screen session '$SESSION_NAME'..."
screen -dmS "$SESSION_NAME" ./periodic-file-cleaner

if [ $? -eq 0 ]; then
    echo "Started successfully!"
    echo "To attach to the session: screen -r $SESSION_NAME"
    echo "To detach: Press Ctrl+A then D"
    echo "To kill: screen -X -S $SESSION_NAME quit"
else
    echo "Failed to start screen session"
    exit 1
fi
