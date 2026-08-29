# Magpie

Magpie is a Tauri desktop application for secure file transfer on a local network. The project is currently implementing the M0 foundation: the desktop shell, typed frontend/Rust IPC, native file-drop validation, localization, and automated checks.

## Requirements

- Node.js 22 or newer
- pnpm 11.19.0
- Stable Rust toolchain with the `x86_64-pc-windows-msvc` target
- Visual Studio Build Tools with the Windows SDK
- Microsoft Edge WebView2 Runtime

## Development

```powershell
pnpm install
pnpm tauri dev
```

Run the frontend in browser-preview mode:

```powershell
pnpm dev
```

## Checks

```powershell
pnpm check
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --all-features -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --all-features
```

Or run the combined PowerShell script:

```powershell
./scripts/check.ps1
```

Enable the repository's pre-commit hook for this checkout:

```powershell
./scripts/setup-hooks.ps1
```

## Structure

- `src/api/`: the only frontend boundary for Tauri commands and events
- `src/components/`: application and shadcn/ui components
- `src/hooks/`: lifecycle-safe React integrations
- `src/i18n/`: user-visible Chinese and English copy
- `src/stores/`: domain Zustand stores
- `src-tauri/src/app/`: Rust application commands and models
