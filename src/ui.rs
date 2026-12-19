//! UI del Generador de Números Premios (egui) — mismo diseño monocromo que
//! ScaleTools / Cortar PDF: título grande, secciones con cabeceras grises en
//! MAYÚSCULAS, divisores finos de 1px, controles de 52px y pie de firma
//! centrado.
//!
//! Tema: sigue el modo día/noche del sistema (modificable con el botón
//! "Tema: …"). El modo día usa una paleta monocroma de más contraste que la
//! standard de egui.
//!
//! Comportamiento fiel a la app Python original:
//! - Si ya existe `~/Desktop/numeracion.txt`, no se piden inicio/fin (la
//!   numeración se lee del archivo) y no se muestra "Desordenar lista".
//! - Al generar, los resultados se guardan en el Escritorio y se muestra un
//!   diálogo informativo; al cerrarlo la ventana se cierra (como el
//!   `ventana.quit()` del original).

use crate::config::ThemeMode;
use crate::numeros;
use eframe::egui;
use std::path::PathBuf;
use std::time::Instant;

/// Altura de los controles (botones y campos), igual a ScaleTools.
const CONTROL_H: f32 = 52.0;
/// Gris de las cabeceras de sección (#8a8a8a de ScaleTools).
const HEADER_GRAY: egui::Color32 = egui::Color32::from_rgb(0x8a, 0x8a, 0x8a);
/// Gris del pie de firma (#888888 de ScaleTools).
const FOOT_GRAY: egui::Color32 = egui::Color32::from_rgb(0x88, 0x88, 0x88);
/// Color del divisor: 1px gris al 40% (#80808066 de ScaleTools).
fn divider_color() -> egui::Color32 {
    egui::Color32::from_rgba_unmultiplied(0x80, 0x80, 0x80, 0x66)
}

/// Diálogo informativo equivalente a `messagebox.showinfo`.
#[derive(Clone)]
struct InfoDialog {
    title: String,
    body: String,
    /// Si es true, al aceptar se cierra la app (fiel al `ventana.quit()` del
    /// original, que solo aplicaba al mensaje de éxito). Los diálogos de
    /// error dejan la app abierta para corregir el valor y reintentar.
    close_on_accept: bool,
}

impl InfoDialog {
    /// Diálogo de éxito: cierra la app al aceptar (comportamiento original).
    fn success(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            close_on_accept: true,
        }
    }

    /// Diálogo de error: la app sigue abierta para reintentar.
    fn error(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            close_on_accept: false,
        }
    }
}

pub struct GeneradorApp {
    numeracion_creada: bool,
    inicio_input: String,
    fin_input: String,
    cantidad_input: String,
    desordenar_lista: bool,
    desordenar_premios: bool,
    /// Texto del resultado pendiente de mostrar en diálogo.
    pending_info: Option<InfoDialog>,
    /// Throttle de la detección del tema (modo Auto, cada 500 ms).
    theme_mode: ThemeMode,
    system_dark: bool,
    last_theme_check: Instant,
}

impl GeneradorApp {
    pub fn new(_cc: &eframe::CreationContext) -> Self {
        let numeracion_creada = numeracion_path().exists();
        Self {
            numeracion_creada,
            inicio_input: String::new(),
            fin_input: String::new(),
            cantidad_input: String::new(),
            desordenar_lista: false,
            desordenar_premios: false,
            pending_info: None,
            // Siempre arranca en "Tema: sistema"; el botón solo cambia la
            // selección durante la sesión (no se persiste).
            theme_mode: ThemeMode::Auto,
            system_dark: system_is_dark(),
            last_theme_check: Instant::now(),
        }
    }

    /// Aplica el tamaño de fuente fijo (grande) al estilo global (llamado en
    /// cada frame).
    fn apply_font(&self, ctx: &egui::Context) {
        let mut style = ctx.style().as_ref().clone();
        style.text_styles = vec![
            (
                egui::TextStyle::Heading,
                egui::FontId::new(28.0, egui::FontFamily::Proportional),
            ),
            (
                egui::TextStyle::Body,
                egui::FontId::new(18.0, egui::FontFamily::Proportional),
            ),
            (
                egui::TextStyle::Button,
                egui::FontId::new(18.0, egui::FontFamily::Proportional),
            ),
            (
                egui::TextStyle::Monospace,
                egui::FontId::new(18.0, egui::FontFamily::Proportional),
            ),
            (
                // Texto pequeño: 16px de base (las demás apps usan 12px,
                // aquí más grande a petición del usuario).
                egui::TextStyle::Small,
                egui::FontId::new(16.0, egui::FontFamily::Proportional),
            ),
        ]
        .into_iter()
        .collect();
        ctx.set_style(style);
    }

