let theme = ui.theme().clone();
ui.horizontal(|ui| {
    ui.button_with("Normal", &theme.button, None);
    ui.button_with("Switched on", &theme.button_on, None);
    ui.button_with("Delete", &theme.danger, None);
});
let gold = ButtonStyle::from_color(Color::rgb(0.45, 0.28, 0.03), Color::WHITE);
ui.button_with("Your own style, as wide as the row", &gold, Some(f32::INFINITY));
