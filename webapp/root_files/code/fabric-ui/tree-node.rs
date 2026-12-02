for (i, name) in ["Terrain", "Actors", "Lights"].iter().enumerate() {
    let row = ui.tree_node(i, name, app.selected == i, true, i == 0, |ui| {
        for j in 0..2 {
            let id = 10 + i * 10 + j;
            if ui.tree_node(id, &format!("{name} {}", j + 1), app.selected == id, false, false, |_| {}).clicked() {
                app.selected = id;
            }
        }
    });
    if row.clicked() {
        app.selected = i;
    }
}
