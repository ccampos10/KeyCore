mod keyboard;
mod smart_light;
use keyboard::Keyboard;
use smart_light::Device;

use std::{thread, time::Duration};

const TOKEN: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 
    0x00, 0x00, 0x00, 0x00, 
    0x00, 0x00, 0x00, 0x00, 
    0x00, 0x00, 0x00, 0x00
];
    
enum Modo {
    Brightness,
    Temperature,
    ColorR,
    ColorG,
    ColorB,
}

fn search() -> Option<Device> {
    match Device::find(TOKEN) {
        Err(e) => { eprintln!("{}", e); None},
        Ok(dis) => Some(dis)
    }
}

fn decrease(modo: &Modo, device: &mut Device) -> Result<(), String> {
    match modo {
        Modo::Brightness => { device.decrease_brightness() }
        Modo::Temperature => { device.decrease_temperature() }
        Modo::ColorR => { device.decrease_color_r() }
        Modo::ColorG => { device.decrease_color_g() }
        Modo::ColorB => { device.decrease_color_b() }
    }
}

fn increase(modo: &Modo, device: &mut Device) -> Result<(), String> {
    match modo {
        Modo::Brightness => { device.increase_brightness() }
        Modo::Temperature => { device.increase_temperature() }
        Modo::ColorR => { device.increase_color_r() }
        Modo::ColorG => { device.increase_color_g() }
        Modo::ColorB => { device.increase_color_b() }
    }
}

fn codigo() {
    let mut keyboard = Keyboard::new();
    let mut device: Option<Device> = search();
    let mut modo_actual = Modo::Brightness;

    loop {
        match keyboard.read() {
            Ok(value) => {
                // println!("Mensaje leido: {:?}", value);
                if device.is_none() {device = search();}
                match value {
                    1 => {
                        if let Some(dis) = device.as_mut() {
                            if let Err(e) = dis.toggle_light() { eprintln!("{}", e); device=None; }
                        }
                    }
                    2 => {
                        if let Some(dis) = device.as_mut() {
                            if let Err(e) = decrease(&modo_actual, dis) { eprintln!("{}", e); device=None; }
                        }
                    }
                    3 => {
                        if let Some(dis) = device.as_mut() {
                            if let Err(e) = increase(&modo_actual, dis) { eprintln!("{}", e); device=None; }
                        }
                    }
                    5 => {
                        modo_actual = Modo::Brightness;
                    }
                    6 => {
                        modo_actual = Modo::Temperature;
                    }
                    7 => {
                        modo_actual = Modo::ColorR;
                    }
                    8 => {
                        modo_actual = Modo::ColorG;
                    }
                    9 => {
                        modo_actual = Modo::ColorB;
                    }

                    _ => {}
                }
            },
            Err(e) => {
                if e.contains("Fatal") {
                    eprintln!("{:?}", e);
                }
                if e.contains("farsante") {break;}
                let res = keyboard.search_device();
                
                if !res {
                    thread::sleep(Duration::from_millis(500)); // wait 0.5 second before retry it
                }

            }
        }
    }
}

/////////////////////////////////////
/////////////////////////////////////
use std::ffi::OsString;
use windows_service::{
    define_windows_service,
    service::{ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType},
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
};

const SERVICE_NAME: &str = "rk_keyboard_driver";

define_windows_service!(ffi_service_main, my_service_main);

fn my_service_main(_arguments: Vec<OsString>) {
    run_service();
}

fn run_service() {
    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            ServiceControl::Stop => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    let status_handle = service_control_handler::register(SERVICE_NAME, event_handler).unwrap();

    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    }).unwrap();

    // 🔁 Tu lógica aquí
    codigo();
}

fn main() -> Result<(), windows_service::Error> {
    let _ = service_dispatcher::start(SERVICE_NAME, ffi_service_main);
    Ok(())
}
/////////////////////////////////////
/////////////////////////////////////

// enum Modo {
//     Brightness,
//     Temperature,
//     ColorR,
//     ColorG,
//     ColorB,
// }

// fn search() -> Option<Device> {
//     match Device::find(TOKEN) {
//         Err(e) => { eprintln!("{}", e); None},
//         Ok(dis) => Some(dis)
//     }
// }

// fn decrease(modo: &Modo, device: &mut Device) -> Result<(), String> {
//     match modo {
//         Modo::Brightness => { device.decrease_brightness() }
//         Modo::Temperature => { device.decrease_temperature() }
//         Modo::ColorR => { device.decrease_color_r() }
//         Modo::ColorG => { device.decrease_color_g() }
//         Modo::ColorB => { device.decrease_color_b() }
//     }
// }

// fn increase(modo: &Modo, device: &mut Device) -> Result<(), String> {
//     match modo {
//         Modo::Brightness => { device.increase_brightness() }
//         Modo::Temperature => { device.increase_temperature() }
//         Modo::ColorR => { device.increase_color_r() }
//         Modo::ColorG => { device.increase_color_g() }
//         Modo::ColorB => { device.increase_color_b() }
//     }
// }


// fn main() {
//     let mut keyboard = Keyboard::new();
//     let mut device: Option<Device> = search();
//     let mut modo_actual = Modo::Brightness;

//     loop {
//         match keyboard.read() {
//             Ok(value) => {
//                 // println!("Mensaje leido: {:?}", value);
//                 if device.is_none() {device = search();}
//                 match value {
//                     1 => {
//                         if let Some(dis) = device.as_mut() {
//                             if let Err(e) = dis.toggle_light() { eprintln!("{}", e); device=None; }
//                         }
//                     }
//                     2 => {
//                         if let Some(dis) = device.as_mut() {
//                             if let Err(e) = decrease(&modo_actual, dis) { eprintln!("{}", e); device=None; }
//                         }
//                     }
//                     3 => {
//                         if let Some(dis) = device.as_mut() {
//                             if let Err(e) = increase(&modo_actual, dis) { eprintln!("{}", e); device=None; }
//                         }
//                     }
//                     5 => {
//                         modo_actual = Modo::Brightness;
//                     }
//                     6 => {
//                         modo_actual = Modo::Temperature;
//                     }
//                     7 => {
//                         modo_actual = Modo::ColorR;
//                     }
//                     8 => {
//                         modo_actual = Modo::ColorG;
//                     }
//                     9 => {
//                         modo_actual = Modo::ColorB;
//                     }

//                     _ => {}
//                 }
//             },
//             Err(e) => {
//                 if e.contains("Fatal") {
//                     eprintln!("{:?}", e);
//                 }
//                 if e.contains("farsante") {break;}
//                 let res = keyboard.search_device();
                
//                 if !res {
//                     thread::sleep(Duration::from_millis(500)); // wait 0.5 second before retry it
//                 }

//             }
//         }
//     }
// }