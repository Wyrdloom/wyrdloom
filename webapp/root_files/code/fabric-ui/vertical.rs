ui.horizontal(|ui| {
    ui.image(app.logo, vec2(48.0, 48.0));
    ui.vertical(|ui| {
        ui.label("Ground");
        ui.small("128 tiles");
    });
    ui.vertical_sized(90.0, |ui| {
        ui.small_button("Open");
        ui.small_button("Rename");
    });
});
