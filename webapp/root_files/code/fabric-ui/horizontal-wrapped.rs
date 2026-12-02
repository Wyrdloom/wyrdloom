ui.horizontal_wrapped(|ui| {
    for word in ["grass", "sand", "stone", "snow", "water", "lava", "marsh", "basalt", "cloud", "ice"] {
        ui.small_button(word);
    }
});
