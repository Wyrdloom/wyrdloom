if ui.button("Save").clicked() {
    app.clicks += 1;
}
ui.label(&format!("Saved {} times", app.clicks));
