use eframe::egui;
use std::time::{Duration, Instant};

#[derive(PartialEq, Clone, Copy)]
enum Mode {
    Pomodoro,
    ShortBreak,
    LongBreak,
}

impl Mode {
    fn default_duration(&self) -> Duration {
        match self {
            Mode::Pomodoro => Duration::from_secs(25 * 60),
            Mode::ShortBreak => Duration::from_secs(5 * 60),
            Mode::LongBreak => Duration::from_secs(15 * 60),
        }
    }

    fn status_text(&self) -> &'static str {
        match self {
            Mode::Pomodoro => "Time to focus!",
            Mode::ShortBreak | Mode::LongBreak => "Time for a break!",
        }
    }
}

struct Task {
    title: String,
    done: bool,
}

struct PomodoroApp {
    mode: Mode,
    remaining: Duration,
    total_duration: Duration,
    last_tick: Option<Instant>,
    completed_sessions: u32,
    tasks: Vec<Task>,
    new_task_input: String,
    show_completion_notice: bool,
}

impl Default for PomodoroApp {
    fn default() -> Self {
        Self {
            mode: Mode::Pomodoro,
            remaining: Mode::Pomodoro.default_duration(),
            total_duration: Mode::Pomodoro.default_duration(),
            last_tick: None,
            completed_sessions: 1,
            tasks: Vec::new(),
            new_task_input: String::new(),
            show_completion_notice: false,
        }
    }
}

impl PomodoroApp {
    fn switch_mode(&mut self, new_mode: Mode) {
        self.mode = new_mode;
        self.remaining = new_mode.default_duration();
        self.total_duration = new_mode.default_duration();
        self.last_tick = None;
        self.show_completion_notice = false;
    }

    fn toggle_timer(&mut self) {
        if self.last_tick.is_some() {
            self.last_tick = None; // Pause
        } else {
            if self.remaining.is_zero() {
                self.remaining = self.total_duration;
            }
            self.show_completion_notice = false;
            self.last_tick = Some(Instant::now()); // Start
        }
    }

