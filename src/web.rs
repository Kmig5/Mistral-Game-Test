#[link(wasm_import_module = "env")]
extern "C" {
    fn erica_gaz_touch_device() -> i32;
    fn erica_gaz_daily_seed() -> i32;
    fn erica_gaz_vibrate(duration: u32);
    fn erica_gaz_storage_get(
        key: *const u8,
        key_len: usize,
        output: *mut u8,
        output_len: usize,
    ) -> i32;
    fn erica_gaz_storage_set(key: *const u8, key_len: usize, value: *const u8, value_len: usize);
}

const STORAGE_BUFFER_SIZE: usize = 4096;

#[no_mangle]
pub extern "C" fn erica_gaz_game_crate_version() -> u32 {
    1
}

pub fn touch_device() -> bool {
    unsafe { erica_gaz_touch_device() != 0 }
}

pub fn daily_seed() -> i32 {
    unsafe { erica_gaz_daily_seed() }
}

pub fn vibrate(duration: u32) {
    unsafe { erica_gaz_vibrate(duration) }
}

pub fn read_storage(key: &str) -> Option<String> {
    let mut buffer = vec![0u8; STORAGE_BUFFER_SIZE];
    let result = unsafe {
        erica_gaz_storage_get(key.as_ptr(), key.len(), buffer.as_mut_ptr(), buffer.len())
    };
    if result < 0 {
        return None;
    }
    let len = result as usize;
    if len > buffer.len() {
        return None;
    }
    Some(String::from_utf8_lossy(&buffer[..len]).into_owned())
}

pub fn write_storage(key: &str, value: &str) {
    unsafe {
        erica_gaz_storage_set(key.as_ptr(), key.len(), value.as_ptr(), value.len());
    }
}
