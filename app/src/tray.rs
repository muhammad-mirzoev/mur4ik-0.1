mod menu;

use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    TrayIconBuilder,
};
use image;

#[cfg(target_os = "windows")]
use winit::event_loop::{ControlFlow, EventLoopBuilder};
#[cfg(target_os = "windows")]
use winit::platform::windows::EventLoopBuilderExtWindows;

use crate::config;

// Иконка вшивается в бинарник, поэтому трей работает из любой папки и на любой машине
const TRAY_ICON_BYTES: &[u8] = include_bytes!("../icons/32x32.png");

pub fn init() {
    // Трей живёт в отдельном потоке.
    // @TODO: macOS — трей требует главный поток, поэтому там он пока отключён (см. main.rs).
    std::thread::spawn(|| {
        // load tray icon
        let icon = load_icon();

        // form tray menu (id пунктов идут подряд: 1000 — Перезапуск, 1001 — Настройки, 1002 — Выход)
        let tray_menu = Menu::with_items(&[
            &MenuItem::new(menu::TrayMenuItem::Restart.label(), true, None),
            &MenuItem::new(menu::TrayMenuItem::Settings.label(), true, None),
            &MenuItem::new(menu::TrayMenuItem::Exit.label(), true, None),
        ]);

        // ---------- Windows: цикл событий winit ----------
        #[cfg(target_os = "windows")]
        {
            let _tray_icon = TrayIconBuilder::new()
                .with_menu(Box::new(tray_menu))
                .with_tooltip(config::TRAY_TOOLTIP)
                .with_icon(icon)
                .build()
                .unwrap();

            let event_loop = EventLoopBuilder::new().with_any_thread(true).build();
            let menu_channel = MenuEvent::receiver();

            event_loop.run(move |_event, _, control_flow| {
                *control_flow = ControlFlow::Poll;

                if let Ok(event) = menu_channel.try_recv() {
                    handle_menu_event(event);
                }

                // не нагружаем процессор бесконечным опросом
                std::thread::sleep(std::time::Duration::from_millis(50));
            });
        }

        // ---------- Linux: цикл событий GTK ----------
        // winit на Linux не использует GTK, а трею он нужен, поэтому крутим GTK-цикл сами.
        #[cfg(target_os = "linux")]
        {
            if gtk::init().is_err() {
                error!("GTK не удалось инициализировать — трей недоступен.");
                return;
            }

            let _tray_icon = TrayIconBuilder::new()
                .with_menu(Box::new(tray_menu))
                .with_tooltip(config::TRAY_TOOLTIP)
                .with_icon(icon)
                .build()
                .unwrap();

            let menu_channel = MenuEvent::receiver();

            gtk::glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
                if let Ok(event) = menu_channel.try_recv() {
                    handle_menu_event(event);
                }

                gtk::glib::Continue(true)
            });

            gtk::main();
        }
    });

    info!("Tray initialized.");
}

fn handle_menu_event(event: MenuEvent) {
    match event.id {
        1000 => restart_app(),
        1001 => open_settings(),
        1002 => std::process::exit(0),
        _ => {}
    }
}

/// Запускает новую копию ассистента (она подождёт, пока эта освободит порт) и закрывает текущую.
fn restart_app() {
    if let Ok(exe) = std::env::current_exe() {
        if std::process::Command::new(exe).spawn().is_ok() {
            std::process::exit(0);
        }
    }
}

/// Открывает окно настроек (mur4ik-gui), если оно лежит рядом с ассистентом.
fn open_settings() {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let name = if cfg!(target_os = "windows") { "mur4ik-gui.exe" } else { "mur4ik-gui" };
            let gui = dir.join(name);

            if gui.exists() {
                let _ = std::process::Command::new(gui).spawn();
            } else {
                warn!("mur4ik-gui не найден рядом с ассистентом: {}", gui.display());
            }
        }
    }
}

fn load_icon() -> tray_icon::icon::Icon {
    let (icon_rgba, icon_width, icon_height) = {
        let image = image::load_from_memory(TRAY_ICON_BYTES)
            .expect("Failed to decode tray icon")
            .into_rgba8();
        let (width, height) = image.dimensions();
        let rgba = image.into_raw();
        (rgba, width, height)
    };
    tray_icon::icon::Icon::from_rgba(icon_rgba, icon_width, icon_height)
        .expect("Failed to open icon")
}
