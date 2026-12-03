//! Number Checker — conferência de números no estilo bingo.

mod platform;
pub mod state;

use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Vec2};
use state::{Checker, MAX_TOTAL, MIN_TOTAL};

// Cores
const GREEN: Color32 = Color32::from_rgb(46, 125, 50);
const GREEN_DARK: Color32 = Color32::from_rgb(27, 94, 32);
const RED: Color32 = Color32::from_rgb(198, 40, 40);
const CELL_IDLE: Color32 = Color32::from_rgb(236, 239, 241);
const CELL_IDLE_TEXT: Color32 = Color32::from_rgb(38, 50, 56);
const BLUE: Color32 = Color32::from_rgb(21, 101, 192);
const BG: Color32 = Color32::from_rgb(250, 250, 250);

// Margens de segurança nas bordas da tela (barra de status, cantos arredondados,
// barra de navegação).
const SAFE_TOP: i8 = 36;
const SAFE_BOTTOM: i8 = 24;
const SAFE_SIDE: i8 = 12;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Dialog {
    None,
    ConfirmReset,
    Report,
}

pub struct NumberCheckerApp {
    checker: Checker,
    dialog: Dialog,
    report: String,
    toast: Option<(String, f64)>,
}

impl NumberCheckerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_style(&cc.egui_ctx);
        let checker = platform::load_state()
            .map(|s| Checker::deserialize(&s))
            .unwrap_or_default();
        Self {
            checker,
            dialog: Dialog::None,
            report: String::new(),
            toast: None,
        }
    }

    fn save(&self) {
        platform::save_state(&self.checker.serialize());
    }

    fn show_toast(&mut self, ctx: &egui::Context, msg: &str) {
        let now = ctx.input(|i| i.time);
        self.toast = Some((msg.to_owned(), now + 2.0));
    }

    fn change_total(&mut self, delta: i64) {
        let new = (self.checker.total() as i64 + delta).clamp(MIN_TOTAL as i64, MAX_TOTAL as i64);
        if new as u32 != self.checker.total() {
            self.checker.set_total(new as u32);
            self.save();
        }
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        let marked = self.checker.marked_count();
        let total = self.checker.total();
        let missing = self.checker.missing_count();

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Number Checker")
                    .size(24.0)
                    .strong()
                    .color(BLUE),
            );
        });
        ui.add_space(6.0);

        // Contador
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Marcados: {marked} / {total}"))
                    .size(20.0)
                    .strong(),
            );
            ui.add_space(12.0);
            let (txt, color) = if missing == 0 {
                ("Completo!".to_owned(), GREEN)
            } else {
                (format!("Faltam: {missing}"), RED)
            };
            ui.label(RichText::new(txt).size(20.0).strong().color(color));
        });
        let fraction = if total > 0 {
            marked as f32 / total as f32
        } else {
            0.0
        };
        ui.add(
            egui::ProgressBar::new(fraction)
                .desired_height(8.0)
                .fill(GREEN)
                .corner_radius(CornerRadius::same(4)),
        );
        ui.add_space(8.0);

        // Ações
        ui.horizontal(|ui| {
            let size = Vec2::new(150.0, 42.0);
            let report_btn =
                egui::Button::new(RichText::new("Relatório").size(18.0).color(Color32::WHITE))
                    .fill(BLUE)
                    .min_size(size);
            if ui.add(report_btn).clicked() {
                self.report = self.checker.report_text();
                self.dialog = Dialog::Report;
            }
            let reset_btn = egui::Button::new(RichText::new("Resetar").size(18.0).color(RED))
                .stroke(egui::Stroke::new(1.5, RED))
                .fill(Color32::WHITE)
                .min_size(size);
            if ui.add(reset_btn).clicked() {
                self.dialog = Dialog::ConfirmReset;
            }
        });
        ui.add_space(4.0);
    }

    fn setup_screen(&mut self, ui: &mut egui::Ui) {
        let btn = Vec2::new(58.0, 46.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(24.0);
                    ui.label(
                        RichText::new("Number Checker")
                            .size(30.0)
                            .strong()
                            .color(BLUE),
                    );
                    ui.add_space(28.0);
                    ui.label(RichText::new("Quantos números você quer checar?").size(19.0));
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(self.checker.total().to_string())
                            .size(56.0)
                            .strong(),
                    );
                    ui.label(
                        RichText::new(format!("Números de 1 a {}", self.checker.total()))
                            .size(15.0)
                            .color(Color32::from_gray(110)),
                    );
                    ui.add_space(16.0);

                    let row = |ui: &mut egui::Ui, this: &mut Self, steps: &[i64]| {
                        let w = steps.len() as f32 * (btn.x + 8.0) - 8.0;
                        ui.allocate_ui_with_layout(
                            Vec2::new(w, btn.y),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                for &d in steps {
                                    let label = if d > 0 {
                                        format!("+{d}")
                                    } else {
                                        format!("−{}", -d)
                                    };
                                    let b = egui::Button::new(RichText::new(label).size(18.0))
                                        .min_size(btn);
                                    if ui.add(b).clicked() {
                                        this.change_total(d);
                                    }
                                }
                            },
                        );
                    };
                    row(ui, self, &[-100, -10, -1]);
                    ui.add_space(8.0);
                    row(ui, self, &[1, 10, 100]);
                    ui.add_space(18.0);

                    ui.label(
                        RichText::new("Atalhos")
                            .size(15.0)
                            .color(Color32::from_gray(110)),
                    );
                    ui.add_space(4.0);
                    let presets = [50u32, 100, 200, 500];
                    let w = presets.len() as f32 * (btn.x + 8.0) - 8.0;
                    ui.allocate_ui_with_layout(
                        Vec2::new(w, btn.y),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            for p in presets {
                                let selected = self.checker.total() == p;
                                let mut b = egui::Button::new(
                                    RichText::new(p.to_string()).size(18.0).color(if selected {
                                        Color32::WHITE
                                    } else {
                                        CELL_IDLE_TEXT
                                    }),
                                )
                                .min_size(btn);
                                if selected {
                                    b = b.fill(BLUE);
                                }
                                if ui.add(b).clicked() {
                                    self.checker.set_total(p);
                                    self.save();
                                }
                            }
                        },
                    );
                    ui.add_space(32.0);

                    let start = egui::Button::new(
                        RichText::new("Iniciar conferência")
                            .size(20.0)
                            .color(Color32::WHITE),
                    )
                    .fill(GREEN)
                    .corner_radius(CornerRadius::same(10))
                    .min_size(Vec2::new(260.0, 54.0));
                    if ui.add(start).clicked() {
                        self.checker.start();
                        self.save();
                    }
                    ui.add_space(24.0);
                });
            });
    }

    fn grid(&mut self, ui: &mut egui::Ui) {
        let total = self.checker.total();
        let digits = total.to_string().len() as f32;
        let spacing = 6.0;
        let min_cell = (digits * 11.0 + 22.0).max(50.0);
        let avail = ui.available_width();
        let cols = (((avail + spacing) / (min_cell + spacing)).floor() as u32).max(1);
        let cell_w = ((avail - spacing * (cols as f32 - 1.0)) / cols as f32).floor();
        let cell = Vec2::new(cell_w, 46.0);

        let mut changed = false;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(spacing);
                let mut n = 1;
                while n <= total {
                    ui.horizontal(|ui| {
                        for _ in 0..cols {
                            if n > total {
                                break;
                            }
                            let marked = self.checker.is_marked(n);
                            let (fill, text_color, stroke) = if marked {
                                (GREEN, Color32::WHITE, egui::Stroke::new(1.0, GREEN_DARK))
                            } else {
                                (
                                    CELL_IDLE,
                                    CELL_IDLE_TEXT,
                                    egui::Stroke::new(1.0, Color32::from_gray(200)),
                                )
                            };
                            let btn = egui::Button::new(
                                RichText::new(n.to_string())
                                    .size(19.0)
                                    .strong()
                                    .color(text_color),
                            )
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(CornerRadius::same(8))
                            .min_size(cell);
                            if ui.add_sized(cell, btn).clicked() {
                                self.checker.toggle(n);
                                changed = true;
                            }
                            n += 1;
                        }
                    });
                }
                ui.add_space(12.0);
            });
        if changed {
            self.save();
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let back_pressed = ctx.input(|i| i.key_pressed(egui::Key::BrowserBack));

        match self.dialog {
            Dialog::None => {}
            Dialog::ConfirmReset => {
                let resp = egui::Modal::new(egui::Id::unique("confirm_reset")).show(ctx, |ui| {
                    ui.set_max_width(320.0);
                    ui.label(RichText::new("Resetar conferência?").size(20.0).strong());
                    ui.add_space(6.0);
                    ui.label("Todas as marcações serão apagadas e você volta para a tela de escolher a quantidade.");
                    ui.add_space(12.0);
                    let mut close = false;
                    ui.horizontal(|ui| {
                        let size = Vec2::new(130.0, 40.0);
                        if ui.add(egui::Button::new("Cancelar").min_size(size)).clicked() {
                            close = true;
                        }
                        let confirm = egui::Button::new(RichText::new("Resetar").color(Color32::WHITE))
                            .fill(RED)
                            .min_size(size);
                        if ui.add(confirm).clicked() {
                            self.checker.reset();
                            self.save();
                            close = true;
                        }
                    });
                    close
                });
                if resp.inner || resp.should_close() || back_pressed {
                    self.dialog = Dialog::None;
                }
            }
            Dialog::Report => {
                let screen = ctx.content_rect();
                let mut copy = false;
                let resp = egui::Modal::new(egui::Id::unique("report")).show(ctx, |ui| {
                    ui.set_width((screen.width() - 64.0).clamp(240.0, 560.0));
                    ui.label(RichText::new("Relatório").size(22.0).strong().color(BLUE));
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical()
                        .max_height((screen.height() * 0.55).max(160.0))
                        .show(ui, |ui| {
                            ui.add(egui::Label::new(RichText::new(&self.report).size(17.0)).wrap());
                        });
                    ui.add_space(12.0);
                    let mut close = false;
                    ui.horizontal(|ui| {
                        let size = Vec2::new(130.0, 42.0);
                        let copy_btn =
                            egui::Button::new(RichText::new("Copiar texto").color(Color32::WHITE))
                                .fill(GREEN)
                                .min_size(size);
                        if ui.add(copy_btn).clicked() {
                            copy = true;
                        }
                        if ui.add(egui::Button::new("Fechar").min_size(size)).clicked() {
                            close = true;
                        }
                    });
                    close
                });
                if copy {
                    let text = self.report.clone();
                    if platform::copy_to_clipboard(ctx, &text) {
                        self.show_toast(ctx, "Relatório copiado!");
                    } else {
                        self.show_toast(ctx, "Não foi possível copiar.");
                    }
                }
                if resp.inner || resp.should_close() || back_pressed {
                    self.dialog = Dialog::None;
                }
            }
        }
    }

    fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some((msg, until)) = self.toast.clone() else {
            return;
        };
        let now = ctx.input(|i| i.time);
        if now > until {
            self.toast = None;
            return;
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        egui::Area::new(egui::Id::unique("toast"))
            .order(egui::Order::Tooltip)
            .anchor(
                egui::Align2::CENTER_BOTTOM,
                Vec2::new(0.0, -(SAFE_BOTTOM as f32) - 24.0),
            )
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(50, 50, 50))
                    .corner_radius(CornerRadius::same(18))
                    .inner_margin(Margin::symmetric(18, 10))
                    .show(ui, |ui| {
                        ui.label(RichText::new(msg).size(17.0).color(Color32::WHITE));
                    });
            });
    }
}

