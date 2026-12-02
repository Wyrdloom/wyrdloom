let (_, rect) = ui.frame(Color::rgb(0.10, 0.03, 0.20), 10.0, |ui| {
    ui.label("Any color, any padding");
});
ui.small(&format!("The frame is {:.0} points tall", rect.height()));
