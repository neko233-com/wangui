# AGENTS.md — wangui

`wangui` is a standalone native UI/framebuffer library. It is not part of the
Wang compiler and must stay usable from plain Rust.

## Commands

```powershell
cargo check --examples
cargo run --example demo --release
cargo build --release
```

`cargo fmt` / clippy are not gates yet; do not claim they pass.

## Rules

- Keep the public API immediate-mode: view closure per frame, state in caller.
- Do not add a retained widget tree or global app singleton.
- Do not add a window/GPU dependency to the Wang core; Wang integration goes
  through a host binding in this repository or a separate crate.
- `Ui` must not panic on out-of-bounds drawing; clamp rectangles.
- Non-ASCII text currently has no glyphs; document that limitation instead of
  silently drawing garbage.
- Mobile and wgpu backends are planned. Do not describe them as implemented.
- Add a demo or test for every new widget.

## Layout

- `src/lib.rs` — `Ui`, framebuffer, widgets, `run` loop.
- `examples/demo.rs` — visual smoke test.
- `docs/wang-binding.md` — target binding contract.
