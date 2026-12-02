ui.heading("Lighting");
ui.tabs(&mut app.tab, &["Sun", "Sky", "Fog"]);
ui.panel("Sun", |ui| {
    ui.checkbox(&mut app.enabled, "Enabled");
    ui.toggle(&mut app.shadows, "Shadows");
    ui.slider(&mut app.strength, 0.0..=10.0, "Strength");
    ui.drag_value(&mut app.angle, 0.5, Some(0.0..=90.0), "Angle");
    ui.color_edit(&mut app.tint, "Color");
});
ui.panel("Quality", |ui| {
    ui.combo("Preset", &mut app.preset, &["Low", "Medium", "High", "Ultra"]);
    ui.segmented(&mut app.tool, &["Fast", "Balanced", "Best"]);
    ui.horizontal(|ui| {
        if ui.button("Apply").clicked() {
            app.clicks += 1;
        }
        let danger = ui.theme().danger;
        ui.button_with("Reset", &danger, None);
    });
});
