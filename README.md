<h1 align="center">🌃 Cyberdeck</h1>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-18181B?style=for-the-badge&logo=rust&logoColor=F97316" alt="Rust" />
  <img src="https://img.shields.io/badge/JSON-F59E0B?style=for-the-badge&logo=json&logoColor=white" alt="Serde JSON" />
</p>

<p align="center">
  <img src="src/assets/logo.png" alt="Cyberdeck logo" />
</p>

## 📖 Overview
A universal CLI mod manager designed for games that install mods by copying files into the game directory.

Originally written in Python, it has been rewritten in Rust for better efficiency.

## 📦 Requirements
- Windows 10 or 11

## ⚙️ Installation
### Option 1: Prebuilt binary
Download `cyberdeck-win64.zip` from the Releases page, extract it and place the folder where you want it to be.
Then, run the .exe file in the folder.

### Option 2: Build from source
1. Install [Rust](https://www.rust-lang.org/tools/install) (with the MSVC toolchain on Windows).
2. Clone the repository:
   ```powershell
   git clone https://github.com/Aurele879/Cyberdeck
   cd Cyberdeck
   ```
3. Ensure `src/assets/logo.ico` exists (convert from `src/assets/logo.png` if needed) so the Windows icon can be embedded by `build.rs`.
4. Build the release executable:
   ```powershell
   cargo build --release
   ```
5. The compiled binary will be located at `target\release\Cyberdeck.exe`.

## 🚀 Usage
1. On first launch, enter the path to your target game folder (quotes around the path are automatically stripped, and the path is verified). It is saved to `path.txt`.
   - On subsequent launches, enter `y` (or `Y`) if you want to change the configured game folder.
2. Use one of the commands from the main menu:
   - `list` — Display all installed mods tracked in `tree/`.
   - `install` — Type `open` to select a `.zip` mod archive via the file picker. A JSON manifest is saved in `tree/`, and the archive is extracted into the game folder.
   - `rm` — Remove an installed mod by entering its name or its number from the list (or leave blank to return to the menu).
3. Press `Ctrl+C` or close the terminal window to exit.
