use crate::dom::div;
use crate::effects::{Effect, ReactiveValue};
use crate::window;
use std::collections::HashMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::Element;

type RouteHandler = Box<dyn Fn() -> Element>;

fn parse_hash(hash: &str) -> String {
    match hash.trim_start_matches('#') {
        "" => "/".into(),
        path => path.into(),
    }
}

pub struct Router {
    container: Element,
}

impl Router {
    pub fn new(routes: HashMap<String, RouteHandler>) -> Self {
        let container = div().build();
        let routes = Rc::new(routes);
        let current_route =
            ReactiveValue::new(parse_hash(&window().location().hash().unwrap_or_default()));

        let current_route_for_listener = current_route.clone();
        Effect::new("router", {
            let routes = Rc::clone(&routes);
            let container = container.clone();
            move || {
                let route = current_route.peek();
                let render = routes.get(&route).or_else(|| routes.get("/404"));
                if let Some(render) = render {
                    container.set_text_content(Some(""));
                    let _ = container.append_child(&render());
                }
            }
        });

        let closure = Closure::<dyn FnMut()>::new({
            let current_route = current_route_for_listener;
            move || current_route.set(parse_hash(&window().location().hash().unwrap_or_default()))
        });
        window()
            .add_event_listener_with_callback("hashchange", closure.as_ref().unchecked_ref())
            .unwrap();
        closure.forget();

        Router { container }
    }

    pub fn element(&self) -> &Element {
        &self.container
    }
}

#[macro_export]
macro_rules! routes {
    ($($path:expr => $handler:expr),* $(,)?) => {{
        let mut map = std::collections::HashMap::new();
        $(
            map.insert($path.to_string(), Box::new($handler) as Box<dyn Fn() -> web_sys::Element>);
        )*
        map
    }};
}
