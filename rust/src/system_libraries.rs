//! Libraries come from the Windows system folder and from nowhere else.
//!
//! Windows looks for most of them beside the program first. A portable copy
//! often lives in Downloads, where any web page can put a file called like a
//! system library. Three things keep such a file out: the linker flag in
//! `build.rs` for what the program itself is linked to, [`only`] for what is
//! loaded later, and no static link to msi.dll, which brings bcrypt.dll along
//! before the program has had a say.
use std::sync::OnceLock;
use windows_sys::Win32::Foundation::HMODULE;
use windows_sys::Win32::System::LibraryLoader::*;

/// To be called before anything else.
pub fn only() {
    // SAFETY: no pointers. If Windows refuses, the usual search remains.
    unsafe {
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32);
    }
}

/// As Windows hands over a function, before its type is known.
type Any = unsafe extern "system" fn() -> isize;
type OpenDatabase = unsafe extern "system" fn(*const u16, *const u16, *mut u32) -> u32;
type OpenView = unsafe extern "system" fn(u32, *const u16, *mut u32) -> u32;
type Execute = unsafe extern "system" fn(u32, u32) -> u32;
type Fetch = unsafe extern "system" fn(u32, *mut u32) -> u32;
type GetString = unsafe extern "system" fn(u32, u32, *mut u16, *mut u32) -> u32;
type Close = unsafe extern "system" fn(u32) -> u32;

/// What the updater needs to look into a package.
pub(crate) struct Msi {
    pub open_database: OpenDatabase,
    pub open_view: OpenView,
    pub execute: Execute,
    pub fetch: Fetch,
    pub get_string: GetString,
    pub close: Close,
}

/// Loaded when first asked for, and then for good.
pub(crate) fn msi() -> Result<&'static Msi, String> {
    static MSI: OnceLock<Option<Msi>> = OnceLock::new();
    MSI.get_or_init(load_msi)
        .as_ref()
        .ok_or_else(|| "Cannot load Windows Installer".into())
}

fn load_msi() -> Option<Msi> {
    let name: Vec<u16> = "msi.dll\0".encode_utf16().collect();
    // SAFETY: the name ends with a zero; the library is never unloaded, and the
    // types are those of msiquery.h and msi.h.
    unsafe {
        let library: HMODULE = LoadLibraryExW(
            name.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
        if library.is_null() {
            return None;
        }
        macro_rules! function {
            ($name:literal, $type:ty) => {
                std::mem::transmute::<Any, $type>(GetProcAddress(library, $name.as_ptr().cast())?)
            };
        }
        Some(Msi {
            open_database: function!(c"MsiOpenDatabaseW", OpenDatabase),
            open_view: function!(c"MsiDatabaseOpenViewW", OpenView),
            execute: function!(c"MsiViewExecute", Execute),
            fetch: function!(c"MsiViewFetch", Fetch),
            get_string: function!(c"MsiRecordGetStringW", GetString),
            close: function!(c"MsiCloseHandle", Close),
        })
    }
}
