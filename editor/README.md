# Bias Editor

Bias Editor is the first AppleScript-like client for NuWM. It talks to the
per-user BiasIsntAppleScript socket and gives humans and automation the same
workspace control surface.

Example script:

```text
# workspace.bias
tell application "NuWM"
    get every window
end tell
```

Supported verbs include `focus`, `move`, `resize`, `minimize`, `maximize`, and
`close` for managed windows. Type `dictionary` at the prompt to see the
current vocabulary.

Run it inside the nested session:

```sh
cargo run --manifest-path editor/Cargo.toml
```

Then at the `bias>` prompt:

```text
run editor/examples/workspace.bias
```
