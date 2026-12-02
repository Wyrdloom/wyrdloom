ui.flow("tools", 220.0, |ui| {
    for (i, name) in ["Sun", "Sky", "Fog", "Water", "Wind", "Rain"].iter().enumerate() {
        ui.panel(name, |ui| {
            for row in 0..=(i % 3) {
                ui.slider(&mut app.levels[row], 0.0..=1.0, ["Strength", "Height", "Speed"][row]);
            }
        });
    }
});