    /// Tema efectivo: modo forzado o el del sistema (sondeado cada 500 ms).
    fn effective_dark(&mut self) -> bool {
        match self.theme_mode {
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
            ThemeMode::Auto => {
                if self.last_theme_check.elapsed().as_millis() >= 500 {
                    self.system_dark = system_is_dark();
                    self.last_theme_check = Instant::now();
                }
                self.system_dark
            }
        }
    }

    /// "Generar Listas": traducción de `obtener_valores` + `generar_premios`.
    fn generar(&mut self, ctx: &egui::Context) {
        let escritorio = desktop_dir();
        let ruta_numeracion = escritorio.join("numeracion.txt");
        let ruta_premios_base = escritorio.join("premios.txt");

        let parse_int = |s: &str| -> Result<i64, String> {
            s.trim()
                .parse::<i64>()
                .map_err(|_| format!("Valor no válido: «{}». Introduce un número entero.", s.trim()))
        };

        // cantidad: "" => None (solo crear la lista principal); si no, int.
        let cantidad_raw = self.cantidad_input.trim();
        let cantidad: Option<usize> = if cantidad_raw.is_empty() {
            None
        } else {
            match cantidad_raw.parse::<usize>() {
                Ok(c) => Some(c),
                Err(_) => {
                    self.pending_info = Some(InfoDialog::error(
                        "Generar Premios",
                        format!(
                            "Valor no válido: «{}». Introduce un número entero.",
                            cantidad_raw
                        ),
                    ));
                    return;
                }
            }
        };

        // inicio/fin solo si no hay numeración previa.
        let (inicio, fin): (i64, i64) = if self.numeracion_creada {
            (0, 0) // sin uso en esta rama
        } else {
            let i = parse_int(&self.inicio_input);
            let f = parse_int(&self.fin_input);
            match (i, f) {
                (Ok(i), Ok(f)) => (i, f),
                (Err(e), _) | (_, Err(e)) => {
                    self.pending_info = Some(InfoDialog::error("Generar Premios", e));
                    return;
                }
            }
        };

        let desordenar_lista = !self.numeracion_creada && self.desordenar_lista;
        let desordenar_premios = self.desordenar_premios;

        // El original guardaba en <cantidad>_premios[_ordenado|_desordenado].txt
        let sufijo_premios = if desordenar_premios { "_desordenado" } else { "_ordenado" };
        let ruta_premios = match cantidad {
            Some(c) => escritorio.join(format!("{}_premios{}.txt", c, sufijo_premios)),
            None => ruta_premios_base,
        };

        // ── Generación / carga de la numeración ─────────────────
        let numeracion;
        if ruta_numeracion.exists() {
            // cargar_numeros_desde_archivo (rama "if")
            match numeros::cargar_numeros(&ruta_numeracion) {
                Some(n) => numeracion = n,
                None => {
                    self.pending_info = Some(InfoDialog::error(
                        "Generar Premios",
                        format!(
                            "No se pudo leer el archivo:\n{}",
                            ruta_numeracion.display()
                        ),
                    ));
                    return;
                }
            }
        } else {
            // generar_premios (rama "else"): range(inicio, fin+1) con zfill
            numeracion = numeros::generar_numeracion(inicio, fin);
            if let Err(e) = numeros::guardar_numeros(&numeracion, &ruta_numeracion) {
                self.pending_info = Some(InfoDialog::error(
                    "Generar Premios",
                    format!(
                        "No se pudo guardar la numeración:\n{}\n({})",
                        ruta_numeracion.display(),
                        e
                    ),
                ));
                return;
            }
        }

        // ── Extracción de premios ───────────────────────────────
        let (premios, numeracion_actualizada) = numeros::extraer_premios(&numeracion, cantidad);

        // Cantidad excesiva: es un error. Se muestra el diálogo y la
        // numeración se deja INTACTA (no se borra ni se reescribe).
        if premios.is_none() {
            self.pending_info =
                Some(InfoDialog::error("Generar Premios", "No hay suficientes números en la numeración."));
            return;
        }

        // ── Desordenar lista principal ──────────────────────────
        let mut numeracion_actualizada = numeracion_actualizada;
        if desordenar_lista {
            numeros::shuffle(&mut numeracion_actualizada);
        }
        if let Err(e) = numeros::guardar_numeros(&numeracion_actualizada, &ruta_numeracion) {
            self.pending_info = Some(InfoDialog::error(
                "Generar Premios",
                format!(
                    "No se pudo guardar la numeración:\n{}\n({})",
                    ruta_numeracion.display(),
                    e
                ),
            ));
            return;
        }

        // ── Mensaje y guardado de premios ───────────────────────
        // Ramas del generar_premios original (testeables con cargo test):
        // premios no vacíos -> guardar + "Se han generado …"; sin premios
        // con numeración -> "Se ha creado la lista principal …"; sin nada
        // -> "No se ha generado nada."; error de cantidad -> "No hay
        // suficientes números en la numeración."
        let ruta_premios_display = ruta_premios.display().to_string();
        let mensaje = match numeros::construir_mensaje(
            &premios,
            numeracion_actualizada.is_empty(),
            desordenar_lista,
            desordenar_premios,
            inicio,
            fin,
            |p| {
                numeros::guardar_numeros(p, &ruta_premios)
                    .map_err(|e| format!("No se pudo guardar los premios:\n{}\n({})", ruta_premios_display, e))
            },
        ) {
            Ok(m) => m,
            Err(e) => {
                self.pending_info = Some(InfoDialog::error("Generar Premios", e));
                return;
            }
        };

        // "No hay suficientes números en la numeración." es un fallo: la app
        // debe seguir abierta para poder pedir menos premios y reintentar.
        let exito = mensaje != "No hay suficientes números en la numeración.";
        let constructor = if exito {
            InfoDialog::success
        } else {
            InfoDialog::error
        };
        self.pending_info = Some(constructor("Generar Premios", mensaje));
        // El original llamaba a ventana.quit() tras el diálogo: al pedir el
        // diálogo, se fuerza un repintado para que el modal aparezca ya.
        ctx.request_repaint();
    }
}

