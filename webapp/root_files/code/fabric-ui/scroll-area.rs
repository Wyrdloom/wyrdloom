ui.scroll_area("models", 200.0, |ui| {
    for i in 1..=40 {
        ui.label(&format!("Model {i}"));
    }
});
