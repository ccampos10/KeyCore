use std::{net::UdpSocket, time::Duration};
use std::time::{SystemTime, UNIX_EPOCH};
use md5::{Md5, Digest};
use aes::{Aes128, cipher::{BlockEncryptMut, KeyIvInit, block_padding::NoPadding}};
use cbc::Encryptor;
// use aes::cipher::block_padding::Pkcs7;

const PORT: u16 = 54321;
const PC_PORT: u16 = 54322;
const MAX_MESSAGE_SIZE: usize = 1024;

struct Packet {ip: String, port: u16, message: [u8; MAX_MESSAGE_SIZE], len: usize}

impl Packet {
    pub fn new(ip: String, port: u16, message: [u8; MAX_MESSAGE_SIZE], len: usize) -> Self {
        Packet { ip, port, message, len }
    }
    pub fn new_broadcast(port: u16, message: [u8; MAX_MESSAGE_SIZE], len: usize) -> Self {
        Packet { ip: "255.255.255.255".to_string(), port, message, len }
    }
    pub fn get_full_ip(&self) -> String {format!("{}:{}", self.ip, self.port)}
    pub fn get_message(&self) -> &[u8] {&self.message[..self.len]}
}

struct Color {r: u8, g: u8, b: u8}

impl Color {
    pub fn new() -> Self {
        Color{r: 0, g: 0, b:0}
    }
}

struct State {
    esta_prendido: bool,
    temperatura: u16,
    brillo: u8,
    color: Color
}

impl State {
    pub fn new() -> Self {
        State{esta_prendido: true, temperatura: 1700, brillo: 0, color: Color::new()}
    }
}

pub struct Device {
    ip: String,
    time_dis: u32,
    time_loc: u64,
    state: State,
    token: [u8; 16]
}

impl Device {
    fn build_packet(&self, method: &str, params: &str) -> Result<Packet, String> {
        let instrucciones = format!("{{ \"id\": 100, \"method\": \"{}\", \"params\": [{}] }}", method, params);
        let instrucciones_str: &str = instrucciones.as_str();

        let padding_size: usize = 64 - (instrucciones_str.len() % 64);
        let instrucciones_size = instrucciones_str.len() + padding_size;
        if instrucciones_size+32 > MAX_MESSAGE_SIZE {return Err("Error: Se exede el tamaño maximo de mensaje permitido".to_string());}
        
        let mut instrucciones_padded = [padding_size as u8; MAX_MESSAGE_SIZE];
        instrucciones_padded[..instrucciones_str.len()].copy_from_slice(instrucciones_str.as_bytes());

        let key: [u8; 16] = Md5::digest(self.token).into();
        let mut hasher = Md5::new();
        hasher.update(key);
        hasher.update(self.token);
        let iv: [u8; 16] = hasher.finalize().into();

        // gpt dice que siempre se agrega un bloque de padding, comprobar esto
        let encriptado_res = Encryptor::<Aes128>::new(&key.into(), &iv.into())
            .encrypt_padded_mut::<NoPadding>(&mut instrucciones_padded, instrucciones_size);
        match encriptado_res {
            Err(e) => return Err(format!("{}", e)),
            Ok(encriptado) => {
                // println!("largo methodo{}", encriptado.len());
                // println!("largo calculado{}", instrucciones_size);

                let aditional_time = (SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() - self.time_loc) as u32;
                let final_time = self.time_dis + aditional_time;

                let mut mensaje = [0u8; MAX_MESSAGE_SIZE];
                mensaje[0] = 0x21;
                mensaje[1] = 0x31;
                mensaje[2] = ((instrucciones_size + 32)/256) as u8;
                mensaje[3] = ((instrucciones_size + 32)%256) as u8;
                mensaje[8] = 30;
                mensaje[9] = 89;
                mensaje[10] = 252;
                mensaje[11] = 210;
                mensaje[12..16].copy_from_slice(&final_time.to_be_bytes());
                mensaje[32..(32+instrucciones_size)].copy_from_slice(encriptado);
                
                let mut checksum: [u8; _] = [0u8; MAX_MESSAGE_SIZE];
                checksum[..16].copy_from_slice(&mensaje[..16]);
                checksum[16..32].copy_from_slice(&self.token);
                checksum[32..(32+instrucciones_size)].copy_from_slice(encriptado);
                // let checksum_md5 = md5::compute(checksum).0;
                let checksum_md5: [u8; 16] = Md5::digest(&checksum[..(32+instrucciones_size)]).into();
                mensaje[16..32].copy_from_slice(&checksum_md5);
                
                // return Ok((mensaje, 32+instrucciones_size));
                return Ok(Packet::new(self.ip.clone(), PORT, mensaje, 32+instrucciones_size));
            }
        }
    }

