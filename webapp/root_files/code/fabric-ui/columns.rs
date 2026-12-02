ui.columns(3, |i, ui| {
    ui.label(["Models", "Maps", "Sounds"][i]);
    ui.small(["128 files", "12 files", "64 files"][i]);
    ui.button("Open");
});
