ui.panel("Brush", |ui| {
    ui.slider(&mut app.strength, 0.0..=10.0, "Size");
    ui.toggle(&mut app.shadows, "Pressure");
});