    fn send(message: Packet) -> Result<Packet, String> {
        if let Ok(socket) = UdpSocket::bind(format!("0.0.0.0:{}",PC_PORT)) {
            if let Err(e) = socket.set_broadcast(true) {
                return Err(format!("Ocurrio un error al activar el broadcast: {}", e));
            }
            if let Err(e) = socket.send_to(message.get_message(), message.get_full_ip()) {
                return Err(format!("Ocurrio un error al enviar el mensaje: {}", e));
            }
            if let Err(e) = socket.set_read_timeout(Some(Duration::from_secs(2))) {
                return Err(format!("Ocurrio un error al configurar el timeout: {}", e));
            }
            
            let mut buf = [0u8; 1024];
            let res = socket.recv_from(&mut buf);
            match res {
                Ok((len, src)) => {
                    ///////////////////////////////////
                    ///////////////////////////////////
                    // println!("Respuesta desde {}: {:?}", src, &buf[..len]);
                    // println!("En hex: ");
                    // for byte in &buf[..len] {
                    //     print!("{:02x}", byte);
                    // }
                    // println!("\n");
                    ///////////////////////////////////
                    ///////////////////////////////////
                    if src.is_ipv6() { return Err("Ocurrior un error, no se pueden manejar ipv6".to_string()); }
                    return  Ok(Packet::new(src.ip().to_string(), src.port(), buf, len));
                }
                Err(e) => { return Err(format!("Ocurrio un error al recivir el packete: {}", e)); }
            }
        }
        return Err("Ocurrio un error al crear el socket UDP".to_string());
    }

    fn update_time_from_res(&mut self, res: Packet) {
        let time: [u8; 4] = res.get_message()[12..16].try_into().unwrap();
        self.time_dis = u32::from_be_bytes(time);
        self.time_loc = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    }

    fn build_and_send(&mut self, method: &str, params: &str) -> Result<(), String> {
        match self.build_packet(method, params) {
            Err(e) => Err(e),
            Ok(paquete) => {
                let res = Device::send(paquete);
                if let Err(e) = res { return Err(e); }
                self.update_time_from_res(res.unwrap());
                return Ok(());
            }
        }
    }
    
    pub fn new(ip: String, token: [u8; 16], time_dis: u32) -> Self {
        Device{ip, time_dis, time_loc: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(), state: State::new(), token}
    }

    pub fn find(token: [u8; 16]) -> Result<Device, String> {
        let mut hello_mensaje = [0u8; MAX_MESSAGE_SIZE];
        hello_mensaje[..32].copy_from_slice(&[
            0x21, 0x31, 0x00, 0x20, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
            0xff, 0xff
        ]);
        let message = Packet::new_broadcast(PORT, hello_mensaje, 32);

        match Device::send(message) {
            Ok(dis) => {
                if dis.port != PORT {
                    return Err("Ocurrio un error, los puertos no coinciden".to_string());
                }
                let time: [u8; 4] = dis.get_message()[12..16].try_into().unwrap();
                Ok(Device::new(dis.ip, token, u32::from_be_bytes(time)))
            }
            Err(e) => return Err(e)
        }
    }

    pub fn toggle_light(&mut self) -> Result<(), String> {
        let option;
        if self.state.esta_prendido { option="\"off\""; }
        else { option="\"on\""; }
        let res = self.build_and_send("set_power", option);
        if res.is_ok() { self.state.esta_prendido = !self.state.esta_prendido; }
        res
    }

