# NeoUltrUI architecture

NeoUltrUI separates the public widget API from the native window and rendering backend.

## Main layers

- App: stores window configuration and owns the blocking application event loop.
- UIContent: root UI object supplied to the application builder.
- AssetManager: retains widget handles in draw order.
- Widgets: cloneable handles backed by shared, single-threaded state.
- Renderer: converts the widget tree into an RGB frame.
- Platform: winit handles native window creation and operating-system events.

## Rendering backend

The initial backend is deliberately software-rendered:

1. winit creates the native window and receives pointer/window events.
2. cosmic-text shapes and rasterizes text using installed system fonts.
3. tiny-skia draws filled widget geometry into an RGBA pixmap.
4. softbuffer presents the finished pixels in the native window.

This is a portable baseline, not the final GPU backend. The renderer is isolated so a future wgpu backend can implement the same rendering boundary without changing application code.

## Widget lifecycle

Factories create handles such as Text, Button, and Panel. A widget becomes visible after it is registered with ui.AssetManager.add(widget). Handles are cloneable, so application code can keep a handle and update its properties after registration.

## Initial limitations

- The first release contains Text, Button, and Panel widgets.
- Layout is currently a small fixed-size linear layout calculator; automatic Flexbox/Grid layout is planned.
- Text uses system-installed fonts. Bundled font files are not included.
- The initial renderer is CPU-based and targets desktop windows.
- Accessibility semantics, editable text inputs, image decoding, GPU acceleration, and a full style/theme system are planned follow-up work.
