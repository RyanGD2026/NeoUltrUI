use neoultrui::prelude::*;

fn main() -> Result<(), NeoUltrUIError> {
    let mut app = App::new();
    app.title("NeoUltrUI minimal example");
    app.dimension("640x400");
    app.run(|ui| {
        let text = ui.Text.new("It works!");
        text.set(|text| {
            text.set_font(Fonts::SYSTEM);
            text.size(24.0);
            text.color(0xFF20242C);
        });
        ui.AssetManager.add(text);
    })
}
