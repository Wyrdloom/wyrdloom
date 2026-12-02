ui.checkbox(&mut app.snap, "Snap to grid");
ui.weak(if app.snap { "Models land on the grid." } else { "Models go where they're dropped." });
