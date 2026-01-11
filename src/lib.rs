use wasm_bindgen::prelude::*;
use web_sys::{Document, Window};

mod dom;
mod effects;
mod router;

pub use dom::*;
pub use effects::*;
pub use router::*;

#[wasm_bindgen(start)]
pub fn wasm_start() {
    // console_error_panic_hook::set_once();
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
}

#[macro_export]
macro_rules! console_log {
    ($($t:tt)*) => {
        $crate::log(&format!($($t)*))
    }
}
