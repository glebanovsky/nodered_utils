//main.rs
//! Точка входа. Читает Config. Запускает приложение.
#![windows_subsystem = "windows"]

use std::{fs, path::PathBuf};
use rfd;

mod ui;
mod bl;
mod load_icon;
mod dialog;
mod message;

fn main() {
    let config = match Config::read("config.json") {
        Ok(config) => config,
        Err(err) => {
            if rfd::MessageDialog::new()
                .set_title("config.json: Ошибка")
                .set_description(&format!("Ошибка: {}", err))
                .set_buttons(rfd::MessageButtons::Ok)
                .show()
                == rfd::MessageDialogResult::Ok
            {
                std::process::exit(1);
            }
            unreachable!();
        }
    };

    if ui::run_app(bl::Logic::new(config)).is_err() {
        std::process::exit(1);
    }
}

#[derive(serde::Deserialize)]
pub struct Config {
    node_red_data_dir: String,
}
impl Config {
    pub fn read(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
        let content: String = fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }
    
    pub fn get_node_red_data_dir(&self) -> PathBuf {
        PathBuf::from(&self.node_red_data_dir)
    }
}
