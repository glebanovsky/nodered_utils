//message.rs
//! Основная структура для взаимодействия отдельных частей приложения. Используется в dialog.rs для отображения диалоговых окон
use std::path::PathBuf;

/// name - заголовок окна, description - его "внутрянка", dialog_type - тип, позволяющий определить что это за сообщение (MessageDialog или FileDialog)
pub struct Message {
    pub name: String,
    pub description: String,
    pub dialog_type: DialogTypes,
}

pub enum DialogTypes {
    Message(MsgTypes),
    FileDialog(FileDialogTypes, FileTypes)
}

pub enum MsgTypes {
    Ok,
    Err,
    None,
    YesNo,
}

pub enum FileDialogTypes {
    Save,
    Pick,
}

pub struct FileTypes {
    pub name: String,
    pub ext: Vec<String>,
}

impl FileTypes {
    pub fn new(name: &str, ext: &[&str]) -> FileTypes {
        FileTypes { name: name.to_string(), ext: ext.iter().map(|e| e.to_string()).collect() }
    }
}

pub enum DialogResult {
    None,
    Ok,
    Err,
    Yes,
    No,
    FileSaved(PathBuf),
    FilePicked(PathBuf),
}

impl Message {
    fn new(name: &str, description: &str, dialog_type: DialogTypes) -> Message {
        Message{ name: name.to_string(), description: description.to_string(), dialog_type}
    }
    pub fn new_ok(name: &str, description: &str) -> Message {
        Self::new(name, description,  DialogTypes::Message(MsgTypes::Ok))
    }
    pub fn new_err(name: &str, description: &str) -> Message {
        Self::new(name, description,  DialogTypes::Message(MsgTypes::Err))
    }
    pub fn new_none() -> Message {
        Self::new("", "",  DialogTypes::Message(MsgTypes::None))
    }
    pub fn new_yes_no(name: &str, description: &str) -> Message {
        Self::new(name, description,  DialogTypes::Message(MsgTypes::YesNo))
    }
    pub fn new_file_save(file_types: FileTypes) -> Message {
        Self::new("Сохранить файл", "",  DialogTypes::FileDialog(FileDialogTypes::Save, file_types))
    }
    pub fn new_file_pick(file_types: FileTypes) -> Message {
        Self::new("Выбрать файл", "",  DialogTypes::FileDialog(FileDialogTypes::Pick, file_types))
    }
}