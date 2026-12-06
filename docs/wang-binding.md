# Wang binding contract (planned)

`wangui` ships the Rust API now. The Wang binding is a separate host layer so
the Wang core keeps zero window/GPU dependencies.

## Target shape

The host exposes `wangui.*` builtins or an extern bridge:

| Wang call | Rust call |
|---|---|
| `wangui.run(title, width, height, frame_fn)` | `wangui::run` |
| `wangui.text(frame, x, y, text, color)` | `Ui::text` |
| `wangui.rect(frame, x, y, w, h, color)` | `Ui::rect` |
| `wangui.button(frame, x, y, w, h, label)` | `Ui::button` |
| `wangui.clear(frame, color)` | `Ui::clear` |

`frame` is an opaque host handle valid only inside the current frame. It must
never be stored in a global or sent across threads.

## Binding rules

1. The window loop runs on the main thread; the Wang VM is called from that
   thread once per frame.
2. A frame handle is invalid after the callback returns; late use must be an
   explicit error, not a use-after-free.
3. Wang `hot var` state survives hot reload; per-frame handles do not.
4. Input is polled, not callback-based, matching `Ui::button`'s return value.
5. AOT and interpreter must produce the same UI event sequence for the same
   input script once AOT support lands.
6. Mobile surfaces (iOS `UIView` / Android `Surface`) are a later backend; the
   API must not assume a desktop window.

## Why not embed this in wang-core

The core language must stay small enough to ship as a single binary and run on
servers. Linking a window system into every Wang server would violate that
constraint. The binding is opt-in.
