ui.tabs(&mut app.tab, &["Scene", "Models", "Sounds"]);
ui.label(match app.tab {
    0 => "The scene's settings",
    1 => "The models in the project",
    _ => "The sounds in the project",
});
