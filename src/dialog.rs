//dialog.rs
//! Отображает диалоговые окна на основе Message из message.rs
use crate::message::{DialogResult, DialogTypes, FileDialogTypes, Message, MsgTypes};
use rfd::{MessageDialog, MessageButtons, MessageDialogResult, FileDialog};

pub fn show_dialog(msg: &Message) -> DialogResult {
    match &msg.dialog_type {
        // обработка messageDialog
        DialogTypes::Message(msg_type) => match msg_type {
            MsgTypes::Ok | MsgTypes::Err => {
                let result = MessageDialog::new()
                    .set_title(&msg.name)
                    .set_description(&msg.description)
                    .set_buttons(MessageButtons::Ok)
                    .show();

                match result {
                    MessageDialogResult::Ok => DialogResult::Ok,
                    _ => DialogResult::None,
                }
            },
            MsgTypes::YesNo => {
                let result = MessageDialog::new()
                    .set_title(&msg.name)
                    .set_description(&msg.description)
                    .set_buttons(MessageButtons::YesNo)
                    .show();

                match result {
                    MessageDialogResult::Yes => DialogResult::Yes,
                    _ => DialogResult::No,
                }
            },
            MsgTypes::None => DialogResult::None,
        },
        //обработка fileDialog
        DialogTypes::FileDialog(dialog_type, file_types) => {
            let ext_refs: Vec<&str> = file_types.ext.iter().map(|s| s.as_str()).collect();

            match dialog_type {
                FileDialogTypes::Pick => {
                    if let Some(path) = FileDialog::new()
                        .set_title(&msg.name)
                        .add_filter(&file_types.name, &ext_refs)
                        .pick_file()
                    {
                        DialogResult::FilePicked(path)
                    } else {
                        DialogResult::None
                    }
                }

                FileDialogTypes::Save => {
                    if let Some(path) = FileDialog::new()
                        .set_title(&msg.name)
                        .add_filter(&file_types.name, &ext_refs)
                        .save_file()
                    {
                        DialogResult::FileSaved(path)
                    } else {
                        DialogResult::None
                    }
                }
            }
        }
    }
}