let r = ui.text_edit(&mut app.name, "Name");
if r.lost_focus {
    app.clicks += 1;
}
ui.text_edit(&mut app.search, "Search…");
ui.weak(&format!("Names entered: {}", app.clicks));
