# Development

## Install Dependencies

```bash
pnpm install
```

- Start frontend dev server only:

```bash
pnpm dev
```

- Start Tauri desktop app in development mode (will auto-start frontend):

```bash
pnpm tauri:dev
```

## Build

- Build frontend for production (runs TypeScript check before Vite build, does not modify app version):

```bash
pnpm build
```

- Preview the production frontend build locally:

```bash
pnpm preview
```

## Version Management

Set and sync app version across all version files with one command:

```bash
pnpm version:set 0.1.9
```

This updates:

- `package.json`
- `src-tauri/Cargo.toml`
- `src-tauri/tauri.conf.json`
- `src/version.ts`

## Runtime Binaries for Local Development

Download `yt-dlp` and `ffmpeg` from official upstream release channels for the current OS/arch, and place them into the matching `src-tauri/bin/<platform>` directory:

```bash
pnpm binaries:fetch
```

Notes:

- The command auto-detects current platform and only downloads binaries for that platform.
- Current supported targets: `macOS (arm64/x64)`, `Linux x64`, `Windows x64`.

## Package Release Build

Run the following command to generate release installers:

```bash
pnpm tauri:build
```

Notes:

- This command first runs `beforeBuildCommand` (currently `pnpm build`), then performs Tauri packaging.
- Build artifacts are located in `src-tauri/target/release/bundle/` (subdirectories differ by platform, e.g. `.dmg` on macOS, installer packages on Windows).
- Required binaries for release (such as `yt-dlp` and `ffmpeg`) must be prepared per platform under `src-tauri/bin/`. See `BINARY_SETUP.md` for details.

## Icon Generation

The project provides a script that auto-generates all required Tauri icon sizes from the master file `src-tauri/icons/icon-master.svg` (including `png`, `ico`, `icns`, `ios`, `android`, etc.).

### One-Command Generation (Recommended)

```bash
pnpm icons:generate
```

### Run Script Directly (Custom input/output)

```bash
bash scripts/generate-icons.sh [input file] [output dir]
```

Example:

```bash
bash scripts/generate-icons.sh src-tauri/icons/icon-master.svg src-tauri/icons
```
