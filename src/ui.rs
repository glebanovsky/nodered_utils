//ui.rs
//! Отрисовывает приложение, обрабатывает ввод пользователя, вызывает функции bl.rs и передает их Message результаты в dialog.rs
use eframe::{egui};
use crate::dialog::show_dialog;
use crate::bl;
use crate::message::{Message, DialogResult, FileTypes};

//window settings
const WINDOW_SIZE: egui::Vec2 = egui::Vec2::new(300.0, 260.0);
const MIN_WINDOW_SIZE: egui::Vec2 = egui::Vec2::new(300.0, 260.0);
const WINDOW_RESIZE: bool =  false;

//button settings
const BUTTON_SIZE: egui::Vec2 = egui::Vec2::new(250.0, 42.0);


/// функция для запуска приложения, принимает в себя объект Logic из bl.rs
pub fn run_app(logic: bl::Logic) -> Result<(), eframe::Error> {
    let icon_data = crate::load_icon::load_icon();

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
        Box::new(|_cc| Ok(Box::new(App::new(logic)))),
    )
}

/// Основная структура приложения, хранит в себе экземпляр bl::Logic
struct App {
    logic: bl::Logic
}
impl App {
    fn new(logic: bl::Logic) -> Self {
        Self {
            logic: logic,
        }
    }
}

/// Реализация eframe для структуры App
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                
                self.logic.check_flows_and_backup();
                ui.label(format!("flows.json существует: {}", &self.logic.flows_alive));
                ui.label(format!(".flows.json.backup существует: {}", &self.logic.backup_alive));

                //открыть папку
                if ui.add(egui::Button::new("Открыть папку node-red").min_size(BUTTON_SIZE)).clicked() {
                   show_dialog(&self.logic.open_dir());
                }
                // экспорт
                if ui.add(egui::Button::new("Экспортировать текущий проект").min_size(BUTTON_SIZE)).clicked() {
                    let file_types = FileTypes::new("JSON", &["json"]);
                    let dialog_result  = show_dialog(&Message::new_file_save(file_types));
                    if let DialogResult::FileSaved(path_to) = dialog_result {
                        show_dialog(&self.logic.export_flows(&path_to));
                    }
                }

                // //импорт
                if ui.add(egui::Button::new("Импортировать проект").min_size(BUTTON_SIZE)).clicked() {
                    let file_types = FileTypes::new("JSON", &["json"]);
                    let dialog_result = show_dialog(&Message::new_file_pick(file_types));
                    if let DialogResult::FilePicked(path_from) = dialog_result {
                        show_dialog(&self.logic.import_flows(&path_from));
                    }
                }

                //удаление
                if ui.add(egui::Button::new("Удалить текущий проект").min_size(BUTTON_SIZE)).clicked() {
                    let delete_backup: bool = match show_dialog(&Message::new_yes_no("Удаление", "Удалить backup файл?")) {
                        DialogResult::Yes => true,
                        _ => false,
                    };
                    match show_dialog(&Message::new_yes_no("Удаление: Подтверждение", "Вы уверены? Данные безвозравтно будут удалены.")) {
                        DialogResult::Yes => show_dialog(&self.logic.delete_flows_and_backup(delete_backup)),
                        _ => DialogResult::No
                    };
                    
                }
                ui.label(format!("© {}", env!("CARGO_PKG_AUTHORS")))
            })
        });
    }
}