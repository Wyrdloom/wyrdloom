for (i, name) in ["Low", "Medium", "High"].iter().enumerate() {
    if ui.radio(app.quality == i, name).clicked() {
        app.quality = i;
    }
}
