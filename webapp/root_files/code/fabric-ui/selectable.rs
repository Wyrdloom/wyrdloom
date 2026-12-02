ui.horizontal(|ui| {
    for (i, name) in ["Move", "Rotate", "Scale"].iter().enumerate() {
        if ui.selectable(app.tool == i, name).clicked() {
            app.tool = i;
        }
    }
});
