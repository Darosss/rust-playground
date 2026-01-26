use std::marker::PhantomData;

pub type JsString = String;

pub type JSNumber = f64;

pub type JSBoolean = bool;

pub trait JSType: Clone + Default {}
impl JSType for JsString {}
impl JSType for JSNumber {}
impl JSType for JSBoolean {}

pub struct CONST;
pub struct LET;

pub enum CreateParameters<T> {
    Defined(T),
    Undefined(Option<T>),
}

impl<T> Default for CreateParameters<T> {
    fn default() -> Self {
        CreateParameters::Undefined(None)
    }
}

impl<T> From<T> for CreateParameters<T> {
    fn from(v: T) -> CreateParameters<T> {
        CreateParameters::Defined(v)
    }
}
impl<T> From<Option<T>> for CreateParameters<T> {
    fn from(v: Option<T>) -> CreateParameters<T> {
        CreateParameters::Undefined(v)
    }
}

pub struct JSVar<T: JSType, State = LET> {
    value: CreateParameters<T>,
    _state: std::marker::PhantomData<State>,
}

impl<T: JSType> JSVar<T, LET> {
    pub fn set(&mut self, value: T) -> &Self {
        self.value = CreateParameters::Defined(value);
        self
    }
    pub fn clear(&mut self) -> &mut Self {
        self.value = Default::default();
        self
    }
}
impl<T: JSType> JSVar<T, LET> {
    pub fn var(val: T) -> Self {
        Self::new(val)
    }
}

impl<T: JSType> JSVar<T, CONST> {
    pub fn constant(val: T) -> Self {
        Self::new(val)
    }
}
impl<T: JSType, State> JSVar<T, State> {
    fn new<A>(args: A) -> Self
    where
        A: Into<CreateParameters<T>>,
    {
        JSVar {
            value: args.into(),
            _state: PhantomData,
        }
    }

    pub fn get_value(&self) -> T {
        match &self.value {
            CreateParameters::Defined(val) => val.clone(),
            CreateParameters::Undefined(val) => val.clone().unwrap_or_default(),
        }
    }
}
