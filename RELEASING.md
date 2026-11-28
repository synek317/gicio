# Releasing gicio

Bump the version in `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` and `package.json`, then push a
matching tag (`git tag v0.2.0 && git push origin v0.2.0`). The [Release](.github/workflows/release.yml)
workflow builds all platforms, publishes a GitHub release and updates `Formula/gicio.rb` for Homebrew.
