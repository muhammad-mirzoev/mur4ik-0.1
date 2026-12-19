// Простой канал управления ассистентом на localhost.
//
// Зачем он нужен:
//  * защита от запуска второй копии (две копии не должны одновременно слушать микрофон);
//  * GUI определяет, запущен ли ассистент (достаточно подключиться к порту);
//  * GUI может корректно остановить ассистента командой "quit" — на любой ОС, без kill/taskkill.
//
// Слушаем только 127.0.0.1, наружу ничего не доступно.

use std::io::Read;
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

pub const CONTROL_PORT: u16 = 47891;

/// Занимает порт управления. Возвращает false, если ассистент уже запущен.
/// При перезапуске новая копия немного ждёт, пока старая освободит порт.
pub fn start() -> bool {
    let mut listener: Option<TcpListener> = None;

    for _ in 0..40 {
        match TcpListener::bind(("127.0.0.1", CONTROL_PORT)) {
            Ok(l) => {
                listener = Some(l);
                break;
            }
            Err(_) => thread::sleep(Duration::from_millis(250)),
        }
    }

    let listener = match listener {
        Some(l) => l,
        None => return false,
    };

    thread::spawn(move || {
        for stream in listener.incoming() {
            if let Ok(mut stream) = stream {
                let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));

                let mut buf = [0u8; 16];
                if let Ok(n) = stream.read(&mut buf) {
                    if n >= 4 && &buf[..4] == b"quit" {
                        info!("Quit command received from GUI.");
                        std::process::exit(0);
                    }
                }
            }
        }
    });

    true
}
