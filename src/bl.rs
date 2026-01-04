//! bl.rs
//! Основной модуль бизнес логики, реализует работу с файлами flows.json и .flows.json.backup
use std::path::PathBuf;
use open;
use crate::message::Message;
use crate::Config;

pub struct Logic {
    config: Config,
    pub flows_alive: bool,
    pub backup_alive: bool,
}
impl Logic {
    pub fn new(config: Config) -> Logic {
        let dir = config.get_node_red_data_dir();
        let flows_alive = dir.join("flows.json").exists();
        let backup_alive = dir.join(".flows.json.backup").exists();
        Self{
            config,
            flows_alive,
            backup_alive
        }
    }

    pub fn open_dir(&self) -> Message {
        match open::that(self.config.get_node_red_data_dir()) {
            Ok(_) => Message::new_none(),
            Err(err) => Message::new_err("Открытие папки: Ошибка", &format!("Ошибка: \n{}", err)),
        }
    }
    pub fn export_flows(&self, path_to: &PathBuf) -> Message {
        let flows_path = self.config.get_node_red_data_dir().join("flows.json");
        match std::fs::copy(flows_path, path_to) {
            Ok(_) => Message::new_ok("Экспорт: Успешно", &format!("Файл flows.json успешно экспортирован по пути: {}", path_to.display())),
            Err(err) => Message::new_err("Экспорт: Ошибка", &format!("Ошибка при экспорте: \n{}", err)),
        }
    }

    pub fn import_flows(&self, path_from: &PathBuf) -> Message {
        let flows_path = self.config.get_node_red_data_dir().join("flows.json");
        let content = match std::fs::read(path_from) {
            Ok(c) => c,
            Err(err) => return Message::new_err("Импорт проекта: Ошибка чтения", &format!("Ошибка: \n{}", err)),
        };
        match std::fs::write(flows_path, content) {
            Ok(_) => Message::new_ok("Импорт проекта: Успешно", &format!("Файл {} успешно импортирован", path_from.display())),
            Err(err) => Message::new_err("Импорт проекта: Ошибка записи", &format!("Ошибка: \n{}", err)),
        }
    }

    fn delete_file(&self, filename: &str) -> Result<(), std::io::Error> {
        let file_path = self.config.get_node_red_data_dir().join(filename);
        std::fs::remove_file(file_path)
    }

    pub fn delete_flows_and_backup(&self, delete_backup: bool) -> Message {
        let delete_status_flows =  self.delete_file("flows.json");
        let delete_status_backup = if delete_backup == true {
            self.delete_file(".flows.json.backup")
        } else {
            Ok(())
        };
        if delete_status_flows.is_ok() && delete_status_backup.is_ok() {
            Message::new_ok("Удаление: Успешно!", "Всё успешно удалено")
        } else {
           let mut errors = Vec::new();
            if let Err(e) = delete_status_flows {
                errors.push(format!("flows.json: {}", e));
            }
            if let Err(e) = delete_status_backup {
                errors.push(format!(".flows.json.backup: {}", e));
            }

            Message::new_err(
                "Удаление: Ошибка",
                &format!("Не удалось удалить файлы:\n{}", errors.join("\n"))
            )
        }
    }
    fn check_file_alive(&self, filename: &str) -> bool {
        self.config.get_node_red_data_dir().join(filename).exists()
    }

    pub fn check_flows_and_backup(&mut self) {
        self.flows_alive = self.check_file_alive("flows.json");
        self.backup_alive = self.check_file_alive(".flows.json.backup");
    }
}