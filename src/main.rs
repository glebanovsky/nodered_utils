#![windows_subsystem = "windows"]

use eframe::{egui};
use rfd::{FileDialog, MessageDialog, MessageButtons, MessageDialogResult};
use std::path::{Path, PathBuf};
use open;

mod load_icon;

//window settings
const WINDOW_SIZE: egui::Vec2 = egui::Vec2::new(300.0, 260.0);
const MIN_WINDOW_SIZE: egui::Vec2 = egui::Vec2::new(300.0, 260.0);
const WINDOW_RESIZE: bool =  false;

//button settings
const BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(250.0, 42.0);
fn main() {
    match run_app() {
        Ok(_) => (),
        Err(_) => std::process::exit(1)
    }

}

fn run_app() -> Result<(), eframe::Error> {
    let icon_data = load_icon::load_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_min_inner_size(MIN_WINDOW_SIZE)
            .with_resizable(WINDOW_RESIZE)
            .with_icon(icon_data),
        ..Default::default()
    };
    eframe::run_native(
        &format!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION")),
        options,
        Box::new(|_cc| Ok(Box::new(App::new()) as Box<dyn eframe::App>)),
    )
}

#[derive(serde::Deserialize)]
struct Config {
    node_red_data_dir: String
}
struct App {
    node_red_data: Option<String>,
}

impl App {
    fn new() -> Self {
        let config_path = Path::new("config.json");
        let node_red_dir = if config_path.exists() {
            match std::fs::read_to_string(config_path) {
                Ok(data) => {
                    match serde_json::from_str::<Config>(&data) {
                        Ok(config) => Some(config.node_red_data_dir),
                        Err(err) => {
                            show_message_dialog("Ошибка конфигурации", &format!("Неверный формат config.json:\n{err}"));
                            None
                        }
                    }
                },
                Err(err) => {
                    show_message_dialog("Ошибка", &format!("Не удалось прочитать config.json:\n{err}"));
                    None
                }
            }
        } else {
            show_message_dialog("Ошибка", "Файл config.json не найден в папке приложения");
            None
        };
        Self {
            node_red_data: node_red_dir,
        }
    }
}


fn show_message_dialog(title: &str, description: &str) {
    MessageDialog::new()
        .set_title(title)
        .set_description(description)
        .set_buttons(MessageButtons::Ok)
        .show();
}

fn get_flows_path(dir: &String) -> Option<PathBuf> {
    let flows_path = Path::new(dir).join("flows.json");
    if !flows_path.exists() {
        show_message_dialog("Ошибка чтения", "Файл flows.json не найден в папке node-red");
        return None;
    }
    Some(flows_path)
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                let folder_exists = if let Some(ref p) = self.node_red_data {
                    std::path::Path::new(p).exists() && std::path::Path::new(p).is_dir()
                } else {
                    false
                };
                let flows_exists = if let Some(ref p) = self.node_red_data {
                    let flows_path = std::path::Path::new(p).join("flows.json");
                    flows_path.exists() && flows_path.is_file()
                } else {
                    false
                };
                ui.label(format!("config.json прочитан: {}", self.node_red_data.is_some()));
                ui.label(format!("папка node-red найдена: {}", folder_exists));
                ui.label(format!("файл flows.json найден: {}", flows_exists));

                //открыть папку
                if ui.add(egui::Button::new("Открыть папку node-red").min_size(BUTTON_SIZE)).clicked() {
                    if let Some(ref dir) = self.node_red_data {
                        match open::that(dir) {
                            Ok(_) => (),
                            Err(err) => show_message_dialog("Открытие папки: Ошибка", &err.to_string()),
                        }
                    } else {show_message_dialog("Открытие папки: Ошибка", &format!("Папка, указанная в config.json - не найдена"));}
                }
                // экспорт
                if ui.add(egui::Button::new("Экспортировать текущий проект").min_size(BUTTON_SIZE)).clicked() {
                    if let Some(ref dir) = self.node_red_data {
                        if let Some(flows_path) = get_flows_path(dir) {
                            if let Some(save_path) = FileDialog::new()
                                .set_title("Сохранить файл flows.json как...")
                                .add_filter("JSON", &["json"])
                                .save_file() {
                                    match std::fs::copy(&flows_path, &save_path) {
                                        Ok(_) => show_message_dialog("Экспорт: Успех", "Проект успешно экспортирован!"),
                                        Err(err) => show_message_dialog("Экспорт: Ошибка записи", &err.to_string()),
                                    }
                                }
                        }
                    } else {
                        show_message_dialog("Экспорт: Ошибка", "Папка node-red не найдена. Проверьте config.json");
                    }
                }

                //импорт
                if ui.add(egui::Button::new("Импортировать проект").min_size(BUTTON_SIZE)).clicked() {
                    if let Some(ref dir) = self.node_red_data {
                        if let Some(save_path) = FileDialog::new()
                            .set_title("Выберите json файл для импорта")
                            .add_filter("JSON", &["json"])
                            .pick_file() {
                                let res = MessageDialog::new()
                                    .set_title("Внимание!")
                                    .set_description("Импорт проекта приведёт к удалению текущего")
                                    .set_buttons(MessageButtons::YesNo)
                                    .show();
                                if res == MessageDialogResult::Yes {
                                    let flows_path = Path::new(dir).join("flows.json");
                                    match std::fs::read(&save_path) {
                                        Ok(data) => {
                                            match std::fs::write(&flows_path, data) {
                                                Ok(_) =>show_message_dialog("Импорт: Успех", "Проект успешно импортирован!"),
                                                Err(err) => show_message_dialog("Импорт: Ошибка записи", &err.to_string()),
                                            }
                                        }
                                        Err(err) => show_message_dialog("Импорт: Ошибка чтения", &err.to_string()),
                                    }
                                }
                            }
                    }
                }

                //удаление
                if ui.add(egui::Button::new("Удалить текущий проект").min_size(BUTTON_SIZE)).clicked() {
                    if let Some(ref dir) = self.node_red_data {
                        if let Some(flows_path) = get_flows_path(dir) {
                            let res = MessageDialog::new()
                                .set_title("Удаление")
                                .set_description("Вы уверены, что хотите удалить flows.json?")
                                .set_buttons(MessageButtons::YesNo)
                                .show();
                            if res == MessageDialogResult::Yes {
                                match std::fs::remove_file(flows_path) {
                                    Ok(_) => show_message_dialog("Удаление: Успех", "Проект успешно удалён"),
                                    Err(err) => show_message_dialog("Удаление: Ошибка", &err.to_string()),
                                }
                                let res = MessageDialog::new()
                                    .set_title("Удаление")
                                    .set_description("Удалить backup проекта?")
                                    .set_buttons(MessageButtons::YesNo)
                                    .show();
                                if res == MessageDialogResult::Yes {
                                    let backup_path = Path::new(dir).join(".flows.json.backup");
                                    match std::fs::remove_file(backup_path) {
                                        Ok(_) => show_message_dialog("Удаление: Успех", "Backup проекта удалён"),
                                        Err(err) => show_message_dialog("Удаление: Ошибка", &err.to_string()),
                                    }
                                }
                            }
                        }
                    } else {show_message_dialog("Ошибка", "Папка node-red не найдена. Проверьте config.json");}
                }
                ui.label(format!("© {}", env!("CARGO_PKG_AUTHORS")))
            })
        });
    }
}