#!/bin/bash
# $1 = TARGET_DIR
# $2 = YEAR_NUMBER
# $3 = DAY_NUMBER

RUST_FOLDER="./lang/rs"

# --- Ensure Cache Folder Exists ---
mkdir -p "./.cache/rust"

# --- Project Structure ---
mkdir -p "$1/src"
mkdir -p "$1/.cargo"

# --- Copy Templates ---
cp "$RUST_FOLDER/Cargo.toml" "$1/Cargo.toml"
cp "$RUST_FOLDER/config.toml" "$1/.cargo/config.toml"
cp "$RUST_FOLDER/main.rs" "$1/src/main.rs"
cp "$RUST_FOLDER/solution.rs" "$1/src/solution.rs"

# --- Hydrate Cargo.toml ---
sed "s/{{YEAR}}/$2/g" -i "$1/Cargo.toml"
sed "s/{{DAY}}/$3/g" -i "$1/Cargo.toml"

echo "[Rust Setup] Set up Rust project and linked it to cache."