#!/bin/bash

# --- Config ---
INPUT_FILE="input.txt"
EXAMPLE_FILE="example.txt"
MANUAL_FILE="manual.txt"

# --- Get Input ---
LANG_EXT=$1
YEAR_NUMBER=$2
DAY_NUMBER=$(printf "%02d" "$3")
LANG_DIR="./lang/$LANG_EXT"
TARGET_DIR="./$YEAR_NUMBER/day-$DAY_NUMBER-$LANG_EXT"

# --- Input Check ---
if [ "$#" -ne 3 ]; then
    echo "Usage: $0 <lang_ext> <year> <day>"
    exit 1
fi

echo "Starting setup for Day $YEAR_NUMBER/$DAY_NUMBER with a $LANG_EXT template..."

# --- Create Directory ---
mkdir "$TARGET_DIR"
if [ $? -ne 0 ]; then
    echo "Error: Could not create directory '$TARGET_DIR'."
    exit 1
fi
echo "Created directory (or it already existed): $TARGET_DIR"

# --- Run Language-Specific Setup ---
SETUP_SCRIPT="$LANG_DIR/setup_lang.sh"
if [ -f "$SETUP_SCRIPT" ]; then
    bash "$SETUP_SCRIPT" "$TARGET_DIR" "$YEAR_NUMBER" "$DAY_NUMBER"
fi

# --- Create Input Files ---
touch "$TARGET_DIR/$INPUT_FILE"
echo "Created empty file: $TARGET_DIR/$INPUT_FILE (for your full puzzle input)"
touch "$TARGET_DIR/$EXAMPLE_FILE"
echo "Created empty file: $TARGET_DIR/$EXAMPLE_FILE (for the example input)"
touch "$TARGET_DIR/$MANUAL_FILE"
echo "Created empty file: $TARGET_DIR/$MANUAL_FILE (for your manual input)"

echo
echo "Setup complete. Start coding in $TARGET_DIR/main.$LANG_EXT"