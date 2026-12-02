ui.toggle(&mut app.enabled, "Editing allowed");
ui.add_enabled(app.enabled, |ui| {
    ui.slider(&mut app.volume, 0.0..=1.0, "Volume");
    ui.button("Apply");
});
