/// A meter of lit cells, set by clicking or dragging along it.
fn meter(ui: &mut Ui, value: &mut f32, text: &str) -> Response {
    let width = ui.available_width();
    let mut r = ui.allocate_response(vec2(width, 28.0), Sense::DRAG);
    if r.is_pointer_down {
        if let Some(p) = ui.pointer() {
            *value = ((p.x - r.rect.min.x) / r.rect.width()).clamp(0.0, 1.0);
            r.changed = true;
        }
    }
    if r.hovered {
        ui.set_cursor_icon(CursorIcon::PointingHand);
    }
    let theme = ui.theme().clone();
    ui.paint_rect(r.rect, theme.field_bg, theme.radius);
    let cells = 20;
    let gap = 2.0;
    let cell_width = (r.rect.width() - gap * (cells + 1) as f32) / cells as f32;
    let lit = (*value * cells as f32).round() as usize;
    for i in 0..cells {
        let x = r.rect.min.x + gap + i as f32 * (cell_width + gap);
        let cell = Rect::from_min_size(vec2(x, r.rect.min.y + gap), vec2(cell_width, r.rect.height() - gap * 2.0));
        let hue = 0.33 * (1.0 - i as f32 / cells as f32);
        let [red, green, blue] = hsv_to_rgb(hue, 0.85, if i < lit { 0.95 } else { 0.22 });
        ui.paint_rect(cell, Color::rgb(red, green, blue), 2.0);
    }
    let galley = ui.layout_text(text, theme.small_text_size, None);
    let at = r.rect.min + vec2(8.0, (r.rect.height() - galley.size.y) * 0.5);
    let backing = Rect::from_min_size(at - vec2(4.0, 1.0), galley.size + vec2(8.0, 2.0));
    ui.paint_rect(backing, Color::BLACK.alpha(0.7), 3.0);
    ui.paint_galley(at, &galley, Color::WHITE);
    r
}
