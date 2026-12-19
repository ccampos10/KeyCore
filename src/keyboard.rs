use hidapi::{HidApi, HidDevice, HidError, HidResult};

const VID: u16 = 0x0C45;
const PID: u16 = 0x8016;

pub struct Keyboard {
    api: HidApi,
    device: Option<HidDevice>
}

impl Keyboard {
    pub fn new() -> Self {
        let api = HidApi::new().unwrap();
        let device: Option<HidDevice> = None;
        Keyboard {
            api,
            device
        }
    }

    fn _refresh_devices_list(&mut self) {
        let _ = self.api.reset_devices();
        let _ = self.api.add_devices(VID, PID);
    }

    fn _get_device(&self) -> HidResult<HidDevice> {
        for d in self.api.device_list() {
            if d.vendor_id() == VID && d.product_id() == PID && d.usage_page() == 0xff60 && d.usage() == 0x61 {
                return self.api.open_path(d.path());
            }
        }
        return Err(HidError::HidApiError { message: ("No se encontro ningun dispositivo".to_string()) });
    }

    // pub fn is_conected(&self) -> bool {
    //     match self.device {
    //         Some(ref d) => {
    //             match d.get_device_info() {
    //                 Ok(_) => true,
    //                 Err(_) => false
    //             }
    //         },
    //         None => false
    //     }
    // }

    pub fn read(&self) -> Result<u8, String> {
        let mut buf = [0u8; 64];

        match self.device {
            Some(ref device) => {
                match device.read(&mut buf) {
                    Ok(_len) => {
                        if buf[0] == 0x47 && buf[1] == 0x43 {return Ok(buf[2])} // GC on hexadecimal
                        else {return Err("Fatal - Dispositivo farsante".to_string())}
                    },
                    Err(e) => {
                        // self.device = None;
                        Err(format!("Fatal - Error al intentar leer datos: {}", e))
                    }
                }
            }
            None => {
                Err("Dispositivo no conectado".to_string())
            }
        }
    }

    pub fn search_device(&mut self) -> bool {
        self.device = None;
        self._refresh_devices_list();
        let device = self._get_device();
        match device {
            Ok(d) => {
                self.device = Some(d);
                true
            }
            Err(_e) => {
                false
            }
        }
    }


}