#![cfg_attr(windows, windows_subsystem = "windows")]
//! En Windows esto evita la ventana de consola negra al abrir la app.
//! En macOS no tiene efecto (cfg_attr solo actúa al compilar para Windows).

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([420.0, 620.0])
            .with_resizable(false), // La ventana original no era redimensionable
        ..Default::default()
    };
    eframe::run_native(
        "Generador de Números Premios",
        options,
        Box::new(|cc| Ok(Box::new(numeros_premios::ui::GeneradorApp::new(cc)))),
    )
}