use pipis::*;
use wasm_bindgen::prelude::*;
use web_sys::Element;

#[wasm_bindgen]
pub fn run_app() {
    let body = document().body().expect("document should have a body");
    body.append_child(&app()).unwrap();
}

fn app() -> Element {
    let router = Router::new(routes! {
        "/" => home_page,
        "/about" => about_page,
        "/contact" => contact_page,
        "/404" => not_found_page,
    });

    div()
        .attr("class", "app")
        .child(navbar())
        .child(
            div()
                .attr("class", "content")
                .child_node(router.element())
                .build(),
        )
        .build()
}

fn navbar() -> Element {
    nav()
        .attr("class", "navbar")
        .child(
            ul().child(li().child(a("#/").text("Home").build()).build())
                .child(li().child(a("#/about").text("About").build()).build())
                .child(li().child(a("#/contact").text("Contact").build()).build())
                .child(li().child(a("#/nowhere").text("404 Demo").build()).build())
                .build(),
        )
        .build()
}

fn home_page() -> Element {
    div()
        .attr("class", "page")
        .child(h1().text("Home").build())
        .child(p().text("Welcome to the pipis routing example!").build())
        .child(
            p().text("This demonstrates hash-based routing with multiple pages. ")
                .text("Click the navigation links above to explore.")
                .build(),
        )
        .child(counter_widget())
        .build()
}

fn about_page() -> Element {
    div()
        .attr("class", "page")
        .child(h1().text("About").build())
        .child(
            p().text("Pipis is a lightweight reactive UI framework for Rust/WASM.")
                .build(),
        )
        .child(
            div()
                .attr("class", "features")
                .child(h2().text("Features").build())
                .child(
                    ul().child(
                        li().text("Reactive signals with automatic dependency tracking")
                            .build(),
                    )
                    .child(li().text("Hash-based client-side routing").build())
                    .child(li().text("Declarative DOM building").build())
                    .child(li().text("Computed values").build())
                    .build(),
                )
                .build(),
        )
        .build()
}

fn contact_page() -> Element {
    let name = ReactiveValue::new(String::new());
    let message = ReactiveValue::new(String::new());
    let submitted = ReactiveValue::new(false);

    div()
        .attr("class", "page")
        .child(h1().text("Contact").build())
        .child(
            div()
                .attr("class", "form")
                .child(
                    div()
                        .attr("class", "field")
                        .child(span().text("Name: ").build())
                        .child(
                            input("text")
                                .attr("placeholder", "Your name")
                                .on_input({
                                    let name = name.clone();
                                    move |value| name.set(value)
                                })
                                .build(),
                        )
                        .build(),
                )
                .child(
                    div()
                        .attr("class", "field")
                        .child(span().text("Message: ").build())
                        .child(
                            input("text")
                                .attr("placeholder", "Your message")
                                .on_input({
                                    let message = message.clone();
                                    move |value| message.set(value)
                                })
                                .build(),
                        )
                        .build(),
                )
                .child(
                    button()
                        .text("Submit")
                        .on_click({
                            let submitted = submitted.clone();
                            move || submitted.set(true)
                        })
                        .build(),
                )
                .child(
                    p().attr("class", "preview")
                        .text_signal({
                            let name = name.clone();
                            let message = message.clone();
                            let submitted = submitted.clone();
                            move || {
                                if submitted.get() {
                                    format!(
                                        "Thanks {}! We received: \"{}\"",
                                        if name.get().is_empty() {
                                            "Anonymous".into()
                                        } else {
                                            name.get()
                                        },
                                        message.get()
                                    )
                                } else if !name.get().is_empty() || !message.get().is_empty() {
                                    format!("Preview: {} says \"{}\"", name.get(), message.get())
                                } else {
                                    String::new()
                                }
                            }
                        })
                        .build(),
                )
                .build(),
        )
        .build()
}

fn not_found_page() -> Element {
    div()
        .attr("class", "page not-found")
        .child(h1().text("404").build())
        .child(h2().text("Page Not Found").build())
        .child(
            p().text("The page you're looking for doesn't exist.")
                .build(),
        )
        .child(a("#/").text("Home").build())
        .build()
}

fn counter_widget() -> Element {
    let count = ReactiveValue::new(0);

    div()
        .attr("class", "counter-widget")
        .child(h2().text("Interactive Counter").build())
        .child(
            p().text("Count: ")
                .text_signal({
                    let count = count.clone();
                    move || count.get().to_string()
                })
                .build(),
        )
        .child(
            div()
                .attr("class", "buttons")
                .child(
                    button()
                        .text("-")
                        .on_click({
                            let count = count.clone();
                            move || count.update(|c| *c -= 1)
                        })
                        .build(),
                )
                .child(
                    button()
                        .text("+")
                        .on_click({
                            let count = count.clone();
                            move || count.update(|c| *c += 1)
                        })
                        .build(),
                )
                .build(),
        )
        .build()
}
