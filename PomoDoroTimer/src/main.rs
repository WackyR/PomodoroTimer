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

    fn bg_color(&self) -> egui::Color32 {
        match self {
            Mode::Pomodoro => egui::Color32::from_rgb(186, 73, 73),
            Mode::ShortBreak => egui::Color32::from_rgb(56, 133, 138),
            Mode::LongBreak => egui::Color32::from_rgb(57, 112, 151),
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
    last_tick: Option<Instant>,
    completed_sessions: u32,
    tasks: Vec<Task>,
    new_task_input: String,
}

impl Default for PomodoroApp {
    fn default() -> Self {
        Self {
            mode: Mode::Pomodoro,
            remaining: Mode::Pomodoro.default_duration(),
            last_tick: None,
            completed_sessions: 1,
            tasks: Vec::new(),
            new_task_input: String::new(),
        }
    }
}

impl PomodoroApp {
    fn switch_mode(&mut self, new_mode: Mode) {
        self.mode = new_mode;
        self.remaining = new_mode.default_duration();
        self.last_tick = None;
    }

    fn toggle_timer(&mut self) {
        if self.last_tick.is_some() {
            self.last_tick = None; // Pause
        } else {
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
}

impl eframe::App for PomodoroApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.update_timer(ctx);

        let bg = self.mode.bg_color();
        let card_bg = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 25);

        let frame = egui::Frame::none().fill(bg).inner_margin(24.0);

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);

            ui.vertical_centered(|ui| {
                ui.heading("Pomofocus Local");
                ui.add_space(20.0);

                // Main Timer Card
                egui::Frame::none()
                    .fill(card_bg)
                    .rounding(8.0)
                    .inner_margin(24.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (label, m) in [
                                ("Pomodoro", Mode::Pomodoro),
                                ("Short Break", Mode::ShortBreak),
                                ("Long Break", Mode::LongBreak),
                            ] {
                                if ui.selectable_label(self.mode == m, label).clicked() {
                                    self.switch_mode(m);
                                }
                            }
                        });

                        ui.add_space(20.0);

                        let total_secs = self.remaining.as_secs();
                        let time_str = format!("{:02}:{:02}", total_secs / 60, total_secs % 60);
                        ui.label(egui::RichText::new(time_str).size(72.0).strong());

                        ui.add_space(20.0);

                        let btn_text = if self.last_tick.is_some() { "PAUSE" } else { "START" };
                        let button = egui::Button::new(
                            egui::RichText::new(btn_text).size(22.0).color(bg).strong(),
                        )
                        .fill(egui::Color32::WHITE)
                        .min_size(egui::vec2(180.0, 50.0));

                        if ui.add(button).clicked() {
                            self.toggle_timer();
                        }
                    });

                ui.add_space(16.0);
                ui.label(format!("#{}", self.completed_sessions));
                ui.label(self.mode.status_text());
                ui.add_space(24.0);

                // Local Task Section
                ui.set_max_width(420.0);
                ui.horizontal(|ui| {
                    ui.heading("Tasks");
                });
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

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    let response = ui.text_edit_singleline(&mut self.new_task_input);
                    let enter_pressed =
                        response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    if (ui.button("+ Add Task").clicked() || enter_pressed)
                        && !self.new_task_input.trim().is_empty()
                    {
                        self.tasks.push(Task {
                            title: self.new_task_input.trim().to_string(),
                            done: false,
                        });
                        self.new_task_input.clear();
                    }
                });
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([540.0, 660.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Pomodoro Timer",
        options,
        Box::new(|_cc| Ok(Box::new(PomodoroApp::default()))),
    )
}