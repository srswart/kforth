//! Closed capabilities for interactive hosts. Rust keeps a tentative view.
//! Only the host owns elements or installs actual listeners.
use crate::syntax::Element;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Click,
    Point(i32, i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handler {
    Click,
    Point,
}

pub const GRID: [i32; 2] = [24, 12];

pub(crate) fn check_point(x: i32, y: i32) -> Result<(), &'static str> {
    if (0..GRID[0]).contains(&x) && (0..GRID[1]).contains(&y) {
        Ok(())
    } else {
        Err("point outside canvas")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Control {
    Get(Element),
    Text,
    Marker,
    Listen(Handler),
}

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub button: bool,
    pub label: bool,
    pub canvas: bool,
}

#[derive(Clone, Default)]
pub struct View {
    pub button: Option<String>,
    pub label: Option<String>,
    pub marker: Option<[i32; 2]>,
    click: Option<usize>,
    point: Option<usize>,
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
            Element::Canvas if !self.available.canvas => Err("canvas unavailable in this host"),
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
            Element::Canvas => unreachable!("checked text target"),
        }
        Ok(())
    }

    pub(crate) fn mark(&mut self, x: i32, y: i32) -> Result<(), &'static str> {
        check_point(x, y)?;
        self.write()?;
        self.marker = Some([x, y]);
        Ok(())
    }

    pub(crate) fn listen(&mut self, event: Handler, target: usize) -> Result<(), &'static str> {
        self.write()?;
        match event {
            Handler::Click => self.click = Some(target),
            Handler::Point => self.point = Some(target),
        }
        Ok(())
    }

    pub(crate) fn handler(&self, event: Handler) -> Option<usize> {
        match event {
            Handler::Click => self.click,
            Handler::Point => self.point,
        }
    }

    pub fn listens(&self, event: Handler) -> bool {
        self.handler(event).is_some()
    }
}
