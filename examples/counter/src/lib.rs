use pipis::*;
use wasm_bindgen::prelude::*;
use web_sys::Element;

#[wasm_bindgen]
pub fn run_app() {
    let body = document().body().expect("document should have a body");
    body.append_child(&counter()).unwrap();
}

pub fn counter() -> Element {
    let count = ReactiveValue::new(0);

    div()
        .child(
            h1().text("Count: ")
                .text_signal({
                    let count = count.clone();
                    move || count.get().to_string()
                })
                .build(),
        )
        .child(
            button()
                .text("Increment")
                .on_click({
                    let count = count.clone();
                    move || count.update(|c| *c += 1)
                })
                .build(),
        )
        .build()
}