    fn update_timer(&mut self, ctx: &egui::Context) {
        if let Some(last) = self.last_tick {
            let now = Instant::now();
            let elapsed = now.duration_since(last);
            self.last_tick = Some(now);

            if elapsed >= self.remaining {
                self.remaining = Duration::ZERO;
                self.last_tick = None;
                self.show_completion_notice = true;
                if self.mode == Mode::Pomodoro {
                    self.completed_sessions += 1;
                }
            } else {
                self.remaining -= elapsed;
                // Keep repainting smoothly while timer is active
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }
    }

    fn mode_selector_ui(&mut self, ui: &mut egui::Ui) {
        let black = egui::Color32::BLACK;
        let white = egui::Color32::WHITE;
        let button_width = 112.0;
        let row_width = 3.0 * button_width + 2.0 * ui.spacing().item_spacing.x;

        // Center the fixed-width mode buttons in the available window width.
        ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - row_width) / 2.0).max(0.0));

            for (label, mode) in [
                ("Focus", Mode::Pomodoro),
                ("Short Break", Mode::ShortBreak),
                ("Long Break", Mode::LongBreak),
            ] {
                let selected = self.mode == mode;
                let button = egui::Button::new(egui::RichText::new(label).color(if selected {
                    black
                } else {
                    white
                }))
                .fill(if selected { white } else { black })
                .stroke(egui::Stroke::new(1.0_f32, white));

                if ui.add_sized([button_width, 34.0], button).clicked() {
                    self.switch_mode(mode);
                }
            }
        });
    }

    fn timer_ui(&mut self, ui: &mut egui::Ui) {
        let white = egui::Color32::WHITE;
        let diameter = 230.0;
        let (ring_rect, _) =
            ui.allocate_exact_size(egui::vec2(diameter, diameter), egui::Sense::hover());
        let center = ring_rect.center();
        let radius = diameter / 2.0 - 8.0;
        let painter = ui.painter();

        // Reserve a square for the timer, then paint its track and progress arc.
        painter.circle_stroke(
            center,
            radius,
            egui::Stroke::new(5.0_f32, egui::Color32::from_gray(55)),
        );

        let total = self.total_duration.as_secs_f32();
        let progress = if total > 0.0 {
            (1.0 - self.remaining.as_secs_f32() / total).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if progress > 0.0 {
            let segments = (progress * 120.0).ceil() as usize;
            let points: Vec<_> = (0..=segments)
                .map(|step| {
                    let angle = -std::f32::consts::FRAC_PI_2
                        + std::f32::consts::TAU * progress * step as f32 / segments as f32;
                    center + egui::vec2(angle.cos(), angle.sin()) * radius
                })
                .collect();
            painter.add(egui::Shape::line(points, egui::Stroke::new(5.0_f32, white)));
        }

        let remaining_secs = self.remaining.as_secs();
        let time_text = format!("{:02}:{:02}", remaining_secs / 60, remaining_secs % 60);
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            time_text,
            egui::FontId::proportional(48.0),
            white,
        );

        ui.add_space(14.0);
        let button_text = if self.last_tick.is_some() {
            "PAUSE"
        } else {
            "START"
        };
        let button = egui::Button::new(
            egui::RichText::new(button_text)
                .size(18.0)
                .color(egui::Color32::BLACK)
                .strong(),
        )
        .fill(white);

        if ui.add_sized([150.0, 42.0], button).clicked() {
            self.toggle_timer();
        }
    }

    fn status_ui(&self, ui: &mut egui::Ui) {
        let muted = egui::Color32::from_gray(110);
        ui.add_space(14.0);
        ui.label(egui::RichText::new(self.mode.status_text()).color(muted));
        ui.label(
            egui::RichText::new(format!("SESSION  {}", self.completed_sessions))
                .size(12.0)
                .color(muted),
        );
    }

    fn tasks_ui(&mut self, ui: &mut egui::Ui) {
        ui.add_space(18.0);
        ui.horizontal(|ui| {
            // Bound the task section so it stays centered and readable on wide windows.
            let column_width = ui.available_width().min(380.0);
            ui.add_space((ui.available_width() - column_width) / 2.0);
            ui.allocate_ui_with_layout(
                egui::vec2(column_width, 0.0),
                egui::Layout::top_down(egui::Align::Center).with_main_align(egui::Align::Min),
                |ui| {
                    ui.heading("Tasks");
                    ui.separator();

                    for task in &mut self.tasks {
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut task.done, "");
                            let text = if task.done {
                                egui::RichText::new(&task.title).strikethrough()
                            } else {
                                egui::RichText::new(&task.title)
                            };
                            ui.label(text);
                        });
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let input_width = 250.0;
                        let button_width = 100.0;
                        let row_width = input_width + button_width + ui.spacing().item_spacing.x;
                        ui.add_space(((ui.available_width() - row_width) / 2.0).max(0.0));

                        let response = ui.add_sized(
                            [input_width, 30.0],
                            egui::TextEdit::singleline(&mut self.new_task_input),
                        );
                        let enter_pressed = response.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter));
                        let add_clicked = ui
                            .add_sized([button_width, 30.0], egui::Button::new("+ Add Task"))
                            .clicked();

                        if (add_clicked || enter_pressed) && !self.new_task_input.trim().is_empty()
                        {
                            self.tasks.push(Task {
                                title: self.new_task_input.trim().to_string(),
                                done: false,
                            });
                            self.new_task_input.clear();
                        }
                    });
                },
            );
        });
    }

    fn completion_notice_ui(&mut self, ctx: &egui::Context) {
        if !self.show_completion_notice {
            return;
        }

        egui::Window::new("Timer complete")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Time is up!");
                if ui.button("Dismiss").clicked() {
                    self.show_completion_notice = false;
                }
            });
    }
}

impl eframe::App for PomodoroApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_timer(ctx);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::BLACK)
                    .inner_margin(24.0),
            )
            .show(ctx, |ui| {
                ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);

                // Keep the content top-aligned and scroll only when the window is too short.
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.with_layout(
                        egui::Layout::top_down(egui::Align::Center)
                            .with_main_align(egui::Align::Min),
                        |ui| {
                            ui.heading("POMODORO");
                            ui.add_space(18.0);
                            self.mode_selector_ui(ui);
                            ui.add_space(18.0);
                            self.timer_ui(ui);
                            self.status_ui(ui);
                            self.tasks_ui(ui);
                        },
                    );
                });
            });

        self.completion_notice_ui(ctx);
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([540.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Pomodoro Timer",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = egui::Color32::BLACK;
            visuals.window_fill = egui::Color32::BLACK;
            visuals.override_text_color = Some(egui::Color32::WHITE);
            cc.egui_ctx.set_visuals(visuals);
            Ok(Box::new(PomodoroApp::default()))
        }),
    )
}
