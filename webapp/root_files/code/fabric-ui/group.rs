ui.group(|ui| {
    ui.label("Brush");
    ui.slider(&mut app.strength, 0.0..=10.0, "Size");
});
