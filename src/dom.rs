use crate::effects::Effect;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement, Node, Text, Window};

pub fn window() -> Window {
    web_sys::window().expect("no global `window` exists")
}

pub fn document() -> Document {
    window()
        .document()
        .expect("should have a document on window")
}

pub trait DomNode {
    fn as_node(&self) -> &Node;
}

impl DomNode for Element {
    fn as_node(&self) -> &Node {
        self.as_ref()
    }
}

impl DomNode for HtmlElement {
    fn as_node(&self) -> &Node {
        self.as_ref()
    }
}

impl DomNode for Text {
    fn as_node(&self) -> &Node {
        self.as_ref()
    }
}

pub struct ElementBuilder {
    element: Element,
}

impl ElementBuilder {
    pub fn new(tag_name: &str) -> Self {
        let element = document()
            .create_element(tag_name)
            .expect("Failed to create element");

        ElementBuilder { element }
    }

    pub fn text(self, text: impl Into<String>) -> Self {
        let text_node = document().create_text_node(&text.into());
        self.element.append_child(&text_node).unwrap();
        self
    }

    pub fn text_signal<F>(self, func: F) -> Self
    where
        F: Fn() -> String + 'static,
    {
        let text_node = document().create_text_node("");
        self.element.append_child(&text_node).unwrap();

        Effect::new("text_signal", move || {
            text_node.set_data(&func());
        });

        self
    }

    pub fn child(self, child: Element) -> Self {
        self.element.append_child(&child).unwrap();
        self
    }

    pub fn child_node(self, child: &Node) -> Self {
        self.element.append_child(child).unwrap();
        self
    }

    pub fn attr(self, name: &str, value: &str) -> Self {
        self.element.set_attribute(name, value).unwrap();
        self
    }

    pub fn on_click<F>(self, mut callback: F) -> Self
    where
        F: FnMut() + 'static,
    {
        let closure = Closure::wrap(Box::new(move |_event: web_sys::MouseEvent| {
            callback();
        }) as Box<dyn FnMut(_)>);

        self.element
            .add_event_listener_with_callback("click", closure.as_ref().unchecked_ref())
            .unwrap();

        closure.forget();
        self
    }

    pub fn on_input<F>(self, mut callback: F) -> Self
    where
        F: FnMut(String) + 'static,
    {
        let closure = Closure::wrap(Box::new(move |event: web_sys::Event| {
            if let Some(target) = event.target() {
                if let Ok(input) = target.dyn_into::<web_sys::HtmlInputElement>() {
                    callback(input.value());
                }
            }
        }) as Box<dyn FnMut(_)>);

        self.element
            .add_event_listener_with_callback("input", closure.as_ref().unchecked_ref())
            .unwrap();

        closure.forget();
        self
    }

    pub fn build(self) -> Element {
        self.element
    }
}

pub fn div() -> ElementBuilder {
    ElementBuilder::new("div")
}

pub fn h1() -> ElementBuilder {
    ElementBuilder::new("h1")
}

pub fn h2() -> ElementBuilder {
    ElementBuilder::new("h2")
}

pub fn p() -> ElementBuilder {
    ElementBuilder::new("p")
}

pub fn span() -> ElementBuilder {
    ElementBuilder::new("span")
}

pub fn button() -> ElementBuilder {
    ElementBuilder::new("button")
}

pub fn input(input_type: &str) -> ElementBuilder {
    ElementBuilder::new("input").attr("type", input_type)
}

pub fn img(src: &str) -> ElementBuilder {
    ElementBuilder::new("img").attr("src", src)
}

pub fn a(href: &str) -> ElementBuilder {
    ElementBuilder::new("a").attr("href", href)
}

pub fn nav() -> ElementBuilder {
    ElementBuilder::new("nav")
}

pub fn ul() -> ElementBuilder {
    ElementBuilder::new("ul")
}

pub fn li() -> ElementBuilder {
    ElementBuilder::new("li")
}