    pub fn increase_brightness(&mut self) -> Result<(), String> {
        const STEP: u8 = 10;
        let mut option = self.state.brillo+STEP;
        if option > 100 { option = 100; }

        let res = self.build_and_send("set_bright", &option.to_string());
        if res.is_ok() { self.state.brillo = option; }
        res
    }

    pub fn decrease_brightness(&mut self) -> Result<(), String> {
        const STEP: u8 = 10;
        let mut option = self.state.brillo;
        if option < 10 { option = 10; }
        option = option-STEP;

        let res = self.build_and_send("set_bright", &option.to_string());
        if res.is_ok() { self.state.brillo = option; }
        res
    }

    pub fn increase_temperature(&mut self) -> Result<(), String> {
        const STEP: u16 = 100;
        let mut option = self.state.temperatura+STEP;
        if option > 6500 { option = 6500; }

        let res = self.build_and_send("set_ct_abx", &option.to_string());
        if res.is_ok() { self.state.temperatura = option; }
        res
    }

    pub fn decrease_temperature(&mut self) -> Result<(), String> {
        const STEP: u16 = 100;
        let mut option = self.state.temperatura-STEP;
        if option < 1700 { option = 1700; }

        let res = self.build_and_send("set_ct_abx", &option.to_string());
        if res.is_ok() { self.state.temperatura = option; }
        res
    }

    pub fn increase_color_r(&mut self) -> Result<(), String> {
        const STEP: u8 = 20;
        let mut option = self.state.color.r;
        if option > 235 { option = 235; }
        option = option+STEP;
        let val = u32::from_be_bytes([0, option, self.state.color.g, self.state.color.b]);

        let res = self.build_and_send("set_rgb", &val.to_string());
        if res.is_ok() { self.state.color.r = option; }
        res
    }

    pub fn decrease_color_r(&mut self) -> Result<(), String> {
        const STEP: u8 = 20;
        let mut option = self.state.color.r;
        if option < 20 { option = 20; }
        option = option-STEP;
        let val = u32::from_be_bytes([0, option, self.state.color.g, self.state.color.b]);

        let res = self.build_and_send("set_rgb", &val.to_string());
        if res.is_ok() { self.state.color.r = option; }
        res
    }

    pub fn increase_color_g(&mut self) -> Result<(), String> {
        const STEP: u8 = 20;
        let mut option = self.state.color.g;
        if option > 235 { option = 235; }
        option = option+STEP;
        let val = u32::from_be_bytes([0, self.state.color.r, option, self.state.color.b]);

        let res = self.build_and_send("set_rgb", &val.to_string());
        if res.is_ok() { self.state.color.g = option; }
        res
    }

    pub fn decrease_color_g(&mut self) -> Result<(), String> {
        const STEP: u8 = 20;
        let mut option = self.state.color.g;
        if option < 20 { option = 20; }
        option = option-STEP;
        let val = u32::from_be_bytes([0, self.state.color.r, option, self.state.color.b]);

        let res = self.build_and_send("set_rgb", &val.to_string());
        if res.is_ok() { self.state.color.g = option; }
        res
    }

    pub fn increase_color_b(&mut self) -> Result<(), String> {
        const STEP: u8 = 20;
        let mut option = self.state.color.b;
        if option > 235 { option = 235; }
        option = option+STEP;
        let val = u32::from_be_bytes([0, self.state.color.r, self.state.color.g, option]);

        let res = self.build_and_send("set_rgb", &val.to_string());
        if res.is_ok() { self.state.color.b = option; }
        res
    }

    pub fn decrease_color_b(&mut self) -> Result<(), String> {
        const STEP: u8 = 20;
        let mut option = self.state.color.b;
        if option < 20 { option = 20; }
        option = option-STEP;
        let val = u32::from_be_bytes([0, self.state.color.r, self.state.color.g, option]);

        let res = self.build_and_send("set_rgb", &val.to_string());
        if res.is_ok() { self.state.color.b = option; }
        res
    }

}
