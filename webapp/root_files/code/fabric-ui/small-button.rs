ui.horizontal(|ui| {
    ui.label(&app.name);
    if ui.small_button("Rename").clicked() {
        app.name = format!("Layer {}", app.clicks + 2);
        app.clicks += 1;
    }
});
