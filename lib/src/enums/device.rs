use crate::structs::{smart_socket::SmartSocket, smart_thermometer::SmartThermometer};

pub enum Device {
    Socket(SmartSocket),
    Thermometer(SmartThermometer),
}
