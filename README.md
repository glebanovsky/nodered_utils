# nodered_utils v0.1.1
Небольшая программа для автоматизации некоторых задач связанных с node-red

---

### Быстрый старт
1) Создайте файл config.json в той же папке, где находится исполняемый файл:
```json
{
  "node_red_data_dir": "C:\\Users\\ВашеИмя\\.node-red"
}
//Укажите путь к директории данных Node-RED (это папка, где лежат flows.json, settings.js и т.д.).
```
2) Запустите приложение

---

## Функционал
### Импорт проекта
Импортирует выбранный flows.json в node-red

*просто заменяет файл

### Экспорт проекта
Экспортирует flows.json из папки node-red в указанную директорию

*Тоже самое можно сделать в самом node-red (ctrl+e)

### Удаление проекта
Удаляет файл flows.json (и .flows.json.backup при желании) из папки node-red

---

## Архитектура
bl.rs - бизнес-логика. работает с файлами напрямую.
ui.rs - отрисовка ui через egui и вызов функций из bl.rs
message.rs + dialog.rs - абстракция над базовыми диалогами rfd.
main.rs - точка входа. чтение конфига. запускприложения

---

## Инструкция по сборке
```bash
git clone https://github.com/glebanovsky/nodered_utils.git
cd nodered_utils
cargo build --release
```
после сборки запустите target/release/nodered_utils.exe