impl eframe::App for NumberCheckerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();

        if !self.checker.started() {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(BG).inner_margin(Margin {
                    left: SAFE_SIDE,
                    right: SAFE_SIDE,
                    top: SAFE_TOP,
                    bottom: SAFE_BOTTOM,
                }))
                .show(ui, |ui| self.setup_screen(ui));
            self.toast_ui(&ctx);
            return;
        }

        egui::Panel::top("header")
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(Margin {
                        left: SAFE_SIDE + 4,
                        right: SAFE_SIDE + 4,
                        top: SAFE_TOP,
                        bottom: 10,
                    })
                    .stroke(egui::Stroke::new(1.0, Color32::from_gray(220))),
            )
            .show(ui, |ui| self.header(ui));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG).inner_margin(Margin {
                left: SAFE_SIDE,
                right: SAFE_SIDE,
                top: 10,
                bottom: SAFE_BOTTOM,
            }))
            .show(ui, |ui| self.grid(ui));

        self.dialogs(&ctx);
        self.toast_ui(&ctx);
    }
}

fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|style| {
        use egui::{FontId, TextStyle};
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(24.0));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(17.0));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(17.0));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(13.0));
        style.spacing.button_padding = Vec2::new(10.0, 6.0);
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.scroll.bar_width = 6.0;
    });
}

pub fn run_native(options: eframe::NativeOptions) -> eframe::Result {
    eframe::run_native(
        "Number Checker",
        options,
        Box::new(|cc| Ok(Box::new(NumberCheckerApp::new(cc)))),
    )
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("number_checker"),
    );
    platform::init_android(&app);
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    if let Err(e) = run_native(options) {
        log::error!("Erro ao iniciar: {e}");
    }
}
