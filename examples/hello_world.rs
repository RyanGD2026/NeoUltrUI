use neoultrui::prelude::*;

fn main() -> Result<(), NeoUltrUIError> {
    let mut app = App::new();
    app.title("NeoUltrUI - Hello World");
    app.dimension("900x560");
    app.frame_type(FrameType::NORMAL);

    app.run(|ui| {
        ui.background(0xFFF6F8FC);

        let text = ui.Text.new("Hello World!");
        text.set(|text| {
            text.set_font(Fonts::CASCADIA_CODE);
            text.size(30.0);
            text.color(0xFF172033);
            text.position(32.0, 28.0);
        });
        ui.AssetManager.add(text);

        let subtitle = ui.Text.new("A native GUI built with Rust and NeoUltrUI.");
        subtitle.set(|text| {
            text.set_font(Fonts::INTER);
            text.size(16.0);
            text.color(0xFF586174);
            text.position(34.0, 78.0);
        });
        ui.AssetManager.add(subtitle);

        let button = ui.Button.new("Click me");
        button.bounds(34.0, 126.0, 170.0, 44.0);
        button.on_click(|| println!("NeoUltrUI button clicked!"));
        ui.AssetManager.add(button);

        let panel = ui.Panel.new();
        panel.bounds(34.0, 194.0, 420.0, 180.0);
        panel.set(|style| style.background = Color::from_argb(0xFFE7ECF5));
        ui.AssetManager.add(panel);

        let panel_text = ui.Text.new("Widgets are registered with AssetManager.");
        panel_text.position(54.0, 218.0).size(15.0).color(0xFF273247);
        ui.AssetManager.add(panel_text);
    })
}
