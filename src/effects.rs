use std::cell::RefCell;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

thread_local! {
    static EXECUTION_STACK: RefCell<Vec<Effect>> = const { RefCell::new(Vec::new()) };
}

//------------------------------------------------------------
// Effect
//------------------------------------------------------------

#[derive(Clone)]
pub struct Effect {
    name: String,
    func: Rc<RefCell<Box<dyn FnMut()>>>,
}

impl Effect {
    pub fn new(name: impl Into<String>, func: impl FnMut() + 'static) -> Self {
        let effect = Self {
            name: name.into(),
            func: Rc::new(RefCell::new(Box::new(func))),
        };
        effect.run();
        effect
    }

    fn run(&self) {
        EXECUTION_STACK.with(|ctx| ctx.borrow_mut().push(self.clone()));
        (*self.func.borrow_mut())();
        EXECUTION_STACK.with(|ctx| ctx.borrow_mut().pop());
    }
}

impl PartialEq for Effect {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.func, &other.func)
    }
}

impl Eq for Effect {}

impl Hash for Effect {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Rc::as_ptr(&self.func).hash(state);
    }
}

impl std::fmt::Debug for Effect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Effect({})", self.name)
    }
}

//------------------------------------------------------------
// ReactiveValue
//------------------------------------------------------------

#[derive(Debug)]
pub struct ReactiveValue<T> {
    value: Rc<RefCell<T>>,
    subscribers: Rc<RefCell<HashSet<Effect>>>,
}

impl<T: Clone> ReactiveValue<T> {
    pub fn new(initial: T) -> Self {
        ReactiveValue {
            value: Rc::new(RefCell::new(initial)),
            subscribers: Rc::new(RefCell::new(HashSet::new())),
        }
    }

    pub fn get(&self) -> T {
        EXECUTION_STACK.with(|ctx| {
            if let Some(running) = ctx.borrow().last().cloned() {
                self.subscribers.borrow_mut().insert(running);
            }
        });
        self.value.borrow().clone()
    }

    pub fn peek(&self) -> T {
        self.value.borrow().clone()
    }

    pub fn set(&self, new_value: T) {
        *self.value.borrow_mut() = new_value;
        self.notify();
    }

    pub fn update(&self, f: impl FnOnce(&mut T)) {
        f(&mut *self.value.borrow_mut());
        self.notify();
    }

    fn notify(&self) {
        let subscribers: Vec<_> = self.subscribers.borrow().iter().cloned().collect();
        for sub in subscribers {
            sub.run();
        }
    }
}

impl<T: Clone> Clone for ReactiveValue<T> {
    fn clone(&self) -> Self {
        ReactiveValue {
            value: Rc::clone(&self.value),
            subscribers: Rc::clone(&self.subscribers),
        }
    }
}

//------------------------------------------------------------
// Tests
//------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signal_basic() {
        let count = ReactiveValue::new(0);
        assert_eq!(count.get(), 0);

        count.set(5);
        assert_eq!(count.get(), 5);
    }

    #[test]
    fn test_effect() {
        let count = ReactiveValue::new(0);
        let result = Rc::new(RefCell::new(0));

        Effect::new("test", {
            let count = count.clone();
            let result = result.clone();
            move || *result.borrow_mut() = count.get() * 2
        });

        assert_eq!(*result.borrow(), 0);

        count.set(5);

        assert_eq!(*result.borrow(), 10);
    }

    #[test]
    fn test_effect_nested() {
        let trigger = ReactiveValue::new(0);
        let outer_runs = Rc::new(RefCell::new(0));
        let inner_runs = Rc::new(RefCell::new(0));

        let _outer = Effect::new("test_nested_outer", {
            let trigger = trigger.clone();
            let outer_runs = outer_runs.clone();
            let inner_runs = inner_runs.clone();
            move || {
                *outer_runs.borrow_mut() += 1;
                let _ = trigger.get();

                let _inner = Effect::new("test_nested_inner", {
                    let trigger = trigger.clone();
                    let inner_runs = inner_runs.clone();
                    move || {
                        *inner_runs.borrow_mut() += 1;
                        let _ = trigger.get();
                    }
                });
            }
        });

        assert_eq!(*outer_runs.borrow(), 1);
        assert_eq!(*inner_runs.borrow(), 1);

        trigger.set(1);
        assert_eq!(*outer_runs.borrow(), 2);
        assert_eq!(*inner_runs.borrow(), 3);
    }
}
