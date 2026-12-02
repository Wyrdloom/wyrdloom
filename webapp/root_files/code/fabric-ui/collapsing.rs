ui.collapsing("Open at first", true, |ui| {
    ui.label("Its open state is kept from frame to frame.");
});
let section = ui.collapsing("Closed at first", false, |ui| {
    ui.label("Hidden until it's opened.");
});
if section.open {
    ui.weak("The second section is open.");
}
