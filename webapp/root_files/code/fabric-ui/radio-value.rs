ui.horizontal(|ui| {
    ui.radio_value(&mut app.quality, 0, "Low");
    ui.radio_value(&mut app.quality, 1, "Medium");
    ui.radio_value(&mut app.quality, 2, "High");
});
