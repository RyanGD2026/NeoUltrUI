use neoultrui::prelude::*;

#[test]
fn argb_color_round_trips() {
    let color = Color::from_argb(0x80402010);
    assert_eq!(color.r, 0x40);
    assert_eq!(color.g, 0x20);
    assert_eq!(color.b, 0x10);
    assert_eq!(color.a, 0x80);
    assert_eq!(color.to_argb(), 0x80402010);
}

#[test]
fn rectangle_contains_inside_points() {
    let rect = Rect::new(10.0, 20.0, 100.0, 50.0);
    assert!(rect.contains(Point::new(20.0, 30.0)));
    assert!(!rect.contains(Point::new(0.0, 0.0)));
}

#[test]
fn vertical_layout_places_items_in_order() {
    let layout = LinearLayout::vertical(8.0).with_padding(4.0);
    let rects = layout.arrange(
        Point::new(10.0, 20.0),
        &[Size::new(50.0, 20.0), Size::new(60.0, 30.0)],
    );
    assert_eq!(rects[0], Rect::new(14.0, 24.0, 50.0, 20.0));
    assert_eq!(rects[1], Rect::new(14.0, 52.0, 60.0, 30.0));
}

#[test]
fn asset_manager_registers_widgets() {
    let ui = UIContent::new();
    let text = ui.Text.new("test");
    ui.AssetManager.add(text);
    assert_eq!(ui.AssetManager.len(), 1);
}
