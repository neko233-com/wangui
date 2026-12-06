use wangui::{ACCENT, BG, DANGER, MUTED, PANEL, SUCCESS, TEXT};

fn main() -> Result<(), minifb::Error> {
    let mut clicks = 0u32;
    let mut dark = false;
    wangui::run("wangui — native UI for Wang", 820, 520, |ui| {
        let bg = if dark { 0x0008_0a0c } else { BG };
        ui.clear(bg);
        ui.rect(0, 0, 820, 56, if dark { 0x0014_181c } else { PANEL });
        ui.text(24, 20, "wangui", TEXT);
        ui.muted(104, 22, "native UI · framebuffer · ready for Wang bindings");
        ui.rect(24, 80, 360, 400, if dark { 0x0014_181c } else { PANEL });
        ui.text(40, 96, "Immediate mode", ACCENT);
        ui.muted(40, 120, "View rebuilds every frame.");

        let mut col = ui.column(40, 156, 320);
        col.text(&format!("clicks = {clicks}"));
        col.text(if dark { "theme = dark" } else { "theme = light" });
        if col.button("Increment") {
            clicks += 1;
        }
        if col.button("Toggle theme") {
            dark = !dark;
        }
        if col.button("Reset") {
            clicks = 0;
        }
        col.gap(8);
        col.muted("Esc closes the window.");

        ui.rect(420, 80, 376, 400, if dark { 0x0014_181c } else { PANEL });
        ui.text(436, 96, "Framebuffer", SUCCESS);
        ui.muted(436, 120, "320 × 180 software surface");
        let x = 436;
        let y = 152;
        ui.rect(x, y, 344, 180, 0x0022_2a33);
        for i in 0..32 {
            let c = if i % 3 == 0 { ACCENT } else if i % 3 == 1 { SUCCESS } else { DANGER };
            ui.rect(x + 8 + i * 10, y + 8, 6, 40 + (i % 5) * 18, c);
        }
        ui.text(x + 8, y + 120, &format!("frame budget: 60 fps · clicks {clicks}"), TEXT);
        ui.rect(x + 8, y + 148, 120, 12, MUTED);
        ui.rect(x + 8, y + 148, 4 + clicks.min(120) as i32, 12, ACCENT);
        if clicks > 0 {
            ui.text(640, 460, &clicks.to_string(), ACCENT);
        }
    })
}
