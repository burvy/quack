pub trait Store {
    type Error;
    fn load(&self) -> Result<(), Self::Error> {}
}
