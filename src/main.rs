// Versão desktop, usada só para testar a interface no computador.
// O app de verdade é o APK para Android (veja README.md).

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([412.0, 860.0])
            .with_title("Number Checker"),
        ..Default::default()
    };
    number_checker::run_native(options)
}
