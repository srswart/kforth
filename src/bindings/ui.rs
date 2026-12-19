//! Closed capabilities for interactive hosts. Rust keeps a tentative view.
//! Only the host owns elements or installs actual listeners.
use crate::syntax::Element;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Click,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Get(Element),
    Text,
    Listen(Event),
}

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub button: bool,
    pub label: bool,
}

#[derive(Clone, Default)]
pub struct View {
    pub button: Option<String>,
    pub label: Option<String>,
    click: Option<usize>,
    available: Controls,
    writes: usize,
}

impl View {
    pub(crate) fn set_controls(&mut self, available: Controls) {
        self.available = available;
    }

    pub(crate) fn fresh(&self) -> Self {
        Self {
            available: self.available,
            ..Self::default()
        }
    }

    pub(crate) fn begin(&mut self) {
        self.writes = 0;
    }

    pub(crate) fn require(&self, element: Element) -> Result<(), &'static str> {
        match element {
            Element::Button if !self.available.button => Err("button unavailable in this host"),
            Element::Label if !self.available.label => Err("label unavailable in this host"),
            _ => Ok(()),
        }
    }

    fn write(&mut self) -> Result<(), &'static str> {
        self.writes += 1;
        if self.writes > 64 {
            return Err("control budget exceeded");
        }
        Ok(())
    }

    pub(crate) fn text(&mut self, element: Element, text: &str) -> Result<(), &'static str> {
        self.write()?;
        if text.len() > 256 {
            return Err("control text exceeds 256 bytes");
        }
        match element {
            Element::Button => self.button = Some(text.into()),
            Element::Label => self.label = Some(text.into()),
        }
        Ok(())
    }

    pub(crate) fn listen(&mut self, event: Event, target: usize) -> Result<(), &'static str> {
        self.write()?;
        match event {
            Event::Click => self.click = Some(target),
        }
        Ok(())
    }

    pub(crate) fn handler(&self, event: Event) -> Option<usize> {
        match event {
            Event::Click => self.click,
        }
    }

    pub fn listens(&self, event: Event) -> bool {
        self.handler(event).is_some()
    }
}
