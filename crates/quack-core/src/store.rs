use crate::event::Event;

pub trait Store {
    type Error;
    fn load(&self) -> Result<Vec<Event>, Self::Error>;
    fn append(&mut self, event: &Event) -> Result<(), Self::Error>;
}

/// Store event log in memory instead of in a file
/// This doesn't fail
#[derive(Debug, Default)]
pub struct TempEvents {
    events: Vec<Event>,
}

impl Store for TempEvents {
    type Error = std::convert::Infallible;

    fn load(&self) -> Result<Vec<Event>, Self::Error> {
        Ok(self.events.clone())
    }

    fn append(&mut self, event: &Event) -> Result<(), Self::Error> {
        self.events.push(event.clone());
        Ok(())
    }
}