/// Carpeta "Escritorio" del usuario en cada plataforma.
/// - macOS: $HOME/Desktop
/// - Windows: %USERPROFILE%\Desktop
fn desktop_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    let home_key = "USERPROFILE";
    #[cfg(not(target_os = "windows"))]
    let home_key = "HOME";
    let home = std::env::var_os(home_key)
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join("Desktop")
}

fn numeracion_path() -> PathBuf {
    desktop_dir().join("numeracion.txt")
}

/// ¿El sistema está en modo noche?
fn system_is_dark() -> bool {
    matches!(dark_light::detect(), dark_light::Mode::Dark)
}

/// Cabecera de sección: 18px semibold gris #8a8a8a (estilo ScaleTools).
fn section_header(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(
        egui::RichText::new(text.to_uppercase())
            .size(18.0)
            .strong()
            .color(HEADER_GRAY),
    ));
}

/// Divisor de sección: línea 1px gris al 40% con aire a cada lado.
fn divider(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, egui::Stroke::new(1.0_f32, divider_color()));
    ui.add_space(8.0);
}

/// Modo día monocromo (idioma visual de ScaleTools).
fn light_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::light();
    v.window_fill = egui::Color32::WHITE;
    v.extreme_bg_color = egui::Color32::WHITE;
    v.widgets.inactive.bg_fill = egui::Color32::WHITE;
    v.widgets.inactive.weak_bg_fill = egui::Color32::from_gray(248);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0f32, egui::Color32::from_gray(130));
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0f32, egui::Color32::from_gray(20));
    v.widgets.hovered.bg_fill = egui::Color32::from_gray(236);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0f32, egui::Color32::from_gray(70));
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0f32, egui::Color32::from_gray(10));
    v.widgets.active.bg_fill = egui::Color32::from_gray(222);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.0f32, egui::Color32::from_gray(50));
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0f32, egui::Color32::BLACK);
    v
}

