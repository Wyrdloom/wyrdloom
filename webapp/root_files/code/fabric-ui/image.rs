ui.horizontal(|ui| {
    ui.image(app.logo, vec2(64.0, 64.0));
    ui.vertical(|ui| {
        ui.label("Any wgpu texture");
        ui.small("registered with UiRenderer::register_texture");
    });
});
