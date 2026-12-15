# NuWM Script Editor

This is the first AppleScript-like client for NuWM. It talks to the compositor's
per-user JSON-RPC socket and gives humans and automation the same control surface.

Example script:

```text
# desktop-demo.nuwm
describe
list
workspace 1
list
```

Run it inside the nested session with `cargo run --manifest-path editor/Cargo.toml`.
