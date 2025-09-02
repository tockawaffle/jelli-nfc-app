pub mod qol;
pub mod readers;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    use crate::qol::setup::{
        check_user_is_authenticated, save_credentials, setup, AuthenticationState, SetupState,
    };
    use crate::qol::state_manager::PoisonSafe;
    use crate::readers::acr122u::commands::{
        cancel_read, cancel_write, connect_reader, get_card_atr, get_card_uid, get_connection,
        get_reader_firmware, is_card_present, read_card, write_card, ReadState, WriteState,
    };
    use std::sync::Arc;

    tauri::Builder::default()
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_single_instance::init(|_, _, _| {}))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .manage(PoisonSafe::new(Arc::new(ReadState::default())))
        .manage(PoisonSafe::new(Arc::new(WriteState::default())))
        .manage(PoisonSafe::new(SetupState::default()))
        .manage(PoisonSafe::new(AuthenticationState::default()))
        .invoke_handler(tauri::generate_handler![
            connect_reader,
            get_connection,
            read_card,
            write_card,
            cancel_read,
            cancel_write,
            get_card_uid,
            get_card_atr,
            get_reader_firmware,
            is_card_present,
            setup,
            save_credentials,
            check_user_is_authenticated,
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