impl eframe::App for GeneradorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Tema día/noche (del sistema o forzado)
        let dark = self.effective_dark();
        ctx.set_visuals(if dark {
            egui::Visuals::dark()
        } else {
            light_visuals()
        });
        self.apply_font(ctx);
        if self.theme_mode == ThemeMode::Auto {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }

        let central_fill = if dark {
            egui::Visuals::dark().panel_fill
        } else {
            egui::Color32::WHITE
        };
        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .fill(central_fill)
                    .inner_margin(16.0),
            )
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    // Conmutador de tema arriba a la derecha.
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let label = self.theme_mode.label();
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(label)
                                            .size(16.0)
                                            .color(FOOT_GRAY),
                                    ),
                                )
                                .clicked()
                            {
                                self.theme_mode = self.theme_mode.next();
                            }
                        });
                    });

                    // ── Título ─────────────────────────────────────
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(
                        egui::RichText::new("Generador de Números Premios")
                            .size(28.0)
                            .strong(),
                    ));
                    ui.add_space(10.0);
                    divider(ui);

                    // ── Numeración ─────────────────────────────────
                    // Solo si no existe todavía numeracion.txt (como el
                    // original, que oculta los campos inicio/fin).
                    if !self.numeracion_creada {
                        section_header(ui, "Numeración");
                        let field_w = 240.0_f32.min(ui.available_width());
                        let pad = ((ui.available_width() - field_w) / 2.0).max(0.0);
                        ui.horizontal(|ui| {
                            ui.add_space(pad);
                            ui.vertical(|ui| {
                                ui.label("Número inicial:");
                                let mut inicio = self.inicio_input.clone();
                                let r = ui.add_sized(
                                    [field_w, CONTROL_H],
                                    egui::TextEdit::singleline(&mut inicio)
                                        .hint_text("Ej.: 1")
                                        .margin(egui::Margin::symmetric(8.0, 14.0)),
                                );
                                if r.changed() {
                                    self.inicio_input = inicio;
                                }
                                ui.add_space(6.0);
                                ui.label("Número final:");
                                let mut fin = self.fin_input.clone();
                                let r = ui.add_sized(
                                    [field_w, CONTROL_H],
                                    egui::TextEdit::singleline(&mut fin)
                                        .hint_text("Ej.: 100")
                                        .margin(egui::Margin::symmetric(8.0, 14.0)),
                                );
                                if r.changed() {
                                    self.fin_input = fin;
                                }
                            });
                            ui.add_space(pad);
                        });
                        divider(ui);
                    }

                    // ── Premios ────────────────────────────────────
                    section_header(ui, "Premios");
                    let field_w = 240.0_f32.min(ui.available_width());
                    let pad = ((ui.available_width() - field_w) / 2.0).max(0.0);
                    ui.horizontal(|ui| {
                        ui.add_space(pad);
                        ui.vertical(|ui| {
                            ui.label("Cantidad de premios a extraer:");
                            let mut cantidad = self.cantidad_input.clone();
                            let r = ui.add_sized(
                                [field_w, CONTROL_H],
                                egui::TextEdit::singleline(&mut cantidad)
                                    .hint_text("Vacío = solo crear la lista")
                                    .margin(egui::Margin::symmetric(8.0, 14.0)),
                            );
                            if r.changed() {
                                self.cantidad_input = cantidad;
                            }
                        });
                        ui.add_space(pad);
                    });

                    // ── Opciones ───────────────────────────────────
                    ui.add_space(4.0);
                    if !self.numeracion_creada {
                        ui.checkbox(&mut self.desordenar_lista, "Desordenar lista");
                    }
                    ui.checkbox(&mut self.desordenar_premios, "Desordenar premios");

                    // Aire antes de la acción
                    let reserve = CONTROL_H + 25.0;
                    let aire = (ui.available_size().y - reserve).max(0.0);
                    ui.add_space(aire);

                    // ── Acción y pie ───────────────────────────────
                    if ui
                        .add_sized([ui.available_width(), CONTROL_H], egui::Button::new("Generar Listas"))
                        .clicked()
                    {
                        self.generar(ctx);
                    }
                    ui.add(egui::Label::new(
                        egui::RichText::new("JAPR 2027 - v1.1")
                            .size(16.0)
                            .color(FOOT_GRAY),
                    ));
                });
            });

        // ── Diálogo informativo (equivalente a messagebox.showinfo) ──
        if let Some(info) = self.pending_info.clone() {
            // Centrado sobre el viewport real (excluye la barra de título del
            // sistema). Ancla LEFT_TOP en el centro exacto del viewport: egui
            // reparte el ancho de la ventana a ambos lados, centrado exacto,
            // con un desplazamiento hacia arriba como un message box nativo.
            let vp = ctx.screen_rect().center();
            egui::Window::new(&info.title)
                .id(egui::Id::new("info_dialog"))
                .anchor(egui::Align2::LEFT_TOP, [vp.x - 190.0, vp.y - 110.0])
                .collapsible(false)
                .resizable(false)
                .fixed_size(egui::vec2(360.0, 0.0))
                .show(ctx, |ui| {
                    ui.set_width(ui.available_width());
                    ui.add(egui::Label::new(egui::RichText::new(&info.body)).wrap());
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            // El original hacía ventana.quit() tras el
                            // diálogo de éxito; los errores mantienen la app
                            // abierta para poder corregir y reintentar.
                            if ui
                                .add_sized([120.0, 40.0], egui::Button::new("Aceptar"))
                                .clicked()
                            {
                                self.pending_info = None;
                                if info.close_on_accept {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            }
                        });
                    });
                });
            // Descartar el diálogo con Escape: sin esto, el foco queda en el
            // panel central y el diálogo parece atrapado hasta pulsar
            // "Aceptar".
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.pending_info = None;
            }
        }
    }
}