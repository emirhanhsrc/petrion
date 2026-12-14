//! Windows Bluetooth: the classic device list and a Winsock RFCOMM socket.

use super::sockets::{Sessions, Stream};
use super::PairedDevice;
use std::mem::{size_of, zeroed};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::Once;
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::Bluetooth::*;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Networking::WinSock::*;

/// Serial Port Profile; Windows looks the channel up from it.
const SERIAL_PORT: GUID = GUID::from_u128(0x00001101_0000_1000_8000_00805f9b34fb);
const NO_WINDOW: u32 = 0x0800_0000;

/// "AA:BB:CC:DD:EE:FF" to the number Windows uses.
fn parse(address: &str) -> Option<u64> {
    u64::from_str_radix(&address.replace(':', ""), 16).ok()
}

fn format(address: u64) -> String {
    let bytes = address.to_be_bytes();
    bytes[2..].iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(":")
}

fn radio_address() -> Option<u64> {
    // SAFETY: structures are zeroed and carry their size, as the API requires.
    unsafe {
        let mut params: BLUETOOTH_FIND_RADIO_PARAMS = zeroed();
        params.dwSize = size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32;
        let mut radio: HANDLE = zeroed();
        let find = BluetoothFindFirstRadio(&params, &mut radio);
        if find.is_null() {
            return None;
        }
        let mut info: BLUETOOTH_RADIO_INFO = zeroed();
        info.dwSize = size_of::<BLUETOOTH_RADIO_INFO>() as u32;
        let ok = BluetoothGetRadioInfo(radio, &mut info) == 0;
        CloseHandle(radio);
        BluetoothFindRadioClose(find);
        ok.then(|| info.address.Anonymous.ullLong)
    }
}

pub fn power_on() -> bool {
    radio_address().is_some()
}

/// This computer's Bluetooth address as 12 lowercase hex digits.
pub fn host_address() -> String {
    radio_address().map(|a| format!("{a:012x}")).unwrap_or_default()
}

pub fn paired_devices() -> Vec<PairedDevice> {
    let mut list = Vec::new();
    // SAFETY: structures are zeroed and carry their size, as the API requires.
    unsafe {
        let mut search: BLUETOOTH_DEVICE_SEARCH_PARAMS = zeroed();
        search.dwSize = size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as u32;
        search.fReturnAuthenticated = 1;
        search.fReturnRemembered = 1;
        search.fReturnConnected = 1;
        let mut info: BLUETOOTH_DEVICE_INFO = zeroed();
        info.dwSize = size_of::<BLUETOOTH_DEVICE_INFO>() as u32;
        let find = BluetoothFindFirstDevice(&search, &mut info);
        if find.is_null() {
            return list;
        }
        loop {
            let length = info.szName.iter().position(|&c| c == 0).unwrap_or(info.szName.len());
            list.push(PairedDevice {
                name: String::from_utf16_lossy(&info.szName[..length]),
                address: format(info.Address.Anonymous.ullLong),
                connected: info.fConnected != 0,
            });
            if BluetoothFindNextDevice(find, &mut info) == 0 {
                break;
            }
        }
        BluetoothFindDeviceClose(find);
    }
    list
}

pub fn is_connected(address: &str) -> bool {
    paired_devices().iter().any(|d| d.connected && d.address.eq_ignore_ascii_case(address))
}

/// Windows has no call for this: opening the channel brings the link up.
pub fn connect(_address: &str) -> i32 {
    0
}

/// Only our channel is closed; audio stays connected.
pub fn disconnect(_address: &str) -> i32 {
    0
}

/// Laptop panels only (WMI). The new level is not read back.
pub fn step_brightness(delta: f32) -> Option<u8> {
    let change = (delta * 100.0).round() as i32;
    let script = format!(
        "$c=(Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightness).CurrentBrightness;\
         $m=Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightnessMethods;\
         $n=[Math]::Max(0,[Math]::Min(100,$c+({change})));\
         Invoke-CimMethod -InputObject $m -MethodName WmiSetBrightness -Arguments @{{Timeout=1;Brightness=[byte]$n}}"
    );
    std::thread::spawn(move || {
        let _ = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(NO_WINDOW)
            .status();
    });
    None
}

struct Socket(SOCKET);

impl Drop for Socket {
    fn drop(&mut self) {
        // SAFETY: the socket is owned by this value.
        unsafe { closesocket(self.0) };
    }
}

impl Stream for Socket {
    fn connect(address: &str, channel: u8) -> Result<Self, i32> {
        static STARTUP: Once = Once::new();
        let target = parse(address).ok_or(-1)?;
        // SAFETY: Winsock is started once; the address structure matches its size.
        unsafe {
            STARTUP.call_once(|| {
                let mut data: WSADATA = zeroed();
                WSAStartup(0x0202, &mut data);
            });
            let raw = socket(AF_BTH as i32, SOCK_STREAM, BTHPROTO_RFCOMM as i32);
            if raw == INVALID_SOCKET {
                return Err(WSAGetLastError());
            }
            let socket = Socket(raw);
            let mut name: SOCKADDR_BTH = zeroed();
            name.addressFamily = AF_BTH;
            name.btAddr = target;
            // Without a known channel, Windows looks the serial port service up.
            if channel == 0 {
                name.serviceClassId = SERIAL_PORT;
            } else {
                name.port = u32::from(channel);
            }
            let size = size_of::<SOCKADDR_BTH>() as i32;
            if windows_sys::Win32::Networking::WinSock::connect(raw, std::ptr::from_ref(&name).cast::<SOCKADDR>(), size) != 0 {
                return Err(WSAGetLastError());
            }
            Ok(socket)
        }
    }

    fn receive(&self, buffer: &mut [u8]) -> isize {
        // SAFETY: writes at most `buffer.len()` bytes.
        unsafe { recv(self.0, buffer.as_mut_ptr(), buffer.len() as i32, 0) as isize }
    }

    fn send(&self, bytes: &[u8]) -> isize {
        // SAFETY: reads exactly `bytes.len()` bytes.
        unsafe { send(self.0, bytes.as_ptr(), bytes.len() as i32, 0) as isize }
    }

    fn shutdown(&self) {
        // SAFETY: the socket stays open until drop.
        unsafe { shutdown(self.0, SD_BOTH) };
    }
}

static SESSIONS: Sessions<Socket> = Sessions::new();

pub fn open(address: &str, fallback_channel: u8) -> u64 {
    SESSIONS.open(address, fallback_channel)
}

pub fn write(session: u64, bytes: &[u8]) {
    SESSIONS.write(session, bytes)
}

pub fn close(session: u64) {
    SESSIONS.close(session)
}
