# Paprika streaming (fixed)

- Rust server at `stream-server` pushes synthetic protobuf `PriceUpdate`s over WS `/ws`.
- Flutter client connects and lists updates.

## Build locally
```bash
cargo build -p stream-server
(cd paprika_client && flutter pub get && flutter run -d windows) # or macos/ios/android
```

## GitHub Actions
See `.github/workflows/ci.yml`. It builds:
- server on Windows/macOS
- Flutter desktop (Windows/macOS), Android (debug-signed release), iOS (unsigned unless secrets are provided)

Env uses `GITHUB_TOKEN/ GH_TOKEN` to avoid rate limits.