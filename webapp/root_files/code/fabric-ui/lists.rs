let mut remove = None;
for (i, layer) in app.layers.iter_mut().enumerate() {
    // The layer's own id, so its widgets keep their state when the rows above it go
    ui.push_id(layer.id, |ui| {
        ui.horizontal(|ui| {
            ui.checkbox(&mut layer.visible, &layer.name);
            if ui.small_button("Remove").clicked() {
                remove = Some(i);
            }
        });
    });
}
if let Some(i) = remove {
    app.layers.remove(i);
}
if ui.button("Add layer").clicked() {
    app.layers.push(Layer { id: app.next_layer, name: format!("Layer {}", app.next_layer + 1), visible: true });
    app.next_layer += 1;
}
