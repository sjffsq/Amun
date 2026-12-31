use crate::wide;
use std::ffi::c_void;
use std::io;
use std::mem::size_of_val;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

type HKEY = *mut c_void;

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(key: HKEY, subkey: *const u16, value: *const u16, flags: u32,
        kind: *mut u32, data: *mut c_void, size: *mut u32) -> i32;
    fn RegCreateKeyExW(key: HKEY, subkey: *const u16, reserved: u32, class: *mut u16,
        options: u32, access: u32, security: *const c_void, result: *mut HKEY, disposition: *mut u32) -> i32;
    fn RegOpenKeyExW(key: HKEY, subkey: *const u16, options: u32, access: u32, result: *mut HKEY) -> i32;
    fn RegSetValueExW(key: HKEY, value: *const u16, reserved: u32, kind: u32, data: *const u8, size: u32) -> i32;
    fn RegDeleteValueW(key: HKEY, value: *const u16) -> i32;
    fn RegCloseKey(key: HKEY) -> i32;
}

const HKEY_CURRENT_USER: HKEY = 0x80000001u32 as i32 as isize as HKEY;
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "Aume";
const ERROR_SUCCESS: i32 = 0;
const ERROR_FILE_NOT_FOUND: i32 = 2;
const ERROR_MORE_DATA: i32 = 234;
const ERROR_UNSUPPORTED_TYPE: i32 = 1630;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;
const RRF_RT_REG_SZ: u32 = 0x0002;

struct RegistryKey(HKEY);

impl Drop for RegistryKey {
    fn drop(&mut self) { unsafe { RegCloseKey(self.0); } }
}

fn check_status(status: i32) -> io::Result<()> {
    if status == ERROR_SUCCESS { Ok(()) } else { Err(io::Error::from_raw_os_error(status)) }
}

fn startup_command(executable: &Path) -> Vec<u16> {
    std::iter::once('"' as u16)
        .chain(executable.as_os_str().encode_wide())
        .chain(['"' as u16, 0])
        .collect()
}

pub fn is_enabled() -> io::Result<bool> {
    let command = startup_command(&std::env::current_exe()?);
    let mut stored = vec![0u16; command.len()];
    let mut size = size_of_val(stored.as_slice()) as u32;
    let status = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), wide(VALUE_NAME).as_ptr(),
            RRF_RT_REG_SZ, null_mut(), stored.as_mut_ptr().cast(), &mut size)
    };
    match status {
        ERROR_SUCCESS => Ok(stored == command),
        ERROR_FILE_NOT_FOUND | ERROR_MORE_DATA | ERROR_UNSUPPORTED_TYPE => Ok(false),
        _ => Err(io::Error::from_raw_os_error(status)),
    }
}

pub fn set_enabled(enabled: bool) -> io::Result<()> {
    let mut handle = null_mut();
    if enabled {
        let command = startup_command(&std::env::current_exe()?);
        let status = unsafe {
            RegCreateKeyExW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), 0, null_mut(),
                0, KEY_SET_VALUE, null(), &mut handle, null_mut())
        };
        check_status(status)?;
        let key = RegistryKey(handle);
        let status = unsafe {
            RegSetValueExW(key.0, wide(VALUE_NAME).as_ptr(), 0, REG_SZ,
                command.as_ptr().cast(), size_of_val(command.as_slice()) as u32)
        };
        check_status(status)
    } else {
        let status = unsafe {
            RegOpenKeyExW(HKEY_CURRENT_USER, wide(RUN_KEY).as_ptr(), 0, KEY_SET_VALUE, &mut handle)
        };
        if status == ERROR_FILE_NOT_FOUND { return Ok(()); }
        check_status(status)?;
        let key = RegistryKey(handle);
        let status = unsafe { RegDeleteValueW(key.0, wide(VALUE_NAME).as_ptr()) };
        if status == ERROR_FILE_NOT_FOUND { Ok(()) } else { check_status(status) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    #[link(name = "advapi32")]
    extern "system" {
        fn RegOverridePredefKey(key: HKEY, replacement: HKEY) -> i32;
        fn RegDeleteTreeW(key: HKEY, subkey: *const u16) -> i32;
    }

    struct TestRegistryRoot { key: RegistryKey, path: Vec<u16> }

    impl TestRegistryRoot {
        fn create() -> Self {
            let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let path = wide(&format!("Software\\AumeTests-{}-{timestamp}", std::process::id()));
            let mut handle = null_mut();
            let status = unsafe {
                RegCreateKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, null_mut(),
                    0, 0xf003f, null(), &mut handle, null_mut())
            };
            check_status(status).unwrap();
            let root = Self { key: RegistryKey(handle), path };
            check_status(unsafe { RegOverridePredefKey(HKEY_CURRENT_USER, root.key.0) }).unwrap();
            root
        }
    }

    impl Drop for TestRegistryRoot {
        fn drop(&mut self) {
            unsafe {
                RegOverridePredefKey(HKEY_CURRENT_USER, null_mut());
                RegDeleteTreeW(HKEY_CURRENT_USER, self.path.as_ptr());
            }
        }
    }

    #[test]
    fn startup_setting_round_trips_in_an_isolated_registry_root() {
        let _root = TestRegistryRoot::create();
        assert!(!is_enabled().unwrap());
        set_enabled(false).unwrap();
        set_enabled(true).unwrap();
        assert!(is_enabled().unwrap());
        set_enabled(true).unwrap();
        assert!(is_enabled().unwrap());
        set_enabled(false).unwrap();
        assert!(!is_enabled().unwrap());
        set_enabled(false).unwrap();
    }

    #[test]
    fn startup_command_is_quoted_and_null_terminated() {
        assert_eq!(startup_command(Path::new(r"C:\Apps\Aume.exe")), wide(r#""C:\Apps\Aume.exe""#));
    }

    #[test]
    fn startup_command_preserves_spaces_and_unicode() {
        assert_eq!(startup_command(Path::new(r"C:\应用 程序\Aume.exe")), wide(r#""C:\应用 程序\Aume.exe""#));
    }

    #[test]
    fn startup_command_preserves_unpaired_surrogates() {
        let mut path = r"C:\Apps\".encode_utf16().collect::<Vec<_>>();
        path.push(0xd800);
        path.extend(r"\Aume.exe".encode_utf16());
        let executable = OsString::from_wide(&path);
        let command = startup_command(Path::new(&executable));
        assert_eq!(&command[1..command.len() - 2], path.as_slice());
        assert_eq!(command[0], '"' as u16);
        assert_eq!(&command[command.len() - 2..], &['"' as u16, 0]);
    }
}
