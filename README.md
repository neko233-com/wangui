# wangui

Cross-platform native UI and framebuffer for the [Wang](https://github.com/neko233-com/wang)
language, inspired by [mygo](https://github.com/egoist/mygo).

`wangui` keeps the part of mygo that matters for game tools and editors:

![wangui demo](docs/screenshot.png)

- **View is a function** called every frame; no retained widget tree to sync.
- **Persistent state stays in the caller**, not inside widgets.
- **Immediate-mode input**: `if ui.button(...) { ... }`.
- **One framebuffer API** that can be driven by Wang, Rust, or a future engine.
- **Native window** on Windows, macOS, Linux X11 and Wayland through `minifb`.

This is the first usable slice, not a full clone of mygo. Text, rectangles,
buttons and vertical stacks are implemented; layout, tables, code editors and a
wgpu backend are next.

## Run

```powershell
cargo run --example demo --release
```

`Esc` closes the window.

## API sketch

```rust
use wangui::{ACCENT, TEXT};

fn main() -> Result<(), minifb::Error> {
    let mut count = 0;
    wangui::run("counter", 640, 360, |ui| {
        ui.text(24, 24, "wangui", ACCENT);
        let mut col = ui.column(24, 64, 240);
        col.text(&format!("count = {count}"));
        if col.button("Increment") {
            count += 1;
        }
        ui.text(24, 320, "state lives in main, not in the UI tree", TEXT);
    })
}
```

## Wang binding direction

`wangui` is a separate repository on purpose. The Wang core stays small and
does not link a window system. The target binding (not implemented yet) is a
host callback invoked once per frame:

```text
wangui.run("counter", 640, 360, on_frame)

fn on_frame(frame) {
    // frame is a host handle, valid only inside this callback
    wangui.text(frame, 24, 24, "count = 0", 0x4f8cff)
    if wangui.button(frame, 24, 64, 160, 36, "Increment") {
        // mutate caller-owned state
    }
}
```

This repository currently ships the Rust API and demo; no Wang binding is
published. See [`docs/wang-binding.md`](docs/wang-binding.md).

## Status

| Area | Status |
|---|---|
| Native window + present | implemented |
| 32-bit framebuffer, rect, text, button | implemented |
| Vertical stack helper | implemented |
| Wang host binding | planned |
| Flex/grid layout, tables, inputs, code editor | planned |
| wgpu / WebGPU backend | planned |
| Mobile (iOS/Android) surface | planned |

## License

MIT
