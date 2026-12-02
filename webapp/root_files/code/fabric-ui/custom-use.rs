ui.heading("Mixer");
if meter(ui, &mut app.level, "Level").changed() {
    app.volume = app.level;
}
ui.label(&format!("Level: {:.0}%", app.level * 100.0));
